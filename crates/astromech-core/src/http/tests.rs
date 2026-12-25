//! The HTTP server over real loopback connections, with a registry of the tests' own commands.
//! Every wait is on what the server sends or on a channel a handler or the input feed signals;
//! [`GUARD`] only stops a hang.

use super::client::{self, request, Response};
use super::*;
use astromech_api::Exposure;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;
use std::time::Duration;

const TOKEN: &str = "0123456789abcdef0123456789abcdef";
const GUARD: Option<Duration> = Some(Duration::from_secs(60));

/// An input feed that reports each start (true) and stop (false), and publishes nothing.
struct Probe(Mutex<Sender<bool>>);

impl InputFeed for Probe {
    fn start(&self, _: &Arc<Events>) {
        let _ = self.0.lock().unwrap().send(true);
    }
    fn stop(&self) {
        let _ = self.0.lock().unwrap().send(false);
    }
}

struct Served {
    server: Server,
    events: Arc<Events>,
    /// The input feed's starts and stops, in order.
    feed: Receiver<bool>,
}

fn serve_with(registry: Registry, assets: Assets) -> Served {
    let (tx, feed) = channel();
    let events = Events::new(Arc::new(Probe(Mutex::new(tx))));
    let cfg = Config { token: TOKEN.into(), registry: Arc::new(registry), events: events.clone(), assets };
    Served { server: serve(cfg).unwrap(), events, feed }
}

fn served(registry: Registry) -> Served {
    serve_with(registry, Assets::None)
}

impl Served {
    fn port(&self) -> u16 {
        self.server.port()
    }

    fn call(&self, cmd: &str, args: Option<Value>) -> Result<Value, String> {
        client::call(self.port(), TOKEN, cmd, args, &mut |_| {})
    }

    /// The page's subscription to `topics`, once the server has it.
    fn subscribe(&self, topics: &str) -> Response {
        let auth = format!("Bearer {TOKEN}");
        let path = format!("/api/events?topics={topics}");
        let headers = [("Authorization", auth.as_str()), ("Sec-Fetch-Site", "same-origin")];
        let res = request(self.port(), "GET", &path, &headers, None, GUARD).unwrap();
        assert_eq!((res.status, res.header("content-type")), (200, Some("text/event-stream")));
        res
    }
}

/// `POST /api/call` with exactly `headers`, and a body that calls `cmd`.
fn post(port: u16, cmd: &str, headers: &[(&str, &str)]) -> Response {
    let body = json!({ "cmd": cmd, "args": null }).to_string();
    request(port, "POST", "/api/call", headers, Some(body.as_bytes()), GUARD).unwrap()
}

#[test]
fn a_calls_progress_lines_arrive_before_its_reply() {
    // The handler sends progress, then waits until the client has seen it: were the lines held
    // back until the reply, the client would never see one and the handler would give up.
    let (seen_tx, seen_rx) = channel::<()>();
    let seen_rx = Mutex::new(seen_rx);
    let mut reg = Registry::new();
    reg.add("job", Exposure::Window, move |_, call| {
        call.progress(json!("halfway"));
        seen_rx
            .lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(60))
            .map_err(|_| "the progress line never reached the client".to_string())?;
        Ok(json!("done"))
    });
    let s = served(reg);
    let mut got = vec![];
    let v = client::call(s.port(), TOKEN, "job", None, &mut |p| {
        got.push(p);
        seen_tx.send(()).unwrap();
    });
    assert_eq!(v, Ok(json!("done")));
    assert_eq!(got, vec![json!("halfway")]);
}

#[test]
fn a_call_runs_as_the_window_and_a_local_command_is_refused() {
    let mut reg = Registry::new();
    reg.add("echo", Exposure::Window, |r, _| Ok(json!({"args": r.args, "text": r.text, "origin": r.origin})));
    reg.add("fail", Exposure::Window, |_, _| Err("no journal".into()));
    for local in ["quit", "open_window"] {
        reg.add(local, Exposure::Local, |_, _| Ok(json!("ran")));
    }
    let s = served(reg);
    let v = s.call("echo", Some(json!({"within_ly": 20}))).unwrap();
    assert_eq!(v, json!({"args": {"within_ly": 20}, "text": null, "origin": "app_window"}));
    // A string is the request's text, as on the control API.
    let v = s.call("echo", Some(json!("gear down"))).unwrap();
    assert_eq!(v, json!({"args": null, "text": "gear down", "origin": "app_window"}));
    assert_eq!(s.call("fail", None), Err("no journal".into()));
    for local in ["quit", "open_window"] {
        let e = s.call(local, None).unwrap_err();
        assert!(e.starts_with(&format!("not allowed: {local}")), "{e}");
    }
    assert!(s.call("nope", None).unwrap_err().contains("unknown command"));

    // An `origin` the body names changes nothing: the server stamps the window's.
    let headers = client::page_headers(s.port(), TOKEN);
    let headers: Vec<(&str, &str)> = headers.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let body = br#"{"cmd":"quit","args":null,"origin":null}"#;
    let mut res = request(s.port(), "POST", "/api/call", &headers, Some(body), GUARD).unwrap();
    let reply: Value = serde_json::from_str(&res.line().unwrap().unwrap()).unwrap();
    assert_eq!(reply["ok"], false, "{reply}");

    let mut res = request(s.port(), "POST", "/api/call", &headers, Some(b"cmd=quit"), GUARD).unwrap();
    assert_eq!(res.status, 400);
    assert!(res.line().unwrap().unwrap().contains("isn't JSON"));
}

#[test]
fn a_handlers_panic_is_the_calls_error_and_the_next_call_runs() {
    let mut reg = Registry::new();
    reg.add("boom", Exposure::Window, |_, _| panic!("exploded"));
    reg.add("fine", Exposure::Window, |_, _| Ok(json!(1)));
    let s = served(reg);
    let e = s.call("boom", None).unwrap_err();
    assert!(e.contains("boom") && e.contains("exploded"), "{e}");
    assert_eq!(s.call("fine", None), Ok(json!(1)));
}

/// What a handler leaves for after its reply runs once the client has the reply: the effect
/// waits for the client to have read it, which an effect run before the reply never sees.
#[test]
fn an_after_reply_effect_runs_once_the_reply_is_taken() {
    let (read_tx, read_rx) = channel::<()>();
    let read_rx = Arc::new(Mutex::new(read_rx));
    let (ran_tx, ran_rx) = channel::<bool>();
    let ran_tx = Mutex::new(ran_tx);
    let mut reg = Registry::new();
    reg.add("restart", Exposure::Window, move |_, call| {
        let (seen, ran) = (read_rx.clone(), ran_tx.lock().unwrap().clone());
        call.after_reply(move || {
            let read = seen.lock().unwrap().recv_timeout(Duration::from_secs(60)).is_ok();
            let _ = ran.send(read);
        });
        Ok(json!("bye"))
    });
    let s = served(reg);
    assert_eq!(s.call("restart", None), Ok(json!("bye")));
    read_tx.send(()).unwrap();
    assert!(ran_rx.recv().unwrap(), "the effect ran before the client had the reply");
}

#[test]
fn a_request_without_the_token_the_host_or_the_pages_origin_is_refused_before_any_command() {
    // The command answers how many times it had run before.
    let ran = AtomicUsize::new(0);
    let mut reg = Registry::new();
    reg.add("status", Exposure::Window, move |_, _| Ok(json!(ran.fetch_add(1, Ordering::SeqCst))));
    let s = served(reg);
    let port = s.port();
    let own = format!("http://127.0.0.1:{port}");
    let auth = format!("Bearer {TOKEN}");
    let json = ("Content-Type", "application/json");
    let page = [("Authorization", auth.as_str()), json, ("Origin", own.as_str())];

    // The page's own call, by each loopback name; the browser's same-origin mark stands in for
    // an Origin.
    let runs_before = |headers: &[(&str, &str)]| {
        let mut res = post(port, "status", headers);
        assert_eq!(res.status, 200);
        serde_json::from_str::<Value>(&res.line().unwrap().unwrap()).unwrap()
    };
    assert_eq!(runs_before(&page), json!({ "ok": true, "value": 0 }));
    let local = format!("localhost:{port}");
    let named = [("Host", local.as_str()), ("Authorization", auth.as_str()), json, ("Sec-Fetch-Site", "same-origin")];
    assert_eq!(runs_before(&named), json!({ "ok": true, "value": 1 }));

    let rebound = format!("rebind.evil.example:{port}");
    let rebound_origin = format!("http://{rebound}");
    let other_port = format!("127.0.0.1:{}", port.wrapping_add(1));
    let wrong = format!("Bearer {}", TOKEN.replace('0', "1"));
    let short = format!("Bearer {}", &TOKEN[..31]);
    let refused: Vec<(&str, u16, Vec<(&str, &str)>)> = vec![
        ("no token", 401, vec![json, ("Origin", &own)]),
        ("another token", 401, vec![("Authorization", &wrong), json, ("Origin", &own)]),
        ("the token cut short", 401, vec![("Authorization", &short), json, ("Origin", &own)]),
        ("the token under another scheme", 401, vec![("Authorization", TOKEN), json, ("Origin", &own)]),
        (
            "a name that isn't this server's (DNS rebinding)",
            403,
            vec![("Host", &rebound), ("Authorization", &auth), json, ("Origin", &rebound_origin)],
        ),
        ("another port's host", 403, vec![("Host", &other_port), ("Authorization", &auth), json, ("Origin", &own)]),
        ("another site's origin", 403, vec![("Authorization", &auth), json, ("Origin", "https://evil.example")]),
        (
            "a request the browser marks cross-site",
            403,
            vec![("Authorization", &auth), json, ("Origin", &own), ("Sec-Fetch-Site", "cross-site")],
        ),
        ("no origin at all", 403, vec![("Authorization", &auth), json]),
        (
            "a no-cors text/plain POST",
            415,
            vec![("Authorization", &auth), ("Content-Type", "text/plain"), ("Origin", &own)],
        ),
    ];
    for (what, status, headers) in &refused {
        let res = post(port, "status", headers);
        assert_eq!(res.status, *status, "{what}");
        assert!(res.text().unwrap().starts_with("astromech-core refused the request"), "{what}");
    }
    // The token in the URL is no token.
    let res = request(port, "POST", &format!("/api/call?token={TOKEN}"), &[json, ("Origin", &own)], Some(b"{}"), GUARD);
    assert_eq!(res.unwrap().status, 401);
    // The event stream takes the same token, and no other site's page.
    let events = "/api/events?topics=status";
    assert_eq!(request(port, "GET", events, &[], None, GUARD).unwrap().status, 401);
    let cross = [("Authorization", auth.as_str()), ("Sec-Fetch-Site", "cross-site")];
    assert_eq!(request(port, "GET", events, &cross, None, GUARD).unwrap().status, 403);
    let rebound = [("Host", rebound.as_str()), ("Authorization", auth.as_str())];
    assert_eq!(request(port, "GET", events, &rebound, None, GUARD).unwrap().status, 403);
    // The page itself is served by this server's name only.
    assert_eq!(request(port, "GET", "/", &[("Host", "evil.example")], None, GUARD).unwrap().status, 403);

    assert!(!s.events.wanted(Topic::Status), "a refused request subscribed");
    assert_eq!(runs_before(&page), json!({ "ok": true, "value": 2 }), "a refused request ran the command");
}

#[test]
fn an_event_reaches_its_topics_subscribers_and_presses_only_those_who_ask() {
    let s = served(Registry::new());
    let mut page = s.subscribe("route,status,callout");
    // Nobody asked for presses: the listener hasn't run.
    assert!(s.feed.try_recv().is_err(), "the press listener ran with no input subscriber");

    let mut binder = s.subscribe("input");
    assert_eq!(s.feed.recv(), Ok(true), "the first input subscriber starts the listener");
    let mut tester = s.subscribe("route%2Cinput");
    let press = json!({"device": "Keyboard", "key": "Key_L", "down": true});
    s.events.publish(Topic::Input, &press);
    s.events.publish(Topic::Route, &json!("settings"));
    s.events.publish(Topic::Callout, &json!({"id": 1, "text": "Docking denied.\nNo free pad."}));
    s.events.publish(Topic::Status, &json!({"killed": true}));

    // The page's stream never carries the press: its first event is the one published after it.
    assert_eq!(page.event().unwrap(), Some(("route".into(), json!("settings"))));
    assert_eq!(page.event().unwrap().unwrap().0, "callout");
    assert_eq!(page.event().unwrap(), Some(("status".into(), json!({"killed": true}))));
    assert_eq!(tester.event().unwrap(), Some(("input".into(), press.clone())));
    assert_eq!(tester.event().unwrap(), Some(("route".into(), json!("settings"))));
    assert_eq!(binder.event().unwrap(), Some(("input".into(), press)));

    // The listener runs until the last input subscriber has gone, and starts again for the next.
    drop(binder);
    drop(tester);
    assert_eq!(s.feed.recv(), Ok(false), "the last input subscriber leaving stops the listener");
    let _again = s.subscribe("input");
    assert_eq!(s.feed.recv(), Ok(true));
    assert!(s.feed.try_recv().is_err(), "one start and one stop per run of the listener");

    let auth = format!("Bearer {TOKEN}");
    for (query, says) in [("?topics=route,keys", "\"keys\" is no topic"), ("", "name the topics")] {
        let headers = [("Authorization", auth.as_str())];
        let res = request(s.port(), "GET", &format!("/api/events{query}"), &headers, None, GUARD).unwrap();
        assert_eq!(res.status, 400, "{query}");
        assert!(res.text().unwrap().contains(says), "{query}");
    }
}

/// Dropping the server ends its thread, closes its port and ends every open stream, stopping the
/// press listener a stream had started.
#[test]
fn dropping_the_server_closes_its_port_and_its_streams() {
    let s = served(Registry::new());
    let port = s.port();
    let mut stream = s.subscribe("input,status");
    assert_eq!(s.feed.recv(), Ok(true));
    let Served { server, events, feed } = s;

    drop(server);
    assert_eq!(feed.recv(), Ok(false), "the stream's input subscription ended with the server");
    assert!(!events.wanted(Topic::Status), "the stream is still subscribed");
    assert!(matches!(stream.event(), Ok(None) | Err(_)), "the stream is still open");
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    assert!(std::net::TcpStream::connect(addr).is_err(), "the port still accepts connections");
}

#[test]
fn the_page_is_served_with_its_policy_and_nothing_outside_its_folder() {
    let d = tempfile::tempdir().unwrap();
    let dist = d.path().join("dist");
    std::fs::create_dir_all(dist.join("assets")).unwrap();
    std::fs::write(dist.join("index.html"), "<!doctype html><div id=app>").unwrap();
    std::fs::write(dist.join("assets/app.js"), "export {};").unwrap();
    std::fs::write(d.path().join("core.json"), "{\"token\":\"secret\"}").unwrap();
    let s = serve_with(Registry::new(), Assets::Dir(dist));
    let get = |path: &str| request(s.port(), "GET", path, &[], None, GUARD).unwrap();

    // No token: the page loads before its script has one.
    let res = get("/");
    assert_eq!((res.status, res.header("content-type")), (200, Some("text/html; charset=utf-8")));
    assert_eq!(res.header("content-security-policy"), Some(CSP));
    assert_eq!(res.text().unwrap(), "<!doctype html><div id=app>");
    let res = get("/assets/app.js");
    assert_eq!((res.status, res.header("content-type")), (200, Some("text/javascript; charset=utf-8")));
    assert_eq!(res.header("content-security-policy"), Some(CSP));

    for missing in ["/../core.json", "/assets/../../core.json", "/assets/nope.js", "/api/nope"] {
        let res = get(missing);
        // An unknown API path is asked for the token first, as every API path is.
        assert_eq!(res.status, if missing.starts_with("/api/") { 401 } else { 404 }, "{missing}");
        assert!(!res.text().unwrap().contains("secret"), "{missing}");
    }
    assert_eq!(request(s.port(), "POST", "/", &[], Some(b""), GUARD).unwrap().status, 405);

    // A build with no page says how to get one.
    let none = served(Registry::new());
    let res = request(none.port(), "GET", "/", &[], None, GUARD).unwrap();
    assert_eq!(res.status, 404);
    assert!(res.text().unwrap().contains("--assets-dir"));
}
