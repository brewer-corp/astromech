# Third-party software

astromech depends on open-source Rust crates and npm packages, each under its own licence.

- **Rust:** the allowed licences are enforced in CI by `cargo-deny` (`deny.toml`, from the S8
  audit): MIT, MIT-0, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, 0BSD, BSL-1.0, CC0-1.0,
  Unlicense, Unicode-3.0, MPL-2.0 and CDLA-Permissive-2.0, plus OFL-1.1/Ubuntu-font-1.0 for
  egui's bundled fonts (`epaint_default_fonts`). Release builds will include a full notices file
  generated with `cargo-about`.
- **GPL-3.0 caveat:** the optional `sherpa` feature links sherpa-onnx 1.x prebuilt libraries,
  which contain espeak-ng (GPL-3.0). See `NOTICE.md`.
- **The window's page (app/):** Svelte (MIT), Vite (MIT) and their dependencies; see
  `app/pnpm-lock.yaml`.
- **The window (shell/):** Electron (MIT), pinned in `shell/package.json`, shipped unchanged in
  the install's `shell\` folder. It contains Chromium (BSD-3-Clause), Node.js (MIT), V8
  (BSD-3-Clause) and their components; every notice is in `shell\LICENSES.chromium.html`, and
  Electron's own licence in `shell\LICENSE`. The shell's own code has no other runtime
  dependency (`shell/package.json` has development dependencies only).
- **LGPL caveat:** Electron's `ffmpeg.dll` (Chromium's FFmpeg) is LGPL-2.1-or-later, a separate
  library that can be replaced, and Chromium itself contains LGPL and MPL parts (WebKit's
  among them). See `NOTICE.md`.
- **The tray icon:** tray-icon and muda (MIT OR Apache-2.0), checked by `cargo-deny` with the
  rest of the Rust dependencies.
- **UI checks (scripts/browser):** puppeteer-core (Apache-2.0); talks to a local Google Chrome
  / Chromium, not shipped in the product.
- **Speech models** (downloaded at runtime, not distributed here): Parakeet TDT 0.6B v2
  (CC-BY-4.0), Kokoro-82M (Apache-2.0), espeak-ng-data (GPL-3.0).
