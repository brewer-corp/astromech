//! # astromech-app
//!
//! `astromech-core.exe`, the app: the core, always running, with its tray icon. Its command
//! line is the core's ([`astromech_core::cli`]). Its window is the Electron shell staged beside
//! it (`shell/astromech-window.exe`), which the core starts when the window is asked for and
//! which exits when the window is closed (`astromech_core::window`), so this process holds no
//! browser of its own.
//!
//! The tray icon is behind the `window` feature and is Windows' (`host.rs`, `tray.rs`): the
//! release build turns it on. Without it, as in a plain `cargo build --workspace` or `cargo test
//! --workspace`, and everywhere but Windows, the same binary runs the core with no tray
//! ([`astromech_core::app::run`]); it still starts the window when one is staged beside it.
//!
//! The core serves the window's page over its localhost HTTP server (`astromech_core::http`):
//! from `--assets-dir <app/dist>`, or from the copy of `app/dist` the `embed-assets` feature
//! builds into the executable (`pnpm build` first). That feature is off unless asked for, so the
//! workspace's checks need no built page.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(all(windows, feature = "window"))]
mod host;
#[cfg(all(windows, feature = "window"))]
mod tray;

/// The window's built page (`app/dist`), built into the executable for the core's HTTP server
/// to serve. Opt-in, so a plain build of the workspace needs no `pnpm build` first.
#[cfg(feature = "embed-assets")]
mod page {
    #[derive(rust_embed::RustEmbed)]
    #[folder = "../../app/dist"]
    struct Dist;

    pub fn assets() -> astromech_core::http::Assets {
        astromech_core::http::Assets::Embedded(|path| Dist::get(path).map(|file| file.data))
    }
}

#[cfg(not(feature = "embed-assets"))]
mod page {
    /// No page in this build: the HTTP server serves one only from `--assets-dir`.
    pub fn assets() -> astromech_core::http::Assets {
        astromech_core::http::Assets::None
    }
}

#[cfg(all(windows, feature = "window"))]
fn main() {
    astromech_core::cli::main(host::run, page::assets())
}

#[cfg(not(all(windows, feature = "window")))]
fn main() {
    astromech_core::cli::main(astromech_core::app::run, page::assets())
}
