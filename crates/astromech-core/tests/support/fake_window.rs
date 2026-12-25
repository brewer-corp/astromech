//! A stand-in for the window's Electron shell (`shell/`), which tests/window.rs starts in its
//! place: the shell's side of the JSON lines the core's window supervisor speaks
//! (`astromech_core::window`), with no window behind it. It takes `init`, reports a page loaded
//! at the route it was given, answers `focus` with the page it was sent to, and on `quit` reports
//! the window closed and exits, as the shell does.
//!
//! Its stderr, which the supervisor sends to the window's log, holds what it was started with
//! (`argv`) and each line it was sent (`got`), for the tests to read once it has exited.
//!
//! A test has no hand on a window but the pages it asks for, so four page names stand for what
//! happens to a real one: `close` is the commander's click on X, `crash` the shell's death,
//! `linger` a click on X whose shell takes its time to exit (it goes at the next line it is sent,
//! or when its stdin ends), and `hang` a shell that stops listening and never exits by itself.

use serde_json::{json, Value};
use std::io::{BufRead, Write};

fn emit(event: &Value) {
    let mut out = std::io::stdout().lock();
    writeln!(out, "{event}").and_then(|()| out.flush()).expect("the supervisor reads this stdout");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    eprintln!("argv {}", json!(args));
    let mut lines = std::io::stdin().lock().lines();
    let mut next = move || {
        let line = lines.next()?.ok()?;
        eprintln!("got {line}");
        serde_json::from_str::<Value>(&line).ok()
    };
    let Some(init) = next().filter(|l| l["cmd"] == "init") else { std::process::exit(2) };
    // Electron and Chromium write to the shell's stdout too, and not always whole lines; the
    // supervisor passes over what isn't an event.
    println!("\r\n[1225/000000.000:INFO:fake_window.rs] not an event");
    print!("Fontconfig warning ");
    emit(&json!({"event": "ready", "pid": std::process::id()}));
    emit(&json!({"event": "page_loaded", "route": init["route"], "ms": 7}));
    let mut lingering = false;
    while let Some(line) = next() {
        if lingering {
            std::process::exit(0);
        }
        match (line["cmd"].as_str(), line["route"].as_str()) {
            (Some("focus"), Some("crash")) => std::process::exit(3),
            (Some("focus"), Some("close")) | (Some("quit"), _) => {
                emit(&json!({"event": "closed"}));
                std::process::exit(0);
            }
            (Some("focus"), Some("linger")) => {
                emit(&json!({"event": "closed"}));
                lingering = true;
            }
            (Some("focus"), Some("hang")) => {
                emit(&json!({"event": "route", "page": "hang"}));
                loop {
                    std::thread::park();
                }
            }
            (Some("focus"), page) => emit(&json!({"event": "route", "page": page})),
            _ => {}
        }
    }
    // The supervisor has gone: so does the shell, window and all.
}
