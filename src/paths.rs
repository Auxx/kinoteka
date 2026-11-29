//! Turning the file dialog's URLs into local paths for mpv.

/// Converts a `file:` URL into a local path (on Windows: drive or UNC).
pub fn url_to_path(url: &str) -> Result<String, String> {
    let parsed = url::Url::parse(url).map_err(|e| format!("invalid URL '{url}': {e}"))?;
    if parsed.scheme() != "file" {
        return Err(format!("not a local file: {url}"));
    }
    let path = parsed.to_file_path().map_err(|()| format!("not a local file path: {url}"))?;
    Ok(path.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn url_to_path_decodes_spaces_and_hash() {
        assert_eq!(url_to_path("file:///C:/Videos/a%20b%23c.mkv").unwrap(), r"C:\Videos\a b#c.mkv");
    }

    #[cfg(windows)]
    #[test]
    fn url_to_path_decodes_non_ascii() {
        assert_eq!(
            url_to_path("file:///C:/%D0%9A%D0%B8%D0%BD%D0%BE/x.mkv").unwrap(),
            r"C:\Кино\x.mkv"
        );
    }

    #[cfg(windows)]
    #[test]
    fn url_to_path_unc() {
        assert_eq!(url_to_path("file://server/share/x.mkv").unwrap(), r"\\server\share\x.mkv");
    }

    #[test]
    fn url_to_path_rejects_non_file() {
        assert!(url_to_path("http://x").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn url_to_path_unix_spaces_and_hash() {
        assert_eq!(url_to_path("file:///mnt/y/a%20b%23c.mkv").unwrap(), "/mnt/y/a b#c.mkv");
    }

    #[cfg(unix)]
    #[test]
    fn url_to_path_unix_non_ascii() {
        assert_eq!(url_to_path("file:///mnt/%D0%9A%D0%B8%D0%BD%D0%BE/x.mkv").unwrap(), "/mnt/Кино/x.mkv");
    }
}
