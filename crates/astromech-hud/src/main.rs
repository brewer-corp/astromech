//! `astromech-hud.exe`: supervised GPUI 0.3 native surface helper for astromech.
//!
//! Runs as a lightweight child of `astromech-core.exe` communicating over stdin/stdout JSON
//! lines (`astromech_hud::protocol`). Built with `--features gpui` on Windows; default
//! `--workspace` builds leave `gpui` off so Linux builds pull zero GPU/display libraries.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(clippy::disallowed_methods)] // standalone UI helper, not the core clock

#[cfg(all(windows, feature = "gpui"))]
mod win;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Normal supervised stdio JSON-lines daemon.
    Daemon {
        /// Test-only fault injection (Windows CI containment proof): after attaching GPUI and
        /// opening a popover, abort the process just like a failed D3D11 device-loss recovery.
        abort_on_show: bool,
    },
    /// Automated Windows CI verification of the real GPUI tray popover on WARP (pixel readback,
    /// Saira Semi Condensed + tnum, UpdatePopover, Esc dismissal, click Action, GPU detach).
    CiSelfTest,
}

fn parse_args<I, S>(args: I) -> Result<Mode, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut abort_on_show = false;
    let mut ci_self_test = false;
    for arg in args.into_iter().skip(1) {
        match arg.as_ref() {
            "--test-abort-on-show" => abort_on_show = true,
            "--ci-self-test" => ci_self_test = true,
            "-h" | "--help" => {
                return Err("Usage: astromech-hud [--ci-self-test] [--test-abort-on-show]".into());
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    if ci_self_test {
        Ok(Mode::CiSelfTest)
    } else {
        Ok(Mode::Daemon { abort_on_show })
    }
}

fn main() {
    let mode = match parse_args(std::env::args()) {
        Ok(m) => m,
        Err(msg) => {
            eprintln!("{msg}");
            std::process::exit(if msg.starts_with("Usage:") { 0 } else { 2 });
        }
    };

    #[cfg(all(windows, feature = "gpui"))]
    {
        if let Err(err) = win::run(mode) {
            eprintln!("astromech-hud failed: {err}");
            std::process::exit(1);
        }
    }

    #[cfg(not(all(windows, feature = "gpui")))]
    {
        use astromech_hud::HudEvent;
        use std::io::Write;
        let _ = mode;
        let ev = HudEvent::Unavailable { reason: "astromech-hud was built without Windows GPUI support".into() };
        let _ = writeln!(std::io::stdout().lock(), "{}", serde_json::to_string(&ev).unwrap_or_default());
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_modes() {
        assert_eq!(parse_args(["astromech-hud"]), Ok(Mode::Daemon { abort_on_show: false }));
        assert_eq!(parse_args(["astromech-hud", "--test-abort-on-show"]), Ok(Mode::Daemon { abort_on_show: true }));
        assert_eq!(parse_args(["astromech-hud", "--ci-self-test"]), Ok(Mode::CiSelfTest));
        assert!(parse_args(["astromech-hud", "--bogus"]).is_err());
    }
}
