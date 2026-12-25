//! On Windows, with the `window` feature, build the executable's resources into it: its icon
//! (the tray icon is loaded from it, `src/tray.rs`), its version details and its manifest
//! (`windows/astromech-core.exe.manifest`). The Windows SDK's resource compiler does the work,
//! which is why a plain build of the workspace leaves this out.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(all(windows, feature = "window"))]
    resources();
}

/// Write the resource script and compile it. The script is made here, not kept as a file,
/// because the version in it is the package's.
#[cfg(all(windows, feature = "window"))]
fn resources() {
    use std::path::{Path, PathBuf};

    let here = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR"));
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let (icon, manifest) = (here.join("icons/icon.ico"), here.join("windows/astromech-core.exe.manifest"));
    for file in [&icon, &manifest] {
        println!("cargo:rerun-if-changed={}", file.display());
    }
    // A resource script takes a path as a C string: forward slashes need no escaping.
    let quoted = |p: &Path| format!("\"{}\"", p.display().to_string().replace('\\', "/"));
    let number = |name: &str| -> u16 { std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(0) };
    let (major, minor, patch) =
        (number("CARGO_PKG_VERSION_MAJOR"), number("CARGO_PKG_VERSION_MINOR"), number("CARGO_PKG_VERSION_PATCH"));
    let version = std::env::var("CARGO_PKG_VERSION").expect("cargo sets CARGO_PKG_VERSION");
    // Icon 1 is the one Explorer shows for the executable and the one the tray loads. 24 is
    // RT_MANIFEST and its 1 the id Windows reads a process's manifest from. 040904b0 is US
    // English, Unicode.
    let script = format!(
        r#"1 ICON {icon}
1 24 {manifest}
1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEOS 0x40004L
FILETYPE 0x1L
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904b0"
    BEGIN
      VALUE "CompanyName", "astromech contributors\0"
      VALUE "FileDescription", "astromech\0"
      VALUE "FileVersion", "{version}\0"
      VALUE "InternalName", "astromech-core\0"
      VALUE "LegalCopyright", "MIT; the speech worker is GPL-3.0 (see NOTICE.md)\0"
      VALUE "OriginalFilename", "astromech-core.exe\0"
      VALUE "ProductName", "astromech\0"
      VALUE "ProductVersion", "{version}\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        icon = quoted(&icon),
        manifest = quoted(&manifest),
    );
    let rc = out.join("astromech-core.rc");
    std::fs::write(&rc, script).expect("write the resource script");
    embed_resource::compile(&rc, embed_resource::NONE).manifest_required().expect("compile the executable's resources");
}
