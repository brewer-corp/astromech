//! The core's localhost HTTP server: the window's page, its calls and what the core pushes to it
//! (mission astromech-p6lu). The page is the same Svelte app whether an Electron shell, the
//! journeys' browser or a plain browser loads it.
//!
//! It listens on `127.0.0.1` only, on a port the OS picks, published as `http_port` in
//! `core.json` beside the control API's ([`astromech_api::control`]), whose token it shares.
//!
//! - `POST /api/call` with `{"cmd": …, "args": …}` runs a command from the registry as the
//!   window: stamped `origin: "app_window"` ([`control::window_request`]), so the `local`
//!   commands (`quit`, `open_window`) are refused. The response is `application/x-ndjson`, each
//!   line sent as it is made: zero or more `{"progress": V}`, then `{"ok": true, "value": V}` or
//!   `{"ok": false, "error": "…"}`. The command runs on a thread of its own, behind the
//!   registry's `catch_unwind`; what its handler left for after the reply
//!   ([`astromech_api::Call::after_reply`]) runs once the connection has taken the whole
//!   response, or the client has gone.
//! - `GET /api/events?topics=route,status,callout,input` is a Server-Sent Events stream of what
//!   the core pushes on those topics ([`events`]); `input` only when named.
//! - `GET /*` is the built page ([`assets`]), with its Content-Security-Policy.
//!
//! # Who may ask
//!
//! Any program on the PC can connect, any web page the browser has open can send a request here,
//! and DNS rebinding can make another site's name resolve to 127.0.0.1. So ([`refusal`]):
//!
//! - every request's `Host` is this server's own, a loopback name with its port;
//! - every `/api/*` request carries `Authorization: Bearer <token>`, the run's token from
//!   `core.json`, compared in constant time. The page gets it from its shell (Electron's preload,
//!   the journeys' init script), never from a URL;
//! - an `/api/*` request the browser sends from a page says it is same-origin (`Sec-Fetch-Site`),
//!   and an `Origin`, when sent, is this server's. A request that changes something (`POST
//!   /api/call`) must say one of the two, and its body is `application/json`, which a page
//!   elsewhere can't send without a CORS preflight this server never grants.
//!
//! # Stopping
//!
//! The server runs on one thread with its own single-threaded tokio runtime. Dropping the
//! [`Server`] signals that thread and joins it: the listener and every open connection close
//! (an event stream ends, and its `input` subscription with it), and the port is free when the
//! drop returns. A command still running keeps its own thread, as on the control API.

pub mod assets;
pub mod client;
pub mod events;
pub mod presses;

pub use assets::Assets;
pub use events::{Events, InputFeed, NoInput, Topic};

use anyhow::{Context, Result};
use astromech_api::{control, Registry};
use axum::body::{Body, Bytes};
use axum::extract::{Query, Request, State};
use axum::http::header::{self, HeaderMap, HeaderName, HeaderValue};
use axum::http::{Method, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::serve::ListenerExt;
use axum::Router;
use serde::Deserialize;
use serde_json::{json, Value};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context as TaskContext, Poll};
use subtle::ConstantTimeEq;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

/// The page's Content-Security-Policy: its own scripts, styles (Svelte sets inline ones) and
/// requests, and nothing from anywhere else.
pub const CSP: &str = "default-src 'self'; connect-src 'self'; style-src 'self' 'unsafe-inline'";

/// What [`serve`] serves.
pub struct Config {
    /// The run's token ([`astromech_api::control::Endpoint::token`]).
    pub token: String,
    pub registry: Arc<Registry>,
    pub events: Arc<Events>,
    pub assets: Assets,
}

/// A running server. Dropping it stops it (the module's "Stopping").
pub struct Server {
    port: u16,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Server {
    /// The port it listens on, on 127.0.0.1.
    pub fn port(&self) -> u16 {
        self.port
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Shared {
    port: u16,
    token: String,
    registry: Arc<Registry>,
    events: Arc<Events>,
    assets: Assets,
}

/// Listen on an ephemeral port of 127.0.0.1 and serve `cfg` until the [`Server`] is dropped.
pub fn serve(cfg: Config) -> Result<Server> {
    // Loopback only: nothing off this PC can connect.
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).context("binding the local HTTP port")?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let runtime = tokio::runtime::Builder::new_current_thread().enable_io().build().context("the HTTP runtime")?;
    let shared =
        Arc::new(Shared { port, token: cfg.token, registry: cfg.registry, events: cfg.events, assets: cfg.assets });
    let (stop, stopped) = tokio::sync::oneshot::channel();
    let thread = std::thread::Builder::new().name("http".into()).spawn(move || {
        runtime.block_on(async move {
            let listener = match tokio::net::TcpListener::from_std(listener) {
                Ok(l) => l,
                Err(e) => return crate::logging::log(&format!("HTTP API: couldn't listen: {e}")),
            };
            // No Nagle: a progress line goes out when it is written, not when the one before it
            // is acknowledged.
            let listener = listener.tap_io(|tcp| {
                let _ = tcp.set_nodelay(true);
            });
            tokio::select! {
                r = axum::serve(listener, router(shared)) => {
                    if let Err(e) = r {
                        crate::logging::log(&format!("HTTP API stopped: {e}"));
                    }
                }
                // Not a graceful shutdown, which would wait for the event streams to end.
                _ = stopped => {}
            }
        });
        // Dropped here, with every connection's task: their sockets close before the join returns.
        drop(runtime);
    })?;
    Ok(Server { port, stop: Some(stop), thread: Some(thread) })
}

fn router(shared: Arc<Shared>) -> Router {
    Router::new()
        .route("/api/call", post(call))
        .route("/api/events", get(events))
        .fallback(page)
        .layer(middleware::from_fn_with_state(shared.clone(), guard))
        .with_state(shared)
}

/// A response that is only its status and a line of text.
fn plain(status: StatusCode, text: impl Into<String>) -> Response {
    let headers = [(header::CONTENT_TYPE, "text/plain; charset=utf-8"), (header::CACHE_CONTROL, "no-store")];
    (status, headers, text.into()).into_response()
}

fn header_str<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

const SEC_FETCH_SITE: HeaderName = HeaderName::from_static("sec-fetch-site");

/// Why the server must refuse a request, or None (the module's "Who may ask").
fn refusal(shared: &Shared, method: &Method, path: &str, headers: &HeaderMap) -> Option<(StatusCode, String)> {
    let host = header_str(headers, &header::HOST).unwrap_or_default();
    let port = shared.port;
    if !["127.0.0.1", "localhost", "[::1]"].iter().any(|name| host == format!("{name}:{port}")) {
        return Some((StatusCode::FORBIDDEN, format!("not this server's host: {host:?}")));
    }
    if path != "/api" && !path.starts_with("/api/") {
        return None;
    }
    let bearer = header_str(headers, &header::AUTHORIZATION)
        .and_then(|a| a.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        .map(|(_, token)| token.trim());
    // Constant time in the token's bytes; its length is no secret.
    if !bearer.is_some_and(|t| bool::from(t.as_bytes().ct_eq(shared.token.as_bytes()))) {
        return Some((StatusCode::UNAUTHORIZED, "the request needs this run's token as a bearer token".into()));
    }
    let site = header_str(headers, &SEC_FETCH_SITE);
    let origin = header_str(headers, &header::ORIGIN);
    let own_origin = format!("http://{host}");
    if let Some(site) = site.filter(|s| *s != "same-origin") {
        return Some((StatusCode::FORBIDDEN, format!("not from this server's page (Sec-Fetch-Site: {site})")));
    }
    if let Some(origin) = origin.filter(|o| *o != own_origin) {
        return Some((StatusCode::FORBIDDEN, format!("not from this server's page (Origin: {origin})")));
    }
    if method == Method::GET || method == Method::HEAD {
        return None;
    }
    let kind = header_str(headers, &header::CONTENT_TYPE).unwrap_or_default();
    let kind = kind.split(';').next().unwrap_or_default().trim();
    if !kind.eq_ignore_ascii_case("application/json") {
        return Some((StatusCode::UNSUPPORTED_MEDIA_TYPE, format!("the call must be application/json, not {kind:?}")));
    }
    if site.is_none() && origin.is_none() {
        return Some((StatusCode::FORBIDDEN, "not from this server's page (no Sec-Fetch-Site and no Origin)".into()));
    }
    None
}

async fn guard(State(shared): State<Arc<Shared>>, req: Request, next: Next) -> Response {
    match refusal(&shared, req.method(), req.uri().path(), req.headers()) {
        Some((status, why)) => {
            let mut res = plain(status, format!("astromech-core refused the request: {why}"));
            if status == StatusCode::UNAUTHORIZED {
                res.headers_mut().insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
            }
            res
        }
        None => next.run(req).await,
    }
}

/// `POST /api/call`'s body.
#[derive(Deserialize)]
struct CallBody {
    cmd: String,
    #[serde(default)]
    args: Option<Value>,
}

/// A call's response body: its lines as the command's thread sends them. Dropping it (the
/// connection has taken the whole response, or has gone) drops `_taken`, which tells that thread.
struct Lines {
    rx: UnboundedReceiver<Bytes>,
    _taken: std::sync::mpsc::Sender<()>,
}

impl futures_core::Stream for Lines {
    type Item = Result<Bytes, std::convert::Infallible>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Option<Self::Item>> {
        self.rx.poll_recv(cx).map(|line| line.map(Ok))
    }
}

fn line(v: &Value) -> Bytes {
    format!("{v}\n").into()
}

async fn call(State(shared): State<Arc<Shared>>, body: Bytes) -> Response {
    let CallBody { cmd, args } = match serde_json::from_slice(&body) {
        Ok(b) => b,
        Err(e) => return plain(StatusCode::BAD_REQUEST, format!("the call isn't JSON {{cmd, args}}: {e}")),
    };
    let (tx, rx) = unbounded_channel();
    let (taken, gone) = std::sync::mpsc::channel::<()>();
    let registry = shared.registry.clone();
    // A thread of its own, as on the control API: a voice tester live run waits for Elite to
    // come to the front, calibration records for seconds, a plot polls Spansh for minutes. Not
    // the runtime's blocking pool, which a stopping server would wait for.
    let spawned = std::thread::Builder::new().name("http-call".into()).spawn(move || {
        let (reply, after) = registry.dispatch_then(&control::window_request(&cmd, args), &|p| {
            let _ = tx.send(line(&json!({ "progress": p })));
        });
        let reply = match reply {
            Ok(value) => json!({"ok": true, "value": value}),
            Err(error) => json!({"ok": false, "error": error}),
        };
        let _ = tx.send(line(&reply));
        // The reply ends the body.
        drop(tx);
        // What would cut the reply off runs only once the connection has taken it: the body is
        // dropped then, and this returns (with an error, as nothing is ever sent).
        let _ = gone.recv();
        after.run();
    });
    if let Err(e) = spawned {
        return plain(StatusCode::INTERNAL_SERVER_ERROR, format!("couldn't start the call's thread: {e}"));
    }
    let headers = [
        (header::CONTENT_TYPE, "application/x-ndjson"),
        (header::CACHE_CONTROL, "no-store"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ];
    (headers, Body::from_stream(Lines { rx, _taken: taken })).into_response()
}

#[derive(Deserialize)]
struct EventsQuery {
    #[serde(default)]
    topics: String,
}

async fn events(State(shared): State<Arc<Shared>>, Query(q): Query<EventsQuery>) -> Response {
    let names = Topic::ALL.map(Topic::name).join(",");
    let topics = match Topic::parse_list(&q.topics) {
        Ok(t) if !t.is_empty() => t,
        Ok(_) => return plain(StatusCode::BAD_REQUEST, format!("name the topics to stream: ?topics={names}")),
        Err(name) => return plain(StatusCode::BAD_REQUEST, format!("{name:?} is no topic; the topics are {names}")),
    };
    let headers = [
        (header::CONTENT_TYPE, "text/event-stream"),
        (header::CACHE_CONTROL, "no-store"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ];
    (headers, Body::from_stream(shared.events.subscribe(&topics))).into_response()
}

/// `GET /*`: a file of the page.
async fn page(State(shared): State<Arc<Shared>>, method: Method, uri: Uri) -> Response {
    let path = uri.path().to_string();
    if path == "/api" || path.starts_with("/api/") {
        return plain(StatusCode::NOT_FOUND, format!("no such API path: {path}"));
    }
    if method != Method::GET && method != Method::HEAD {
        let mut res = plain(StatusCode::METHOD_NOT_ALLOWED, "the page is read with GET");
        res.headers_mut().insert(header::ALLOW, HeaderValue::from_static("GET, HEAD"));
        return res;
    }
    if matches!(shared.assets, Assets::None) {
        return plain(StatusCode::NOT_FOUND, assets::NO_PAGE);
    }
    // Off the runtime's one thread: a folder's file is read from disk.
    let assets = shared.assets.clone();
    let asked = path.clone();
    let found = tokio::task::spawn_blocking(move || assets.get(&asked)).await.ok().flatten();
    let Some((bytes, kind)) = found else {
        return plain(StatusCode::NOT_FOUND, format!("the page has no {path}"));
    };
    let headers = [
        (header::CONTENT_TYPE, kind),
        (header::CONTENT_SECURITY_POLICY, CSP),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        // The port changes with every run, so a cached copy is never asked for again.
        (header::CACHE_CONTROL, "no-store"),
    ];
    let bytes = match bytes {
        std::borrow::Cow::Borrowed(b) => Bytes::from_static(b),
        std::borrow::Cow::Owned(b) => Bytes::from(b),
    };
    (headers, bytes).into_response()
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)] // tests are exempt for now (astromech-c7lc)
mod tests;
