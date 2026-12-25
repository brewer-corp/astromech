//! `astromech-hud.exe`: supervised GPUI 0.3 native surface helper for astromech.
//!
//! Runs as a lightweight child of `astromech-core.exe` communicating over stdin/stdout JSON
//! lines (`astromech_hud::protocol`). Built with `--features gpui` on Windows; default
//! `--workspace` builds leave `gpui` off so Linux builds pull zero GPU/display libraries.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(clippy::disallowed_methods)] // standalone UI helper, not the core clock

#[cfg(all(windows, feature = "gpui"))]
mod win;

#[derive(Debug, Clone, PartialEq, Eq)]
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
    /// Automated Windows CI verification of the real corner callout card over `mockgame.exe`:
    /// the game keeps the foreground, a click on the card lands in the game, and the card is
    /// painted (`--ci-callout-test <mockgame.exe>`).
    CiCalloutTest { mockgame: String },
}

fn parse_args<I, S>(args: I) -> Result<Mode, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    const USAGE: &str =
        "Usage: astromech-hud [--ci-self-test] [--ci-callout-test <mockgame.exe>] [--test-abort-on-show]";
    let mut abort_on_show = false;
    let mut ci_self_test = false;
    let mut mockgame = None;
    let mut args = args.into_iter().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_ref() {
            "--test-abort-on-show" => abort_on_show = true,
            "--ci-self-test" => ci_self_test = true,
            "--ci-callout-test" => {
                let path = args.next().ok_or("--ci-callout-test needs the path of mockgame.exe")?;
                mockgame = Some(path.as_ref().to_string());
            }
            "-h" | "--help" => return Err(USAGE.into()),
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    match mockgame {
        Some(mockgame) => Ok(Mode::CiCalloutTest { mockgame }),
        None if ci_self_test => Ok(Mode::CiSelfTest),
        None => Ok(Mode::Daemon { abort_on_show }),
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
        assert_eq!(
            parse_args(["astromech-hud", "--ci-callout-test", "target/debug/mockgame.exe"]),
            Ok(Mode::CiCalloutTest { mockgame: "target/debug/mockgame.exe".into() })
        );
        assert!(parse_args(["astromech-hud", "--ci-callout-test"]).is_err());
        assert!(parse_args(["astromech-hud", "--bogus"]).is_err());
    }
}
