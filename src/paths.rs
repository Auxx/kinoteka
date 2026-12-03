//! Turning the file dialog's URLs into local paths for mpv.

use std::path::{Component, Path, PathBuf};

/// Converts a `file:` URL into a local path (on Windows: drive or UNC). On
/// Linux the decoded bytes are kept, so a name that isn't UTF-8 still works.
pub fn url_to_path(url: &str) -> Result<PathBuf, String> {
    let parsed = url::Url::parse(url).map_err(|e| format!("invalid URL '{url}': {e}"))?;
    if parsed.scheme() != "file" {
        return Err(format!("not a local file: {url}"));
    }
    parsed.to_file_path().map_err(|()| format!("not a local file path: {url}"))
}

/// Whether mpv's `path` is a URL (`https://…`, `dvd://…`) rather than a file
/// path: a scheme (a letter, then letters, digits, `+`, `-`, `.`) and `://`.
/// A Windows drive (`C:\`) has no `//` after the colon.
pub fn is_url(path: &str) -> bool {
    let Some((scheme, _)) = path.split_once("://") else { return false };
    let mut chars = scheme.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// For a path in the document portal's folder, `<runtime_dir>/doc/<id>/…`:
/// the document id and the rest of the path after it. `None` for any other
/// path, and for the portal's `by-app` folder, which isn't a document.
pub fn document_portal_parts(path: &Path, runtime_dir: &Path) -> Option<(String, PathBuf)> {
    let mut rest = path.strip_prefix(runtime_dir.join("doc")).ok()?.components();
    let Some(Component::Normal(id)) = rest.next() else { return None };
    let id = id.to_str().filter(|id| *id != "by-app")?.to_owned();
    let rest = rest.as_path();
    (!rest.as_os_str().is_empty()).then(|| (id, rest.to_owned()))
}

/// The real path of the file `rest` names inside a document whose real path
/// is `document`. The document's folder holds one entry, named as the
/// exported file or folder, so `rest` starts with `document`'s name: for an
/// exported file `rest` is that name and the result is `document` itself.
/// `None` if `rest` doesn't start with that name or leaves the document.
pub fn host_file_path(document: &Path, rest: &Path) -> Option<PathBuf> {
    let name = document.file_name()?;
    let mut parts = rest.components();
    if parts.next() != Some(Component::Normal(name)) {
        return None;
    }
    let inner = parts.as_path();
    if inner.components().any(|c| !matches!(c, Component::Normal(_))) {
        return None;
    }
    Some(if inner.as_os_str().is_empty() { document.to_owned() } else { document.join(inner) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_portal_parts_of_a_portal_path() {
        let run = Path::new("/run/user/1000");
        assert_eq!(
            document_portal_parts(Path::new("/run/user/1000/doc/1a2b3c/Ep 2.mkv"), run),
            Some(("1a2b3c".to_owned(), PathBuf::from("Ep 2.mkv")))
        );
        assert_eq!(
            document_portal_parts(Path::new("/run/user/1000/doc/1a2b3c/Show/S1/Ep 2.mkv"), run),
            Some(("1a2b3c".to_owned(), PathBuf::from("Show/S1/Ep 2.mkv")))
        );
    }

    #[test]
    fn document_portal_parts_of_other_paths() {
        let run = Path::new("/run/user/1000");
        assert_eq!(document_portal_parts(Path::new("/home/u/Videos/a.mkv"), run), None);
        assert_eq!(document_portal_parts(Path::new("/run/user/1000/doc/1a2b3c"), run), None);
        assert_eq!(document_portal_parts(Path::new("/run/user/1000/doc"), run), None);
        assert_eq!(document_portal_parts(Path::new("/run/user/1000/docs/1a2b3c/a.mkv"), run), None);
        assert_eq!(document_portal_parts(Path::new("/run/user/1000/doc/by-app/x/1a2b3c/a.mkv"), run), None);
        assert_eq!(document_portal_parts(Path::new("/run/user/1001/doc/1a2b3c/a.mkv"), run), None);
    }

    #[test]
    fn host_file_path_of_an_exported_file_is_the_file() {
        assert_eq!(
            host_file_path(Path::new("/home/u/Videos/Ep 2.mkv"), Path::new("Ep 2.mkv")),
            Some(PathBuf::from("/home/u/Videos/Ep 2.mkv"))
        );
    }

    #[test]
    fn host_file_path_inside_an_exported_folder() {
        assert_eq!(
            host_file_path(Path::new("/home/u/Videos/Show"), Path::new("Show/S1/Ep 2.mkv")),
            Some(PathBuf::from("/home/u/Videos/Show/S1/Ep 2.mkv"))
        );
    }

    #[test]
    fn host_file_path_rejects_a_mismatch_or_an_escape() {
        assert_eq!(host_file_path(Path::new("/home/u/Videos/a.mkv"), Path::new("b.mkv")), None);
        assert_eq!(host_file_path(Path::new("/home/u/Videos/Show"), Path::new("Show/../../x.mkv")), None);
        assert_eq!(host_file_path(Path::new("/"), Path::new("a.mkv")), None);
    }

    #[cfg(windows)]
    #[test]
    fn url_to_path_decodes_spaces_and_hash() {
        assert_eq!(url_to_path("file:///C:/Videos/a%20b%23c.mkv").unwrap(), PathBuf::from(r"C:\Videos\a b#c.mkv"));
    }

    #[cfg(windows)]
    #[test]
    fn url_to_path_decodes_non_ascii() {
        assert_eq!(url_to_path("file:///C:/%D0%9A%D0%B8%D0%BD%D0%BE/x.mkv").unwrap(), PathBuf::from(r"C:\Кино\x.mkv"));
    }

    #[cfg(windows)]
    #[test]
    fn url_to_path_unc() {
        assert_eq!(url_to_path("file://server/share/x.mkv").unwrap(), PathBuf::from(r"\\server\share\x.mkv"));
    }

    #[test]
    fn urls_are_not_file_paths() {
        assert!(is_url("https://host/v.mp4"));
        assert!(is_url("dvd://1"));
        assert!(is_url("ytdl://x"));
        assert!(!is_url("/home/u/v.mkv"));
        assert!(!is_url(r"C:\Videos\v.mkv"));
        assert!(!is_url(r"\\server\share\v.mkv"));
        assert!(!is_url("://x"));
        assert!(!is_url("a b://c"));
    }

    #[test]
    fn url_to_path_rejects_non_file() {
        assert!(url_to_path("http://x").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn url_to_path_unix_spaces_and_hash() {
        assert_eq!(url_to_path("file:///mnt/y/a%20b%23c.mkv").unwrap(), PathBuf::from("/mnt/y/a b#c.mkv"));
    }

    #[cfg(unix)]
    #[test]
    fn url_to_path_unix_non_utf8() {
        use std::os::unix::ffi::OsStrExt;
        let path = url_to_path("file:///mnt/ep%E92.mkv").unwrap();
        assert_eq!(path.as_os_str().as_bytes(), b"/mnt/ep\xe92.mkv");
    }

    #[cfg(unix)]
    #[test]
    fn url_to_path_unix_non_ascii() {
        assert_eq!(
            url_to_path("file:///mnt/%D0%9A%D0%B8%D0%BD%D0%BE/x.mkv").unwrap(),
            PathBuf::from("/mnt/Кино/x.mkv")
        );
    }
}
