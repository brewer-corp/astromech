//! Supervised GPUI 0.3 HUD helper (`astromech-hud.exe`) for branded native desktop surfaces
//! (mission `astromech-p6lu`, decision Fork 6).
//!
//! `astromech-core.exe` stays 100% GPU-free and talks to `astromech-hud.exe` over stdin/stdout
//! JSON lines (`astromech_hud::protocol`), mirroring [`crate::window::Supervisor`]. If the
//! helper is missing, fails D3D11 initialization, times out during handshake, or aborts
//! unexpectedly (including on `DXGI_ERROR_DEVICE_REMOVED`), the supervisor logs the failure
//! and invokes `on_unavailable` so the host falls back seamlessly to the native `tray-icon`
//! Win32 menu without interrupting voice, push-to-talk, the kill switch, Raw Input, HTTP/SSE,
//! or the Electron window.
//!
//! The helper draws two surfaces: the tray popover, and the in-flight corner callout card
//! ([`HudSupervisor::show_callout`], what the installed app's `Ui::show_callout` calls). The
//! card never takes the foreground, so showing it needs no `AllowSetForegroundWindow`.

use crate::logging::log;
use crate::tray::Id;
use astromech_api::Recover;
use astromech_hud::{CalloutCard, HudCmd, HudEvent, PopoverAnchor, PopoverState};
use astromech_store::Paths;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

pub use astromech_hud::EXE;

/// Action callback invoked when the commander clicks an item in the GPUI tray popover.
pub type ActionHandler = Arc<dyn Fn(Id) + Send + Sync>;
/// Callback invoked when the HUD helper becomes unavailable (missing, GPU init failure,
/// handshake timeout, or unexpected exit/abort) so the host activates native menu fallback.
pub type UnavailableHandler = Arc<dyn Fn(String) + Send + Sync>;

/// How the HUD helper is started and supervised.
pub struct HudConfig {
    /// Path to `astromech-hud.exe` (beside `astromech-core.exe` in an install).
    pub program: PathBuf,
    /// Optional extra CLI arguments (empty in production; used by tests for fault injection).
    pub args: Vec<String>,
    /// File receiving the helper's stderr (`logs/astromech-hud.log`).
    pub log: PathBuf,
    /// The title of the game's window: the corner callout card goes on its monitor (the
    /// primary one while no such window is open, or with none named).
    pub game_window: Option<String>,
    /// How long [`HudSupervisor::start`] waits for the initial `Ready` handshake.
    pub handshake_timeout: Duration,
    /// How long [`HudSupervisor::close`] waits after `Quit` before terminating the child.
    pub quit_grace: Duration,
    pub on_action: ActionHandler,
    pub on_unavailable: UnavailableHandler,
}

impl HudConfig {
    /// The installed helper beside `astromech-core.exe`.
    pub fn installed(paths: &Paths, on_action: ActionHandler, on_unavailable: UnavailableHandler) -> Self {
        Self {
            program: paths.exe_dir().join(EXE),
            args: Vec::new(),
            log: paths.log_dir().join("astromech-hud.log"),
            game_window: Some(astromech_input::exec::platform::GAME_WINDOW_TITLE.into()),
            handshake_timeout: Duration::from_secs(5),
            quit_grace: Duration::from_secs(3),
            on_action,
            on_unavailable,
        }
    }
}

/// Observable lifecycle state of the supervised HUD helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HudStatus {
    /// Not started yet.
    Idle,
    /// Spawned; waiting for the initial `Ready` handshake.
    Starting { pid: u32 },
    /// Healthy and ready for commands. `callout_open`: the corner callout card is on screen.
    Ready { pid: u32, popover_open: bool, callout_open: bool },
    /// Unavailable (missing exe, D3D11 init failed, timeout, or crashed); native menu fallback active.
    Unavailable { reason: String },
    /// Shut down cleanly via [`HudSupervisor::close`].
    Stopped,
}

struct Live {
    stdin: ChildStdin,
    child: Arc<Mutex<Option<Child>>>,
}

struct State {
    status: HudStatus,
    live: Option<Live>,
    stopping: bool,
    notified_unavailable: bool,
}

struct Inner {
    cfg: HudConfig,
    state: Mutex<State>,
    changed: Condvar,
}

/// Supervises the `astromech-hud.exe` child process. Dropping it closes the helper cleanly.
pub struct HudSupervisor(Arc<Inner>);

impl HudSupervisor {
    pub fn new(cfg: HudConfig) -> Self {
        Self(Arc::new(Inner {
            cfg,
            state: Mutex::new(State {
                status: HudStatus::Idle,
                live: None,
                stopping: false,
                notified_unavailable: false,
            }),
            changed: Condvar::new(),
        }))
    }

    /// Start `astromech-hud.exe` and wait up to `handshake_timeout` for `Ready`.
    /// On any failure, transitions to [`HudStatus::Unavailable`], fires `on_unavailable`,
    /// logs the reason, and returns `Err` without panicking.
    // Real time: waits on an external child process handshake, outside the core's simulation clock.
    #[allow(clippy::disallowed_methods)]
    pub fn start(&self) -> Result<u32, String> {
        let cfg = &self.0.cfg;
        if !cfg.program.is_file() {
            let reason = format!("HUD helper is missing: {}", cfg.program.display());
            self.0.mark_unavailable(reason.clone());
            return Err(reason);
        }
        if let Some(dir) = cfg.log.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let log_file = match std::fs::File::create(&cfg.log) {
            Ok(f) => f,
            Err(e) => {
                let reason = format!("create {}: {e}", cfg.log.display());
                self.0.mark_unavailable(reason.clone());
                return Err(reason);
            }
        };

        let mut cmd = Command::new(&cfg.program);
        cmd.args(&cfg.args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::from(log_file));
        if let Some(dir) = cfg.program.parent() {
            cmd.current_dir(dir);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let reason = format!("start {}: {e}", cfg.program.display());
                self.0.mark_unavailable(reason.clone());
                return Err(reason);
            }
        };
        let spawned_pid = child.id();
        let (mut stdin, stdout) =
            (child.stdin.take().expect("piped stdin"), child.stdout.take().expect("piped stdout"));
        let child_arc = Arc::new(Mutex::new(Some(child)));

        let init = HudCmd::Init { core_pid: Some(std::process::id()), game_window: cfg.game_window.clone() };
        if let Err(e) = send(&mut stdin, &init) {
            kill_and_reap(&child_arc);
            let reason = format!("HUD helper took no init command: {e}");
            self.0.mark_unavailable(reason.clone());
            return Err(reason);
        }

        {
            let mut st = self.0.state.lock().recover();
            st.status = HudStatus::Starting { pid: spawned_pid };
            st.live = Some(Live { stdin, child: child_arc.clone() });
            st.stopping = false;
            st.notified_unavailable = false;
        }
        self.0.changed.notify_all();

        let inner_reader = self.0.clone();
        let child_reader = child_arc.clone();
        if let Err(e) =
            std::thread::Builder::new().name("hud".into()).spawn(move || inner_reader.read(stdout, &child_reader))
        {
            let mut st = self.0.state.lock().recover();
            st.live = None;
            drop(st);
            kill_and_reap(&child_arc);
            let reason = format!("couldn't start HUD reader thread: {e}");
            self.0.mark_unavailable(reason.clone());
            return Err(reason);
        }

        let (status, completed) = self.wait(cfg.handshake_timeout, |s| !matches!(s, HudStatus::Starting { .. }));
        if !completed {
            let reason = format!("HUD helper handshake timed out after {} ms", cfg.handshake_timeout.as_millis());
            log(&format!("hud: {reason}; terminating helper and falling back to native tray menu"));
            {
                let mut st = self.0.state.lock().recover();
                st.stopping = true;
                st.live = None;
            }
            kill_and_reap(&child_arc);
            self.0.mark_unavailable(reason.clone());
            return Err(reason);
        }

        match status {
            HudStatus::Ready { pid, .. } => {
                log(&format!("hud: ready (pid {pid})"));
                Ok(pid)
            }
            HudStatus::Unavailable { reason } => Err(reason),
            other => {
                let reason = format!("HUD helper did not become ready ({other:?})");
                self.0.mark_unavailable(reason.clone());
                Err(reason)
            }
        }
    }

    /// Current helper lifecycle status.
    pub fn status(&self) -> HudStatus {
        self.0.state.lock().recover().status.clone()
    }

    /// True while the helper is running and ready to display the GPUI popover.
    pub fn is_ready(&self) -> bool {
        matches!(self.0.state.lock().recover().status, HudStatus::Ready { .. })
    }

    /// True while the GPUI tray popover is currently open.
    pub fn popover_open(&self) -> bool {
        matches!(self.0.state.lock().recover().status, HudStatus::Ready { popover_open: true, .. })
    }

    /// Open (or update & reposition) the branded tray popover at physical coordinates `anchor`.
    /// Calls `AllowSetForegroundWindow(hud_pid)` first so the helper can activate and receive
    /// `Esc` + click-away dismissal.
    pub fn show_popover(&self, anchor: PopoverAnchor, state: PopoverState) -> Result<(), String> {
        let send_res = {
            let mut st = self.0.state.lock().recover();
            let pid = match &st.status {
                HudStatus::Ready { pid, .. } => *pid,
                HudStatus::Unavailable { reason } => return Err(reason.clone()),
                other => return Err(format!("HUD helper is not ready ({other:?})")),
            };
            crate::window::allow_foreground(pid);
            let Some(live) = st.live.as_mut() else {
                return Err("HUD helper pipe is closed".into());
            };
            send(&mut live.stdin, &HudCmd::ShowPopover { anchor, state })
        };
        if let Err(e) = send_res {
            let reason = format!("couldn't reach HUD helper: {e}");
            self.0.mark_unavailable(reason.clone());
            return Err(reason);
        }
        Ok(())
    }

    /// Push updated state into an already-open popover (no-op if closed or unavailable).
    pub fn update_popover(&self, state: PopoverState) {
        let mut st = self.0.state.lock().recover();
        if !matches!(st.status, HudStatus::Ready { popover_open: true, .. }) {
            return;
        }
        if let Some(live) = st.live.as_mut() {
            if let Err(e) = send(&mut live.stdin, &HudCmd::UpdatePopover { state }) {
                drop(st);
                self.0.mark_unavailable(format!("couldn't update HUD popover: {e}"));
            }
        }
    }

    /// Hide the tray popover if currently open.
    pub fn hide_popover(&self) {
        let mut st = self.0.state.lock().recover();
        if !matches!(st.status, HudStatus::Ready { popover_open: true, .. }) {
            return;
        }
        if let Some(live) = st.live.as_mut() {
            let _ = send(&mut live.stdin, &HudCmd::HidePopover);
        }
    }

    /// Show `card` in the corner callout popup, in place of the card it shows. The popup never
    /// takes the foreground and passes clicks through. False when the helper isn't ready, so
    /// nothing was shown.
    pub fn show_callout(&self, card: &CalloutCard) -> bool {
        let sent = {
            let mut st = self.0.state.lock().recover();
            if !matches!(st.status, HudStatus::Ready { .. }) {
                return false;
            }
            let Some(live) = st.live.as_mut() else { return false };
            send(&mut live.stdin, &HudCmd::ShowCallout { card: card.clone() })
        };
        match sent {
            Ok(()) => true,
            Err(e) => {
                self.0.mark_unavailable(format!("couldn't reach HUD helper: {e}"));
                false
            }
        }
    }

    /// Hide the corner callout popup. Sent whenever the helper is ready, not only once it has
    /// said the card is up: a hide can follow a show before the helper has answered it.
    pub fn hide_callout(&self) {
        let mut st = self.0.state.lock().recover();
        if !matches!(st.status, HudStatus::Ready { .. }) {
            return;
        }
        if let Some(live) = st.live.as_mut() {
            let _ = send(&mut live.stdin, &HudCmd::HideCallout);
        }
    }

    /// Wait until `until` holds for the helper's [`HudStatus`], or until `limit` elapses.
    // Real time: waits on another process (the HUD helper).
    #[allow(clippy::disallowed_methods)]
    pub fn wait(&self, limit: Duration, until: impl Fn(&HudStatus) -> bool) -> (HudStatus, bool) {
        let st = self.0.state.lock().recover();
        let (st, timeout) = self.0.changed.wait_timeout_while(st, limit, |s| !until(&s.status)).recover();
        (st.status.clone(), !timeout.timed_out())
    }

    /// Ask the HUD helper to exit cleanly, killing it after `quit_grace` if it does not exit.
    pub fn close(&self) {
        let grace = self.0.cfg.quit_grace;
        let child = {
            let mut st = self.0.state.lock().recover();
            st.stopping = true;
            let Some(mut live) = st.live.take() else {
                if matches!(st.status, HudStatus::Idle) {
                    st.status = HudStatus::Stopped;
                }
                return;
            };
            let _ = send(&mut live.stdin, &HudCmd::Quit);
            // Drop stdin so EOF also wakes a helper that missed Quit.
            drop(live.stdin);
            live.child
        };
        self.0.changed.notify_all();
        if self.wait(grace, |s| matches!(s, HudStatus::Stopped | HudStatus::Unavailable { .. })).1 {
            return;
        }
        log(&format!("hud: still running {} s after quit; ending its process", grace.as_secs_f32()));
        kill_and_reap(&child);
        {
            let mut st = self.0.state.lock().recover();
            if !matches!(st.status, HudStatus::Unavailable { .. }) {
                st.status = HudStatus::Stopped;
            }
        }
        self.0.changed.notify_all();
    }
}

impl Drop for HudSupervisor {
    fn drop(&mut self) {
        self.close();
    }
}

impl Inner {
    fn mark_unavailable(&self, reason: String) {
        let should_notify = {
            let mut st = self.state.lock().recover();
            st.live = None;
            let first = !st.notified_unavailable;
            if first {
                st.status = HudStatus::Unavailable { reason: reason.clone() };
                st.notified_unavailable = true;
            }
            first
        };
        if should_notify {
            log(&format!("hud: unavailable ({reason}); falling back to native tray menu"));
            (self.cfg.on_unavailable)(reason);
        }
        self.changed.notify_all();
    }

    fn read(self: Arc<Self>, stdout: ChildStdout, child: &Arc<Mutex<Option<Child>>>) {
        for line in BufReader::new(stdout).lines() {
            let line = match line {
                Ok(l) => l,
                Err(e) if e.kind() == std::io::ErrorKind::InvalidData => continue,
                Err(_) => break,
            };
            let Some(event) = line.find('{').and_then(|at| serde_json::from_str::<HudEvent>(&line[at..]).ok()) else {
                continue;
            };
            match event {
                HudEvent::Ready { pid } => {
                    let mut st = self.state.lock().recover();
                    if !st.stopping {
                        st.status = HudStatus::Ready { pid, popover_open: false, callout_open: false };
                    }
                    drop(st);
                    self.changed.notify_all();
                }
                HudEvent::PopoverShown { .. } => {
                    let mut st = self.state.lock().recover();
                    if let HudStatus::Ready { popover_open, .. } = &mut st.status {
                        *popover_open = true;
                    }
                    drop(st);
                    self.changed.notify_all();
                }
                HudEvent::PopoverHidden { .. } => {
                    let mut st = self.state.lock().recover();
                    if let HudStatus::Ready { popover_open, .. } = &mut st.status {
                        *popover_open = false;
                    }
                    drop(st);
                    self.changed.notify_all();
                }
                HudEvent::CalloutShown { .. } | HudEvent::CalloutHidden => {
                    let shown = matches!(event, HudEvent::CalloutShown { .. });
                    let mut st = self.state.lock().recover();
                    if let HudStatus::Ready { callout_open, .. } = &mut st.status {
                        *callout_open = shown;
                    }
                    drop(st);
                    self.changed.notify_all();
                }
                HudEvent::Action { id } => {
                    if let Some(tray_id) = Id::parse(&id) {
                        (self.cfg.on_action)(tray_id);
                    } else {
                        log(&format!("hud: ignoring unknown tray action id {id:?}"));
                    }
                }
                HudEvent::Unavailable { reason } => {
                    self.mark_unavailable(reason);
                }
            }
        }

        // Wait for child exit outside the state lock so `close()` cannot deadlock.
        let status = child.lock().recover().take().map(|mut c| c.wait());
        let stopping = {
            let mut st = self.state.lock().recover();
            st.live = None;
            if st.stopping {
                if !matches!(st.status, HudStatus::Unavailable { .. }) {
                    st.status = HudStatus::Stopped;
                }
                true
            } else {
                false
            }
        };
        if stopping {
            log("hud: stopped");
            self.changed.notify_all();
        } else {
            let how = match status {
                Some(Ok(s)) => s.to_string(),
                Some(Err(e)) => format!("unknown status: {e}"),
                None => "exit status unknown".into(),
            };
            let reason = format!("HUD helper exited unexpectedly ({how}); log is {}", self.cfg.log.display());
            self.mark_unavailable(reason);
        }
    }
}

fn send(stdin: &mut ChildStdin, cmd: &HudCmd) -> std::io::Result<()> {
    let line = serde_json::to_string(cmd)?;
    writeln!(stdin, "{line}")?;
    stdin.flush()
}

fn kill_and_reap(child: &Arc<Mutex<Option<Child>>>) {
    if let Some(mut c) = child.lock().recover().take() {
        let _ = c.kill();
        let _ = c.wait();
    }
}
