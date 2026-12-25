//! The window's built page (`app/dist`), which the HTTP server serves at `GET /*`.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

/// A file of the embedded page by its path (`index.html`, `assets/index-abc.js`).
pub type Embedded = fn(&str) -> Option<Cow<'static, [u8]>>;

/// Where the page's files come from.
#[derive(Clone, Default)]
pub enum Assets {
    /// This build carries no page and was given no folder: every page request is a 404.
    #[default]
    None,
    /// A folder on disk (`--assets-dir <app/dist>`): dev runs, world mode and the journeys.
    Dir(PathBuf),
    /// Built into the executable (astromech-app's `embed-assets` feature).
    Embedded(Embedded),
}

impl std::fmt::Debug for Assets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Assets::None => f.write_str("None"),
            Assets::Dir(d) => write!(f, "Dir({})", d.display()),
            Assets::Embedded(_) => f.write_str("Embedded"),
        }
    }
}

/// What a page request gets when there is no page to serve.
pub const NO_PAGE: &str = "this astromech-core carries no page: start it with --assets-dir <app/dist>, \
                           or build it with astromech-app's embed-assets feature";

impl Assets {
    /// Why the page can't be served from here, if it can't: a folder must hold `index.html`.
    pub fn check(&self) -> Result<(), String> {
        match self {
            Assets::Dir(d) if !d.join(INDEX).is_file() => Err(format!(
                "no {INDEX} in {}: build the page first (`pnpm build` in app/) and pass its dist folder",
                d.display()
            )),
            _ => Ok(()),
        }
    }

    /// One line for the log.
    pub fn describe(&self) -> String {
        match self {
            Assets::None => "no page".into(),
            Assets::Dir(d) => format!("the page from {}", d.display()),
            Assets::Embedded(_) => "the built-in page".into(),
        }
    }

    /// The file a request for `url_path` gets (`/` is `index.html`), with its content type. None
    /// when there is no such file. Reads the disk for [`Assets::Dir`].
    pub fn get(&self, url_path: &str) -> Option<(Cow<'static, [u8]>, &'static str)> {
        let rel = relative(url_path)?;
        let bytes = match self {
            Assets::None => return None,
            Assets::Dir(d) => Cow::Owned(std::fs::read(d.join(Path::new(rel))).ok()?),
            Assets::Embedded(get) => get(rel)?,
        };
        Some((bytes, content_type(rel)))
    }
}

const INDEX: &str = "index.html";

/// The file's path under the page's root for a URL path, or None for one that could name
/// anything else: an empty, `.` or `..` segment, a backslash or a colon (a Windows drive, root or
/// stream), or a NUL. The URL path is taken as written: a percent-encoded `..` is a file name
/// that doesn't exist, and the build's own names need no decoding.
fn relative(url_path: &str) -> Option<&str> {
    let rel = url_path.strip_prefix('/')?;
    if rel.is_empty() {
        return Some(INDEX);
    }
    let plain = |seg: &str| !matches!(seg, "" | "." | "..") && !seg.contains(['\\', ':', '\0']);
    rel.split('/').all(plain).then_some(rel)
}

fn content_type(path: &str) -> &'static str {
    let ext = path.rsplit_once('.').map_or("", |(_, e)| e);
    match ext.to_ascii_lowercase().as_str() {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "wasm" => "application/wasm",
        "wav" => "audio/wav",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_url_path_names_a_file_under_the_root_or_nothing() {
        assert_eq!(relative("/"), Some("index.html"));
        assert_eq!(relative("/assets/index-B4uk_L-h.js"), Some("assets/index-B4uk_L-h.js"));
        for outside in [
            "",
            "index.html",
            "/../core.json",
            "/assets/../../core.json",
            "/./index.html",
            "//etc/passwd",
            "/assets//x.js",
            "/assets/",
            "/..\\core.json",
            "/C:/Windows/win.ini",
            "/index.html\0.js",
        ] {
            assert_eq!(relative(outside), None, "{outside:?}");
        }
    }

    #[test]
    fn a_folder_serves_its_files_and_nothing_beside_them() {
        let d = tempfile::tempdir().unwrap();
        let dist = d.path().join("dist");
        std::fs::create_dir_all(dist.join("assets")).unwrap();
        std::fs::write(dist.join("index.html"), "<!doctype html>").unwrap();
        std::fs::write(dist.join("assets/app.js"), "let a;").unwrap();
        std::fs::write(d.path().join("core.json"), "{\"token\":\"secret\"}").unwrap();
        let a = Assets::Dir(dist.clone());
        assert_eq!(a.check(), Ok(()));
        let (index, kind) = a.get("/").unwrap();
        assert_eq!((&*index, kind), (&b"<!doctype html>"[..], "text/html; charset=utf-8"));
        assert_eq!(a.get("/index.html").unwrap().0, index);
        assert_eq!(a.get("/assets/app.js").unwrap().1, "text/javascript; charset=utf-8");
        assert!(a.get("/../core.json").is_none());
        assert!(a.get("/assets/missing.js").is_none());
        assert!(a.get("/assets").is_none(), "a folder is no file");

        let e = Assets::Dir(d.path().join("nowhere")).check().unwrap_err();
        assert!(e.contains("no index.html") && e.contains("pnpm build"), "{e}");
        assert!(Assets::None.get("/").is_none());
    }
}
