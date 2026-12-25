//! The window supervisor (astromech_core::window) against a real child process: the stand-in
//! for the Electron shell in tests/support/fake_window.rs, which speaks the shell's side of the
//! protocol with no window behind it. Each wait is for something the supervisor learned from
//! the child; the limit on it only ends a run that would hang.
#![allow(clippy::disallowed_methods)] // tests are exempt for now (astromech-c7lc)

use astromech_core::window::{Server, Shell, Supervisor, Window};
use std::path::{Path, PathBuf};
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(60);

/// How the stand-in shell is started, its files in `dir`.
fn shell(dir: &Path) -> Shell {
    Shell {
        program: PathBuf::from(env!("CARGO_BIN_EXE_fake-window")),
        log: dir.join("logs").join("window.log"),
        user_data: Some(dir.join("profile")),
        debug_port: Some(9222),
        quit_grace: LIMIT,
        server: Box::new(|| Ok(Server { http_port: 4321, token: "run-token".into() })),
    }
}

fn supervisor(dir: &Path) -> Supervisor {
    Supervisor::new(shell(dir))
}

/// The window once `until` holds for it.
fn wait(s: &Supervisor, what: &str, until: impl Fn(Option<&Window>) -> bool) -> Option<Window> {
    let (window, held) = s.wait(LIMIT, until);
    assert!(held, "waited {LIMIT:?} for {what}; the window is {window:?}");
    window
}

fn loaded(w: Option<&Window>) -> bool {
    w.is_some_and(|w| w.loaded && !w.closing)
}

/// What the stand-in wrote to the window's log: its arguments, and each line it was sent.
fn shell_log(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("logs").join("window.log")).unwrap()
}

/// The core's own log lines, which every test in this process shares.
fn core_log() -> String {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    let dir = DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        astromech_core::logging::init(d.path(), false);
        d
    });
    std::fs::read_to_string(astromech_log::file(dir.path(), astromech_log::CORE)).unwrap_or_default()
}

/// The whole of a window's life. Everything the shell needs reaches it in `init` on its stdin
/// (the token is never an argument), the supervisor follows the page it reports, the line the
/// cost script times an open by is logged, and dropping the supervisor (the app quitting)
/// closes the window and waits for the shell to go.
#[test]
fn a_window_opens_at_its_page_and_closes_with_the_app() {
    core_log();
    let dir = tempfile::tempdir().unwrap();
    let s = supervisor(dir.path());
    assert_eq!(s.window(), None);

    s.open(Some("settings")).unwrap();
    let w = wait(&s, "the page to load", loaded).unwrap();
    assert_eq!(w.page.as_deref(), Some("settings"));
    assert!(core_log().contains("window: page loaded 7 ms after start"), "{}", core_log());

    drop(s);
    let log = shell_log(dir.path());
    let profile = serde_json::to_string(&dir.path().join("profile")).unwrap();
    let init = format!(
        r#"got {{"cmd":"init","http_port":4321,"token":"run-token","route":"settings","debug_port":9222,"user_data_dir":{profile}}}"#
    );
    assert_eq!(log.lines().collect::<Vec<_>>(), ["argv []", &init, r#"got {"cmd":"quit"}"#], "{log}");
    assert!(core_log().contains("window: closed"));
}

/// Asked for again while it is open, the window is sent to the front and to the page, in the
/// same shell. A route that isn't a page's name is not passed on.
#[test]
fn opening_an_open_window_brings_it_to_the_front_at_the_page() {
    let dir = tempfile::tempdir().unwrap();
    let s = supervisor(dir.path());
    s.open(Some("../settings")).unwrap();
    let first = wait(&s, "the page to load", loaded).unwrap();
    assert_eq!(first.page, None);

    s.open(Some("engineering")).unwrap();
    let w = wait(&s, "the page to change", |w| w.is_some_and(|w| w.page.as_deref() == Some("engineering"))).unwrap();
    assert_eq!(w.pid, first.pid, "the same shell");
    s.open(None).unwrap();
    wait(&s, "the start page", |w| w.is_some_and(|w| w.page.is_none()));

    drop(s);
    let log = shell_log(dir.path());
    let sent: Vec<&str> = log.lines().skip(1).map(|l| l.split_once("\"cmd\":").unwrap().1).collect();
    assert!(sent[0].starts_with(r#""init""#) && !sent[0].contains("route"), "{log}");
    assert_eq!(sent[1..], [r#""focus","route":"engineering"}"#, r#""focus"}"#, r#""quit"}"#]);
}

/// The commander closes the window: its shell exits, no window is left, and the next open
/// starts a new shell.
#[test]
fn a_closed_window_is_gone_and_opens_again() {
    let dir = tempfile::tempdir().unwrap();
    let s = supervisor(dir.path());
    s.open(None).unwrap();
    wait(&s, "the page to load", loaded);
    s.open(Some("close")).unwrap();
    wait(&s, "the shell to exit", |w| w.is_none());

    s.open(Some("settings")).unwrap();
    let w = wait(&s, "the new window's page to load", loaded).unwrap();
    assert_eq!(w.page.as_deref(), Some("settings"));
}

/// The shell dies with the window open: its stdout ends with no `closed`, the supervisor (and
/// with it the core) carries on with no window, says so in the log, and the next open starts a
/// new shell.
#[test]
fn a_shell_that_dies_is_noticed_and_the_next_open_starts_a_new_one() {
    core_log();
    let dir = tempfile::tempdir().unwrap();
    let s = supervisor(dir.path());
    s.open(None).unwrap();
    wait(&s, "the page to load", loaded);
    s.open(Some("crash")).unwrap();
    wait(&s, "the shell's exit to be noticed", |w| w.is_none());
    assert!(core_log().contains("window: its shell exited without closing the window (exit"), "{}", core_log());

    s.open(Some("settings")).unwrap();
    let w = wait(&s, "the new window's page to load", loaded).unwrap();
    assert_eq!(w.page.as_deref(), Some("settings"));
}

/// The window is asked for while its shell is still exiting after a close: nothing is sent to
/// the window that has gone, and a new one opens at the page once the old shell has exited.
#[test]
fn a_window_asked_for_while_it_closes_opens_once_the_old_shell_has_gone() {
    let dir = tempfile::tempdir().unwrap();
    let s = supervisor(dir.path());
    s.open(None).unwrap();
    let first = wait(&s, "the page to load", loaded).unwrap();
    s.open(Some("linger")).unwrap();
    let closing = wait(&s, "the window to close", |w| w.is_some_and(|w| w.closing)).unwrap();
    assert_eq!(closing.pid, first.pid, "still its shell, until that has exited");

    s.open(Some("settings")).unwrap();
    let w = wait(&s, "the new window's page to load", loaded).unwrap();
    assert_eq!(w.page.as_deref(), Some("settings"));
    drop(s);
    // The new shell started over the log; it was sent its own init and the quit, and no focus.
    let log = shell_log(dir.path());
    assert!(
        log.contains(r#""cmd":"init""#) && log.contains(r#""route":"settings""#) && !log.contains("focus"),
        "{log}"
    );
}

/// A shell that no longer listens is ended when the app quits, once its time to quit is up.
#[test]
fn a_shell_that_ignores_quit_is_ended() {
    core_log();
    let dir = tempfile::tempdir().unwrap();
    let s = Supervisor::new(Shell { quit_grace: Duration::from_millis(50), ..shell(dir.path()) });
    s.open(None).unwrap();
    wait(&s, "the page to load", loaded);
    s.open(Some("hang")).unwrap();
    wait(&s, "the shell to stop listening", |w| w.is_some_and(|w| w.page.as_deref() == Some("hang")));

    s.close();
    assert_eq!(s.window(), None);
    assert!(core_log().contains("ending its process"), "{}", core_log());
}

/// With no HTTP server to load the page from, or no shell installed, an open is refused with
/// the reason and nothing is started.
#[test]
fn an_open_is_refused_without_a_server_or_a_shell() {
    let dir = tempfile::tempdir().unwrap();
    let no_server: Result<Server, String> = Err("the core's HTTP server isn't running".into());
    let s = Supervisor::new(Shell { server: Box::new(move || no_server.clone()), ..shell(dir.path()) });
    assert_eq!(s.open(None), Err("the core's HTTP server isn't running".into()));
    assert_eq!(s.window(), None);

    let missing = dir.path().join("shell").join(astromech_core::window::EXE);
    let s = Supervisor::new(Shell { program: missing.clone(), ..shell(dir.path()) });
    assert_eq!(s.open(None), Err(format!("the window's shell is missing: {}", missing.display())));
    assert_eq!(s.window(), None);
}
