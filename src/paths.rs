//! Turning the file dialog's URLs into local paths for mpv.

use std::path::PathBuf;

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

#[cfg(test)]
mod tests {
    use super::*;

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
