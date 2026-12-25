//! # astromech-app
//!
//! `astromech-core.exe`, the one app (decision astromech-6i8s): the core, its tray and the
//! window in one process. Its command line is the core's ([`astromech_core::cli`]); the app it
//! runs is the Tauri host in `host.rs`, which builds the core with `astromech_core::app` and
//! adds the tray (`tray.rs`) and the window around it.
//!
//! Tauri is behind the `window` feature, which `tauri.conf.json` (`build.features`) turns on for
//! `pnpm tauri build` and `tauri dev`. Without it, as in a plain `cargo build --workspace` or
//! `cargo test --workspace`, the same binary runs the core headless ([`astromech_core::app::run`]):
//! on Linux, Tauri needs the webkit2gtk system libraries, and the core's checks and scripts
//! shouldn't.
//!
//! The core also serves the window's page over its localhost HTTP server
//! (`astromech_core::http`): from `--assets-dir <app/dist>`, or from the copy of `app/dist` the
//! `embed-assets` feature builds into the executable (`pnpm build` first). That feature is off
//! unless asked for, so the workspace's checks need no built page.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(feature = "window")]
mod host;
#[cfg(feature = "window")]
mod tray;
#[cfg(any(feature = "window", test))]
mod window_size;

/// The window's built page (`app/dist`), built into the executable for the core's HTTP server
/// to serve. Opt-in, so a plain build of the workspace needs no `pnpm build` first.
#[cfg(feature = "embed-assets")]
mod page {
    #[derive(rust_embed::RustEmbed)]
    #[folder = "../dist"]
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

#[cfg(feature = "window")]
fn main() {
    astromech_core::cli::main(host::run, page::assets())
}

#[cfg(not(feature = "window"))]
fn main() {
    astromech_core::cli::main(astromech_core::app::run, page::assets())
}
