//! Standalone GPUI 0.3 + `tray-icon` platform verification probe (item `astromech-2mfo`).
//!
//! Built with `--features gpui` on Windows (`x86_64-pc-windows-msvc`). Default `--workspace`
//! builds keep the `gpui` feature off so Linux builds pull zero GPU/display/GTK libraries.
#![allow(clippy::disallowed_methods)] // standalone platform probe, not the core

use std::path::PathBuf;

#[cfg(all(windows, feature = "gpui"))]
mod win;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Interactive FreeSync / VRR check beside Elite Dangerous (Borderless).
    Demo { persistent: bool },
    /// Automated Windows CI verification suite (WARP, Saira + tnum, memory, device-loss
    /// containment, Raw Input coexistence, focus & click-through over `mockgame.exe`).
    Ci { mockgame: PathBuf },
    /// Internal worker spawned by `--ci` to prove out-of-process GPU device-loss containment.
    WorkerAbortCheck,
    /// Internal worker spawned by `--ci` to run the GPUI WARP / tray / font / click-through /
    /// Raw Input / memory checks in a clean process.
    WorkerGpuiChecks { mock_hwnd: isize, mock_log: PathBuf, click_x: i32, click_y: i32 },
}

pub(crate) fn parse_args<I, S>(args: I) -> Result<Mode, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut it = args.into_iter().skip(1).map(|s| s.as_ref().to_string());
    let Some(first) = it.next() else {
        return Ok(Mode::Demo { persistent: false });
    };
    match first.as_str() {
        "--demo" => {
            let mut persistent = false;
            for arg in it {
                match arg.as_str() {
                    "--persistent" => persistent = true,
                    other => return Err(format!("unknown flag for --demo: {other}")),
                }
            }
            Ok(Mode::Demo { persistent })
        }
        "--ci" => {
            let mut mockgame = None;
            while let Some(arg) = it.next() {
                match arg.as_str() {
                    "--mockgame" => {
                        mockgame =
                            Some(PathBuf::from(it.next().ok_or_else(|| "--mockgame requires a path".to_string())?));
                    }
                    other => return Err(format!("unknown flag for --ci: {other}")),
                }
            }
            let mockgame = mockgame.ok_or_else(|| "--ci requires --mockgame <path>".to_string())?;
            Ok(Mode::Ci { mockgame })
        }
        "--worker-abort-check" => Ok(Mode::WorkerAbortCheck),
        "--worker-gpui-checks" => {
            let mut mock_hwnd = None;
            let mut mock_log = None;
            let mut click_x = None;
            let mut click_y = None;
            while let Some(arg) = it.next() {
                match arg.as_str() {
                    "--mock-hwnd" => {
                        let v = it.next().ok_or("--mock-hwnd requires a value")?;
                        mock_hwnd = Some(v.parse::<isize>().map_err(|e| e.to_string())?);
                    }
                    "--mock-log" => {
                        mock_log = Some(PathBuf::from(it.next().ok_or("--mock-log requires a path")?));
                    }
                    "--click-x" => {
                        let v = it.next().ok_or("--click-x requires a value")?;
                        click_x = Some(v.parse::<i32>().map_err(|e| e.to_string())?);
                    }
                    "--click-y" => {
                        let v = it.next().ok_or("--click-y requires a value")?;
                        click_y = Some(v.parse::<i32>().map_err(|e| e.to_string())?);
                    }
                    other => return Err(format!("unknown flag for --worker-gpui-checks: {other}")),
                }
            }
            Ok(Mode::WorkerGpuiChecks {
                mock_hwnd: mock_hwnd.ok_or("missing --mock-hwnd")?,
                mock_log: mock_log.ok_or("missing --mock-log")?,
                click_x: click_x.ok_or("missing --click-x")?,
                click_y: click_y.ok_or("missing --click-y")?,
            })
        }
        "-h" | "--help" => Err(help_text().to_string()),
        other => Err(format!("unknown argument: {other}\n\n{}", help_text())),
    }
}

fn help_text() -> &'static str {
    "Usage:\n  gpui-probe [--demo [--persistent]]\n  gpui-probe --ci --mockgame <path-to-mockgame.exe>"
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
            eprintln!("gpui-probe FAILED: {err}");
            std::process::exit(1);
        }
    }

    #[cfg(not(all(windows, feature = "gpui")))]
    {
        let _ = mode;
        eprintln!("gpui-probe requires Windows and `--features gpui`");
    }
}

/// Computes the logical-pixel top-right corner origin `(x, y)` for a GPUI `WindowOptions`
/// card of size `(card_w, card_h)` inset by `inset` logical pixels inside a Win32 physical
/// monitor work area `(work_left, work_top, work_right, work_bottom)` at `scale` (DPI / 96).
#[cfg_attr(not(all(windows, feature = "gpui")), allow(dead_code))]
pub(crate) fn top_right_logical_origin(
    work_left: i32,
    work_top: i32,
    work_right: i32,
    work_bottom: i32,
    scale: f32,
    card_w: f32,
    card_h: f32,
    inset: f32,
) -> (f32, f32) {
    let s = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    let left = work_left as f32 / s;
    let top = work_top as f32 / s;
    let right = work_right as f32 / s;
    let bottom = work_bottom as f32 / s;
    let x = (right - card_w - inset).max(left);
    let y = (top + inset).min((bottom - card_h).max(top));
    (x, y)
}

/// Computes the logical-pixel origin `(x, y)` centering a `(card_w, card_h)` GPUI popup over a
/// physical screen point `(phys_cx, phys_cy)` on a display with scale factor `scale`.
#[cfg_attr(not(all(windows, feature = "gpui")), allow(dead_code))]
pub(crate) fn centered_logical_origin(phys_cx: i32, phys_cy: i32, scale: f32, card_w: f32, card_h: f32) -> (f32, f32) {
    let s = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    (phys_cx as f32 / s - card_w / 2.0, phys_cy as f32 / s - card_h / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cli_modes() {
        assert_eq!(parse_args(["gpui-probe"]), Ok(Mode::Demo { persistent: false }));
        assert_eq!(parse_args(["gpui-probe", "--demo", "--persistent"]), Ok(Mode::Demo { persistent: true }));
        assert_eq!(
            parse_args(["gpui-probe", "--ci", "--mockgame", "C:\\mockgame.exe"]),
            Ok(Mode::Ci { mockgame: PathBuf::from("C:\\mockgame.exe") })
        );
        assert!(parse_args(["gpui-probe", "--ci"]).is_err());
    }

    #[test]
    fn top_right_corner_converts_physical_work_area_to_logical_at_150_percent_scale() {
        // 2560x1440 monitor with 40 px taskbar at 150% DPI scaling (scale = 1.5).
        let (x, y) = top_right_logical_origin(0, 0, 2560, 1400, 1.5, 340.0, 104.0, 24.0);
        let expected_x = 2560.0 / 1.5 - 340.0 - 24.0;
        let expected_y = 24.0;
        assert!((x - expected_x).abs() < 0.01, "expected x={expected_x}, got {x}");
        assert!((y - expected_y).abs() < 0.01, "expected y={expected_y}, got {y}");
        // Verify GPUI's `WindowsDisplay::check_given_bounds` physical center check stays on-monitor.
        let center_phys_x = (x + 340.0 / 2.0) * 1.5;
        let center_phys_y = (y + 104.0 / 2.0) * 1.5;
        assert!((0.0..2560.0).contains(&center_phys_x), "physical center x={center_phys_x} fell off 2560px monitor");
        assert!((0.0..1400.0).contains(&center_phys_y), "physical center y={center_phys_y} fell off 1400px work area");
    }
}
