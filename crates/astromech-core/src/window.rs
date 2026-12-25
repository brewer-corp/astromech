//! The app's window: the Electron shell (`shell/`, staged beside the executable as
//! `shell/astromech-window.exe`), which loads the page from the core's HTTP server.
//!
//! The shell runs only while the window is open (mission astromech-p6lu, decision Fork 3): the
//! [`Supervisor`] starts it when the window is asked for, and when the window is closed the
//! shell exits and takes every Chromium process with it. The two talk in JSON lines over the
//! shell's stdin and stdout, as the core does with the voice worker:
//!
//! - to the shell: `init` first, with the HTTP server's port and the run's token (so the token
//!   is never in a command line, which any process of the user can read), then `focus` each
//!   time the window is asked for while it is open, and `quit`;
//! - from the shell: `ready`, `page_loaded`, `route` each time the page changes, and `closed`
//!   before it exits.
//!
//! The end of the shell's stdout is the end of the window, however it ended: closed, killed or
//! crashed. The core carries on either way, and the next open starts a new shell.

use crate::logging::log;
use astromech_api::{control, Recover};
use astromech_store::Paths;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// The folder the shell is staged in, beside the core's executable, and its executable there.
pub const DIR: &str = "shell";
pub const EXE: &str = if cfg!(windows) { "astromech-window.exe" } else { "astromech-window" };

/// What the core sends the shell.
#[derive(Debug, Serialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
enum Cmd<'a> {
    Init {
        http_port: u16,
        token: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        route: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        debug_port: Option<u16>,
        /// Where Chromium keeps the window's profile (its caches, the page's storage).
        #[serde(skip_serializing_if = "Option::is_none")]
        user_data_dir: Option<String>,
    },
    Focus {
        #[serde(skip_serializing_if = "Option::is_none")]
        route: Option<&'a str>,
    },
    Quit,
}

/// What the shell reports. Anything else on its stdout is passed over.
#[derive(Debug, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
enum Event {
    /// The shell took `init`; `pid` is its main process, the one that owns the window.
    Ready { pid: u32 },
    /// The window's first page finished loading, `ms` after the shell's process started.
    PageLoaded {
        #[serde(default)]
        route: Option<String>,
        ms: u64,
    },
    /// The page the window shows changed; none is the start page.
    Route {
        #[serde(default)]
        page: Option<String>,
    },
    /// The window was closed and the shell is exiting.
    Closed,
}

/// Where the core's HTTP server answers, for the shell's `init`.
#[derive(Debug, Clone, PartialEq)]
pub struct Server {
    pub http_port: u16,
    pub token: String,
}

/// How the window's shell is started.
pub struct Shell {
    /// The shell's executable. It is given no arguments: everything it needs comes in `init`.
    pub program: PathBuf,
    /// The file its stderr goes to (Electron's and Chromium's own messages), started over with
    /// each window.
    pub log: PathBuf,
    /// The folder for Chromium's profile, or Electron's default for the user.
    pub user_data: Option<PathBuf>,
    /// `--webview-debug-port`: Chromium's DevTools port, for the smoke tests that drive the page.
    pub debug_port: Option<u16>,
    /// How long a window asked to quit has before its process is ended.
    pub quit_grace: Duration,
    /// The core's HTTP server as it is now, asked for each time a window starts.
    pub server: Box<dyn Fn() -> Result<Server, String> + Send + Sync>,
}

impl Shell {
    /// The shell beside the running executable (`<exe dir>/shell/astromech-window.exe`), for the
    /// core whose endpoint file is in `paths`' app folder. Whether it is there is found out when
    /// a window is asked for.
    pub fn installed(paths: &Paths, debug_port: Option<u16>) -> Shell {
        let app_dir = paths.app_dir().to_path_buf();
        Shell {
            program: paths.exe_dir().join(DIR).join(EXE),
            log: paths.log_dir().join("astromech-window.log"),
            // With the app's other data: beside the exe in the portable layout.
            user_data: Some(paths.data_dir("").join("window")),
            debug_port,
            quit_grace: Duration::from_secs(5),
            server: Box::new(move || {
                let ep = control::read_endpoint(&app_dir).ok_or("the core's control API isn't running")?;
                let http_port = ep.http_port.ok_or("the core's HTTP server, which serves the page, isn't running")?;
                Ok(Server { http_port, token: ep.token })
            }),
        }
    }
}

/// The window as the core knows it, while its shell runs.
#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    /// The shell's main process, which owns the window.
    pub pid: u32,
    /// The page the window shows; none on the start page and before the first page has loaded.
    pub page: Option<String>,
    /// Its first page has loaded.
    pub loaded: bool,
    /// The window is closed (or can't be reached) and its shell is on its way out.
    pub closing: bool,
}

/// A running shell.
struct Live {
    stdin: ChildStdin,
    /// Taken by the shell's reader once its stdout ends, to wait for the exit.
    child: Arc<Mutex<Option<Child>>>,
    window: Window,
    /// The window was asked for while this shell was closing: open a new one, at this page, once
    /// it has gone.
    reopen: Option<Option<String>>,
}

struct Inner {
    shell: Shell,
    live: Mutex<Option<Live>>,
    /// Told on every change to `live`.
    changed: Condvar,
}

/// Starts the window's shell when the window is asked for, follows what it reports, and notices
/// when it has gone. Dropping it closes the window.
pub struct Supervisor(Arc<Inner>);

impl Supervisor {
    pub fn new(shell: Shell) -> Self {
        Supervisor(Arc::new(Inner { shell, live: Mutex::new(None), changed: Condvar::new() }))
    }

    /// Open the window at `route`, or bring the open one to the front and switch it to `route`.
    /// Answers once the shell is started or asked, without waiting for the window: [`window`]
    /// says when its page has loaded.
    ///
    /// [`window`]: Supervisor::window
    pub fn open(&self, route: Option<&str>) -> Result<(), String> {
        let route = route.filter(|r| crate::app::is_page_name(r));
        let mut live = self.0.live.lock().recover();
        match live.as_mut() {
            None => *live = Some(self.0.start(route)?),
            // Its shell is exiting: the reader opens the new window when it has gone. The quit
            // is for a shell that is closing only because it couldn't be reached.
            Some(l) if l.window.closing => {
                l.reopen = Some(route.map(String::from));
                let _ = send(&mut l.stdin, &Cmd::Quit);
            }
            Some(l) => {
                // Windows lets a process take the foreground only when the one that has the
                // right passes it on: a second start passes it to this process (`app::begin`),
                // and this passes it to the shell, whose `focus` then works.
                allow_foreground(l.window.pid);
                match send(&mut l.stdin, &Cmd::Focus { route }) {
                    Ok(()) => log(&format!("window: asked to the front{}", at(route))),
                    // Its stdin is closed, so it is exiting or dead, and its stdout ends next.
                    Err(e) => {
                        log(&format!("window: couldn't reach its shell ({e}); opening a new one when it has gone"));
                        l.window.closing = true;
                        l.reopen = Some(route.map(String::from));
                    }
                }
            }
        }
        drop(live);
        self.0.changed.notify_all();
        Ok(())
    }

    /// The window, while its shell runs: from the start of the shell until its process has gone,
    /// so no window means no Electron or Chromium process of ours is left.
    pub fn window(&self) -> Option<Window> {
        self.0.live.lock().recover().as_ref().map(|l| l.window.clone())
    }

    /// Wait until `until` holds for the window, or for `limit`. Returns the window then, and
    /// whether `until` held.
    // Real time: it waits on another process (the shell), which no clock of the core's moves.
    #[allow(clippy::disallowed_methods)]
    pub fn wait(&self, limit: Duration, until: impl Fn(Option<&Window>) -> bool) -> (Option<Window>, bool) {
        let live = self.0.live.lock().recover();
        let pending = |l: &mut Option<Live>| !until(l.as_ref().map(|l| &l.window));
        let (live, timeout) = self.0.changed.wait_timeout_while(live, limit, pending).recover();
        (live.as_ref().map(|l| l.window.clone()), !timeout.timed_out())
    }

    /// Close the window and wait for its shell to exit: asked to quit first, and ended after
    /// [`Shell::quit_grace`] if it is still there.
    pub fn close(&self) {
        let grace = self.0.shell.quit_grace;
        let child = {
            let mut live = self.0.live.lock().recover();
            let Some(l) = live.as_mut() else { return };
            l.reopen = None;
            l.window.closing = true;
            let _ = send(&mut l.stdin, &Cmd::Quit);
            l.child.clone()
        };
        self.0.changed.notify_all();
        if self.wait(grace, |w| w.is_none()).1 {
            return;
        }
        log(&format!("window: still running {} s after it was asked to quit; ending its process", grace.as_secs_f32()));
        // None once the reader has it, which is then already waiting for the exit.
        if let Some(c) = child.lock().recover().as_mut() {
            let _ = c.kill();
        }
        if !self.wait(grace, |w| w.is_none()).1 {
            log("window: its shell is still running; leaving it");
        }
    }
}

impl Drop for Supervisor {
    fn drop(&mut self) {
        self.close();
    }
}

impl Inner {
    /// Start a shell for a window at `route` and its reader. The caller holds `live`'s lock and
    /// stores the result under it, so the reader sees its own shell there.
    fn start(self: &Arc<Self>, route: Option<&str>) -> Result<Live, String> {
        let shell = &self.shell;
        if !shell.program.is_file() {
            return Err(format!("the window's shell is missing: {}", shell.program.display()));
        }
        let server = (shell.server)()?;
        if let Some(dir) = shell.log.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let log_file = std::fs::File::create(&shell.log).map_err(|e| format!("create {}: {e}", shell.log.display()))?;
        let mut cmd = Command::new(&shell.program);
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::from(log_file));
        // Set in a developer's shell, it would make Electron run as plain Node.
        cmd.env_remove("ELECTRON_RUN_AS_NODE");
        if let Some(dir) = shell.program.parent() {
            cmd.current_dir(dir);
        }
        let mut child = cmd.spawn().map_err(|e| format!("start {}: {e}", shell.program.display()))?;
        let pid = child.id();
        let (mut stdin, stdout) =
            (child.stdin.take().expect("piped stdin"), child.stdout.take().expect("piped stdout"));
        let init = Cmd::Init {
            http_port: server.http_port,
            token: &server.token,
            route,
            debug_port: shell.debug_port,
            user_data_dir: shell.user_data.as_ref().map(|d| d.to_string_lossy().into_owned()),
        };
        let child = Arc::new(Mutex::new(Some(child)));
        let reader =
            send(&mut stdin, &init).map_err(|e| format!("the window's shell took no input: {e}")).and_then(|()| {
                let (inner, child) = (self.clone(), child.clone());
                std::thread::Builder::new()
                    .name("window".into())
                    .spawn(move || inner.read(stdout, &child))
                    .map_err(|e| format!("couldn't start the window's reader: {e}"))
            });
        if let Err(e) = reader {
            if let Some(mut c) = child.lock().recover().take() {
                let _ = c.kill();
                let _ = c.wait();
            }
            return Err(e);
        }
        // A window that opens for a second start comes to the front too.
        allow_foreground(pid);
        log(&format!("window: starting its shell (pid {pid}){}", at(route)));
        Ok(Live { stdin, child, window: Window { pid, page: None, loaded: false, closing: false }, reopen: None })
    }

    /// The reader of one shell, on its own thread: follow what it reports until its stdout
    /// ends, then wait for its exit, forget the window, and open the one asked for meanwhile.
    fn read(self: Arc<Self>, stdout: ChildStdout, child: &Arc<Mutex<Option<Child>>>) {
        let mine = |live: &Option<Live>| live.as_ref().is_some_and(|l| Arc::ptr_eq(&l.child, child));
        let mut closed = false;
        for line in BufReader::new(stdout).lines() {
            let line = match line {
                Ok(l) => l,
                Err(e) if e.kind() == std::io::ErrorKind::InvalidData => continue,
                Err(_) => break,
            };
            // From the first brace: Electron and Chromium write to this stdout too (a blank
            // line at start on Windows), and not always whole lines.
            let Some(event) = line.find('{').and_then(|at| serde_json::from_str::<Event>(&line[at..]).ok()) else {
                continue;
            };
            let mut live = self.live.lock().recover();
            let Some(l) = live.as_mut().filter(|l| Arc::ptr_eq(&l.child, child)) else { continue };
            match event {
                Event::Ready { pid } => l.window.pid = pid,
                Event::PageLoaded { route, ms } => {
                    l.window.loaded = true;
                    l.window.page = route;
                    // scripts/app_cost.py reads this line: a window's open ends here.
                    log(&format!("window: page loaded {ms} ms after start"));
                }
                Event::Route { page } => l.window.page = page,
                Event::Closed => {
                    l.window.closing = true;
                    closed = true;
                }
            }
            drop(live);
            self.changed.notify_all();
        }
        // Outside both locks, so `close` can still end a shell that closed its stdout and stayed.
        let exited = child.lock().recover().take();
        let status = exited.map(|mut c| c.wait());
        let mut live = self.live.lock().recover();
        let old = if mine(&live) { live.take() } else { None };
        if closed {
            log("window: closed");
        } else {
            let how = match status {
                Some(Ok(s)) => s.to_string(),
                Some(Err(e)) => format!("unknown status: {e}"),
                None => "exit status unknown".into(),
            };
            log(&format!(
                "window: its shell exited without closing the window ({how}); its log is {}",
                self.shell.log.display()
            ));
        }
        if let Some(route) = old.and_then(|l| l.reopen) {
            match self.start(route.as_deref()) {
                Ok(l) => *live = Some(l),
                Err(e) => log(&format!("couldn't open the app window again: {e}")),
            }
        }
        drop(live);
        self.changed.notify_all();
    }
}

/// " at <page>", for a log line.
fn at(route: Option<&str>) -> String {
    route.map(|r| format!(" at {r}")).unwrap_or_default()
}

fn send(stdin: &mut ChildStdin, cmd: &Cmd) -> std::io::Result<()> {
    let line = serde_json::to_string(cmd)?;
    writeln!(stdin, "{line}")?;
    stdin.flush()
}

/// Let process `pid` bring its window to the front, if this process may do so itself now
/// (Windows' `AllowSetForegroundWindow`; nothing elsewhere). A process may when the commander's
/// last input went to it, when the foreground process started it, or when a process that could
/// passed it on with this call. The right lasts until the next input.
pub fn allow_foreground(pid: u32) {
    #[cfg(windows)]
    // SAFETY: the call takes a process id by value and fails on one that isn't running.
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(pid);
    }
    #[cfg(not(windows))]
    let _ = pid;
}
