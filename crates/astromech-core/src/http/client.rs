//! A small blocking client of the core's HTTP server, for tests that call the core as the page
//! does (as `astromech_api::control::call_window` is for the control API). It writes the request
//! itself, so a test can send any `Host`, `Origin` or token, and reads the response as it
//! arrives: a call's progress lines before its reply, an event stream frame by frame.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

const CONNECT: Duration = Duration::from_secs(2);

/// A response whose head has been read; the body is read as it arrives.
pub struct Response {
    pub status: u16,
    /// The header names in lower case.
    pub headers: Vec<(String, String)>,
    body: BufReader<Body>,
}

/// The response's body, decoded: chunked, of a known length, or until the server closes.
enum Body {
    Chunked { from: BufReader<TcpStream>, left: usize, done: bool },
    Sized(std::io::Take<BufReader<TcpStream>>),
    ToClose(BufReader<TcpStream>),
}

impl Read for Body {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Body::Sized(r) => r.read(buf),
            Body::ToClose(r) => r.read(buf),
            Body::Chunked { done: true, .. } => Ok(0),
            Body::Chunked { from, left, done } => {
                if *left == 0 {
                    let mut size = String::new();
                    from.read_line(&mut size)?;
                    let hex = size.trim().split(';').next().unwrap_or_default();
                    *left = usize::from_str_radix(hex, 16)
                        .map_err(|e| std::io::Error::other(format!("chunk size {size:?}: {e}")))?;
                    if *left == 0 {
                        *done = true;
                        return Ok(0);
                    }
                }
                let want = buf.len().min(*left);
                let n = from.read(&mut buf[..want])?;
                *left -= n;
                if *left == 0 && n > 0 {
                    // The chunk's closing CRLF.
                    from.read_exact(&mut [0; 2])?;
                }
                Ok(n)
            }
        }
    }
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    /// The body's next line, without its line end; None once the body has ended.
    pub fn line(&mut self) -> std::io::Result<Option<String>> {
        let mut line = String::new();
        if self.body.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        Ok(Some(line.trim_end_matches(['\r', '\n']).to_string()))
    }

    /// The rest of the body.
    pub fn text(mut self) -> std::io::Result<String> {
        let mut s = String::new();
        self.body.read_to_string(&mut s)?;
        Ok(s)
    }

    /// An event stream's next event, as `(topic, payload)`; comment frames are skipped. None once
    /// the stream has ended.
    pub fn event(&mut self) -> std::io::Result<Option<(String, Value)>> {
        let (mut topic, mut data) = (None, None);
        while let Some(line) = self.line()? {
            if let Some(t) = line.strip_prefix("event: ") {
                topic = Some(t.to_string());
            } else if let Some(d) = line.strip_prefix("data: ") {
                data = Some(serde_json::from_str(d).map_err(std::io::Error::other)?);
            } else if line.is_empty() {
                if let (Some(t), Some(d)) = (topic.take(), data.take()) {
                    return Ok(Some((t, d)));
                }
            }
        }
        Ok(None)
    }
}

/// Send one request to the server on 127.0.0.1:`port` and read the response's head. `headers`
/// are sent as given; `Host` is the server's own unless they name one. `timeout` bounds each wait
/// for the response's bytes; None waits until they come or the connection drops.
pub fn request(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&[u8]>,
    timeout: Option<Duration>,
) -> std::io::Result<Response> {
    let mut s = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), CONNECT)?;
    s.set_read_timeout(timeout)?;
    let mut head = format!("{method} {path} HTTP/1.1\r\nConnection: close\r\n");
    if !headers.iter().any(|(k, _)| k.eq_ignore_ascii_case("host")) {
        head += &format!("Host: 127.0.0.1:{port}\r\n");
    }
    for (k, v) in headers {
        head += &format!("{k}: {v}\r\n");
    }
    if let Some(b) = body {
        head += &format!("Content-Length: {}\r\n", b.len());
    }
    head += "\r\n";
    s.write_all(head.as_bytes())?;
    s.write_all(body.unwrap_or_default())?;

    let mut from = BufReader::new(s);
    let mut line = String::new();
    from.read_line(&mut line)?;
    let status = line
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .ok_or_else(|| std::io::Error::other(format!("not an HTTP status line: {line:?}")))?;
    let mut headers = vec![];
    loop {
        line.clear();
        from.read_line(&mut line)?;
        let Some((k, v)) = line.trim_end().split_once(':') else { break };
        headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
    }
    let find = |name: &str| headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str());
    let body = if find("transfer-encoding").is_some_and(|v| v.eq_ignore_ascii_case("chunked")) {
        Body::Chunked { from, left: 0, done: false }
    } else if let Some(n) = find("content-length").and_then(|v| v.parse().ok()) {
        Body::Sized(from.take(n))
    } else {
        Body::ToClose(from)
    };
    Ok(Response { status, headers, body: BufReader::new(body) })
}

/// The headers the page's own requests carry: the bearer token, and for a call its JSON type and
/// the server's origin.
pub fn page_headers(port: u16, token: &str) -> [(String, String); 3] {
    [
        ("Authorization".into(), format!("Bearer {token}")),
        ("Content-Type".into(), "application/json".into()),
        ("Origin".into(), format!("http://127.0.0.1:{port}")),
    ]
}

/// The window's call of `cmd` over `POST /api/call`, as the page makes it: the command's value,
/// or the error the core gave, or why the server refused the request. Progress values go to
/// `on_progress` as they arrive. It waits until the core answers or the connection drops.
pub fn call(
    port: u16,
    token: &str,
    cmd: &str,
    args: Option<Value>,
    on_progress: &mut dyn FnMut(Value),
) -> Result<Value, String> {
    let headers = page_headers(port, token);
    let headers: Vec<(&str, &str)> = headers.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let body = json!({ "cmd": cmd, "args": args }).to_string();
    let mut res = request(port, "POST", "/api/call", &headers, Some(body.as_bytes()), None)
        .map_err(|e| format!("calling the core over HTTP: {e}"))?;
    if res.status != 200 {
        let status = res.status;
        return Err(format!("the core's HTTP server answered {cmd} with {status}: {}", res.text().unwrap_or_default()));
    }
    loop {
        let line = match res.line() {
            Ok(Some(l)) => l,
            Ok(None) => return Err(format!("the core closed the response before answering {cmd}")),
            Err(e) => return Err(format!("waiting for the core's reply to {cmd}: {e}")),
        };
        let mut v: Value = serde_json::from_str(&line).map_err(|e| format!("reading the core's reply: {e}"))?;
        if let Some(p) = v.get_mut("progress") {
            on_progress(p.take());
        } else if v["ok"] == true {
            return Ok(v["value"].take());
        } else {
            return Err(v["error"].as_str().unwrap_or("the core gave no reason").to_string());
        }
    }
}
