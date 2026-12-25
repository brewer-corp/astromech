//! World mode (`astromech-core --world`): the real core headless in a world's temp copy, with its
//! boundaries' fakes recording what reaches them, and the user's own folders never touched.
#![allow(clippy::disallowed_methods)] // tests are exempt for now (astromech-c7lc)

mod support;

use astromech_api::control::{self, Request};
use astromech_core::http::client::request;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read};
use std::time::Duration;
use support::{files_in, world, WorldCore, HOME_VARS};

/// A hang guard for a read from the core's HTTP server; it decides nothing.
const GUARD: Option<Duration> = Some(Duration::from_secs(60));

/// A built page's folder, as `pnpm build` leaves app/dist: here one file.
fn page() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("index.html"), "<!doctype html><title>astromech</title>").unwrap();
    d
}

/// The world core's HTTP server answers beside its control API: the page from `--assets-dir`,
/// the window's calls with the token `core.json` publishes, and the core's pushes. Presses are
/// listened for only while a page is subscribed to `input`. On quit the server is gone before the
/// process is: its port refuses, and the temp world is removed.
#[test]
fn a_world_core_serves_its_page_its_calls_and_its_pushes_over_http() {
    let dist = page();
    let core = WorldCore::start_serving(&world("minimal"), dist.path());
    let port = core.http_port();
    // What the installed app's shell reads: core.json, with the HTTP port beside the control port.
    let published = control::read_endpoint(&core.app_dir).expect("core.json");
    assert_eq!(published.contact(), core.contact, "core.json and the endpoint line agree");
    assert_ne!(port, core.contact.port, "two listeners");

    let res = request(port, "GET", "/", &[], None, GUARD).unwrap();
    assert_eq!(res.status, 200);
    assert_eq!(
        res.header("content-security-policy"),
        Some("default-src 'self'; connect-src 'self'; style-src 'self' 'unsafe-inline'")
    );
    assert_eq!(res.text().unwrap(), "<!doctype html><title>astromech</title>");

    let status = core.call_window_http("status", None).unwrap();
    assert_eq!(status["app_dir"], json!(core.app_dir), "{status}");
    let e = core.call_window_http("quit", None).unwrap_err();
    assert!(e.starts_with("not allowed: quit"), "{e}");
    // Without the token there is no call.
    let wrong = astromech_core::http::client::call(port, "not-the-token", "status", None, &mut |_| {}).unwrap_err();
    assert!(wrong.contains("401"), "{wrong}");

    // A page that follows the window's page requests and nothing else: no press listener.
    let auth = format!("Bearer {}", core.contact.token);
    let headers = [("Authorization", auth.as_str())];
    let mut pages = request(port, "GET", "/api/events?topics=route", &headers, None, GUARD).unwrap();
    assert_eq!(pages.status, 200);
    // A page with press-to-bind open: the listener runs while it is subscribed.
    let binding = request(port, "GET", "/api/events?topics=input", &headers, None, GUARD).unwrap();
    assert_eq!(binding.status, 200);
    let on = core.call("world_wait", Some(json!({"match": {"kind": "input_feed"}}))).unwrap();
    assert_eq!(on["on"], true, "{on}");

    // The tray's or a second start's "open the window at Settings" reaches the open page.
    let open = Request { route: Some("settings".into()), ..Request::new("open_window") };
    control::call_to(&core.contact, open, None, &mut |_| {}).unwrap();
    assert_eq!(pages.event().unwrap(), Some(("route".into(), json!("settings"))));

    drop(binding);
    let since = on["seq"].as_u64().unwrap() + 1;
    let off = core.call("world_wait", Some(json!({"match": {"kind": "input_feed"}, "since": since}))).unwrap();
    assert_eq!(off["on"], false, "the listener stops when the last input subscriber goes: {off}");

    // Quit with a stream still open: the server doesn't wait for it.
    let app_dir = core.app_dir.clone();
    assert!(core.quit().success());
    assert!(matches!(pages.event(), Ok(None) | Err(_)), "the stream outlived the core");
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    assert!(std::net::TcpStream::connect(addr).is_err(), "the HTTP port still accepts connections");
    if cfg!(not(windows)) {
        assert!(!app_dir.exists(), "the world's temp folder is removed on quit: {}", app_dir.display());
    }
}

/// The core pushes what a page otherwise polls for: its state when it changes (`status`), and
/// each callout's toast as it is made (`callout`). In worlds/journeys/clock a docking request is
/// denied, which the core says aloud and toasts.
#[test]
fn a_world_core_pushes_its_state_and_its_callouts() {
    let core = WorldCore::start(&world("journeys/clock"));
    let auth = format!("Bearer {}", core.contact.token);
    let headers = [("Authorization", auth.as_str())];
    let path = "/api/events?topics=status,callout";
    let mut pushed = request(core.http_port(), "GET", path, &headers, None, GUARD).unwrap();
    assert_eq!(pushed.status, 200);

    // Elite starts: the state changes as the session loads, and each push is the `status` reply.
    core.step("running").unwrap();
    loop {
        let (topic, status) = pushed.event().unwrap().expect("the stream ended");
        assert_eq!(topic, "status");
        assert_eq!(status["app_dir"], json!(core.app_dir), "{status}");
        if status["game"] == "running" && status["active"] == true {
            break;
        }
    }

    core.step("denied").unwrap();
    let toast = loop {
        let (topic, payload) = pushed.event().unwrap().expect("the stream ended");
        if topic == "callout" {
            break payload;
        }
    };
    assert_eq!(toast["text"], "Docking denied. No free pad.", "{toast}");
    // The same toast the window's status poll lists.
    let polled = core.call_window_http("status", None).unwrap();
    assert!(polled["toasts"].as_array().unwrap().contains(&toast), "{polled}");
    assert!(core.quit().success());
}

/// A world asked to serve a folder that holds no built page says so and doesn't start, so a
/// journey run before `pnpm build` fails on its first line, not on a blank page.
#[test]
fn a_world_does_not_start_on_an_assets_folder_without_a_page() {
    let empty = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_astromech-core"))
        .arg("--world")
        .arg(world("minimal"))
        .arg("--assets-dir")
        .arg(empty.path())
        .envs(HOME_VARS.map(|k| (k, home.path())))
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty(), "no endpoint line: {}", String::from_utf8_lossy(&out.stdout));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("no index.html") && err.contains("pnpm build"), "{err}");
    assert!(files_in(home.path()).is_empty(), "it wrote into its home");
}

/// Every variable the core's folders could fall back to points at the helper's empty home,
/// which is still empty after the run ([`WorldCore::quit`] checks it once the core has exited).
#[test]
fn the_minimal_world_runs_headless_and_leaves_the_users_folders_alone() {
    let core = WorldCore::start(&world("minimal"));

    let status = core.call_window("status", None).unwrap();
    assert_eq!(status["app_dir"], json!(core.app_dir), "{status}");
    let config = status["config"].as_str().unwrap().to_string();

    // The window's call opens the config in the editor: the world's opener records it.
    let r = core.call_window("open_config", None).unwrap();
    assert_eq!(r["ok"], true, "{r}");
    let edit = core.call("world_wait", Some(json!({"match": {"kind": "edit"}}))).unwrap();
    assert_eq!(edit["path"], json!(config), "{edit}");
    assert!(std::path::Path::new(&config).is_file(), "the world's config is in its temp copy");

    let r = core.call_window("autostart_on", None).unwrap();
    assert_eq!(r["ok"], true, "{r}");
    let on = core.call("world_wait", Some(json!({"match": {"kind": "autostart", "on": true}}))).unwrap();
    assert!(on["command"].as_str().unwrap().ends_with("--background"), "{on}");
    assert_eq!(core.call_window("status", None).unwrap()["autostart"], true, "status reads the world's Run value");

    // A second start's or the tray's "open the window" is recorded, never started.
    core.call("open_window", None).unwrap();
    let window = core.call("world_wait", Some(json!({"match": {"kind": "window"}}))).unwrap();
    assert_eq!(window["route"], Value::Null, "{window}");

    // Besides the tray's refreshes (autostart_on asks for one).
    let seen = core.call("world_observed", None).unwrap();
    let all = seen["observed"].as_array().unwrap();
    assert_eq!(seen["next"], all.len());
    let kinds: Vec<&Value> = all.iter().map(|o| &o["kind"]).filter(|k| *k != "tray").collect();
    assert_eq!(kinds, [&json!("edit"), &json!("autostart"), &json!("window")], "{seen}");
    let later = core.call("world_observed", Some(json!({"since": 1}))).unwrap();
    let later: Vec<&Value> = later["observed"].as_array().unwrap().iter().filter(|o| o["kind"] != "tray").collect();
    assert_eq!(later, [&on, &window]);

    // The world's commands are local: the window's origin is refused.
    for cmd in ["world_observed", "world_wait"] {
        let e = core.call_window(cmd, None).unwrap_err();
        assert!(e.starts_with("not allowed"), "{cmd}: {e}");
    }

    assert!(files_in(core.home()).is_empty(), "the run wrote into the user's folders: {:?}", files_in(core.home()));
    let app_dir = core.app_dir.clone();
    let exit = core.quit();
    assert!(exit.success(), "{exit:?}");
    // On Windows the core's open files can keep its temp folder; elsewhere it is removed.
    if cfg!(not(windows)) {
        assert!(!app_dir.exists(), "the world's temp folder is removed on quit: {}", app_dir.display());
    }
}

/// A world that switches EDDN and EDSM on, with a commander and a key, has them on: its
/// uploads go to its recorded network, never the real services (astromech-xk0n).
#[test]
fn a_worlds_sharing_switches_are_its_own() {
    let w = tempfile::tempdir().unwrap();
    std::fs::write(
        w.path().join("astromech.toml"),
        "[eddn]\nenabled = true\n[edsm]\nenabled = true\ncommander = \"Jameson\"\n",
    )
    .unwrap();
    std::fs::write(w.path().join("secrets.json"), r#"{"edsm-api-key": "k3y"}"#).unwrap();
    let core = WorldCore::start(w.path());
    let eddn = core.call_window("eddn_log", None).unwrap();
    assert_eq!(eddn["enabled"], true, "{eddn}");
    let edsm = core.call_window("edsm_status", None).unwrap();
    assert_eq!((&edsm["enabled"], &edsm["uploading"]), (&json!(true), &json!(true)), "{edsm}");
    assert_eq!((&edsm["commander"], &edsm["has_key"]), (&json!("Jameson"), &json!(true)), "the rest is the world's");
    assert!(core.quit().success());
}

/// Set by [`a_killed_test_process_ends_its_world_core`] for the copy of this test binary it
/// starts and kills.
const KILLED_PARENT: &str = "ASTROMECH_TEST_KILLED_PARENT";

/// The parent the kill test starts: a world core, its app folder and home on stdout, then
/// nothing until it is killed.
#[test]
#[ignore = "started by a_killed_test_process_ends_its_world_core"]
fn parent_for_the_kill_test() {
    if std::env::var_os(KILLED_PARENT).is_none() {
        return;
    }
    let core = WorldCore::start(&world("minimal"));
    println!("world-core {} {}", core.app_dir.display(), core.home().display());
    let _ = std::io::stdin().read_line(&mut String::new());
}

/// A test process killed outright (a CI cancel) can't drop its [`WorldCore`]; the core sees its
/// stdin close and quits, removing its temp world. The parent's stderr is a pipe the core
/// inherits too, so reading it to its end returns once both have exited: no wait on time.
#[test]
fn a_killed_test_process_ends_its_world_core() {
    let mut parent = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["parent_for_the_kill_test", "--exact", "--ignored", "--nocapture", "--test-threads=1"])
        .env(KILLED_PARENT, "1")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(parent.stdout.take().unwrap());
    let mut stderr = parent.stderr.take().unwrap();
    let line = loop {
        let mut l = String::new();
        assert_ne!(out.read_line(&mut l).unwrap(), 0, "the parent exited before starting its world core");
        // libtest's "test … " may come first on the line.
        if let Some((_, rest)) = l.trim_end().split_once("world-core ") {
            break rest.to_string();
        }
    };
    let (app_dir, home) = line.split_once(' ').unwrap();
    parent.kill().unwrap();
    parent.wait().unwrap();
    // A guard only (finding astromech-1uyn): if the core outlives its parent, its end of the pipe
    // stays open and this read would wait forever.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut err = String::new();
        let _ = stderr.read_to_string(&mut err);
        let _ = tx.send(err);
    });
    let err = rx
        .recv_timeout(std::time::Duration::from_secs(30))
        .expect("the world core outlived its killed parent: the end of its stdin didn't quit it");
    // The killed parent couldn't remove its (empty) home.
    let home = std::path::Path::new(home);
    assert!(files_in(home).is_empty(), "the world core wrote into its home: {:?}", files_in(home));
    std::fs::remove_dir(home).unwrap();
    if cfg!(not(windows)) {
        assert!(!std::path::Path::new(app_dir).exists(), "the world core left its temp world {app_dir}: {err}");
    }
}

/// Window state written over the core's HTTP API (`set_window_state`) survives a core restart
/// that binds a brand-new ephemeral HTTP port (`astromech-l7pn`).
#[test]
fn window_state_survives_a_core_restart_on_a_new_http_port() {
    let keep = tempfile::Builder::new().prefix("astromech-restart-").tempdir().unwrap();
    let plan = r#"{"ship_id":7,"targets":[{"slot":"FrameShiftDrive","blueprint":"FSD_LongRange","grade":5,"experimental":null}],"rolls":[1,2,3,4,5]}"#;
    let picks = r#"[{"kind":"upgrade","gear":"maverick","from":1,"to":3}]"#;
    let preset = "/bindings/Custom.4.2.binds";

    let first = WorldCore::start_in(&world("minimal"), keep.path());
    let port1 = first.http_port();
    assert_eq!(first.call_window_http("window_state", None).unwrap()["entries"], json!({}));
    for (key, value) in
        [("astromech.engineering.plan.7", plan), ("astromech.odyssey.picks", picks), ("astromech.preset", preset)]
    {
        let r = first.call_window_http("set_window_state", Some(json!({ "key": key, "value": value }))).unwrap();
        assert_eq!(r["ok"], true, "{key}: {r}");
    }
    assert!(first.quit().success());

    // Hold the old port briefly so the restarted core must take a different ephemeral HTTP port.
    let _hold = std::net::TcpListener::bind(("127.0.0.1", port1)).ok();
    let second = WorldCore::start_in(&world("minimal"), keep.path());
    drop(_hold);
    assert_ne!(second.http_port(), port1, "restart must bind a new HTTP port");

    let restored = second.call_window_http("window_state", None).unwrap();
    assert_eq!(
        restored["entries"],
        json!({
            "astromech.engineering.plan.7": plan,
            "astromech.odyssey.picks": picks,
            "astromech.preset": preset,
        })
    );

    // Deleting a key with `value: null` persists across a subsequent restart too.
    let r =
        second.call_window_http("set_window_state", Some(json!({ "key": "astromech.preset", "value": null }))).unwrap();
    assert_eq!(r["ok"], true, "{r}");
    assert!(second.quit().success());

    let third = WorldCore::start_in(&world("minimal"), keep.path());
    let after_delete = third.call_window_http("window_state", None).unwrap();
    assert_eq!(
        after_delete["entries"],
        json!({
            "astromech.engineering.plan.7": plan,
            "astromech.odyssey.picks": picks,
        })
    );
    assert!(third.quit().success());
}
