//! The text typed in the Open URL dialog: which links are accepted, and the
//! name a URL shows in the window title (REQ-UI-008).

use percent_encoding::percent_decode_str;
use url::Url;

/// Why a typed text isn't a URL Kinoteka opens (AC-UI-008.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UrlError {
    /// Nothing but spaces.
    Empty,
    /// It doesn't start with `http://` or `https://`.
    Scheme,
    /// It starts like one but isn't a valid URL with a host.
    Invalid,
}

impl UrlError {
    /// The text shown under the dialog's field.
    pub fn message(self) -> &'static str {
        match self {
            UrlError::Empty => "Enter a URL.",
            UrlError::Scheme => "The URL must start with http:// or https://.",
            UrlError::Invalid => "This isn't a valid URL. Check it for typos.",
        }
    }
}

/// The URL mpv is given for `input`, with the spaces around it trimmed and
/// normalised (spaces in it percent-encoded), or why it isn't accepted:
/// only `http://` and `https://` with a host (AC-UI-008.2).
pub fn check(input: &str) -> Result<String, UrlError> {
    let text = input.trim();
    if text.is_empty() {
        return Err(UrlError::Empty);
    }
    let lower = text.get(..8).unwrap_or(text).to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err(UrlError::Scheme);
    }
    match Url::parse(text) {
        Ok(url) if url.host_str().is_some_and(|h| !h.is_empty()) => Ok(url.to_string()),
        _ => Err(UrlError::Invalid),
    }
}

/// The name a URL shows in the window title: its last non-empty path
/// segment, percent-decoded, without the query; else its host; `url` itself
/// if it doesn't parse (AC-UI-008.3).
pub fn display_name(url: &str) -> String {
    let Ok(parsed) = Url::parse(url) else {
        return url.to_string();
    };
    let segment = parsed.path_segments().and_then(|mut s| s.rfind(|s| !s.is_empty()));
    match (segment, parsed.host_str()) {
        (Some(s), _) => percent_decode_str(s).decode_utf8_lossy().into_owned(),
        (None, Some(host)) => host.to_string(),
        (None, None) => url.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac_ui_008_2_accepts_http_and_https() {
        assert_eq!(check("https://example.com/v.mp4"), Ok("https://example.com/v.mp4".into()));
        assert_eq!(check("HTTP://Example.com/v.mp4"), Ok("http://example.com/v.mp4".into()));
    }

    #[test]
    fn ac_ui_008_2_trims_and_encodes() {
        assert_eq!(check("  https://example.com/a b.mkv \n"), Ok("https://example.com/a%20b.mkv".into()));
    }

    #[test]
    fn ac_ui_008_2_empty() {
        assert_eq!(check(""), Err(UrlError::Empty));
        assert_eq!(check("  \t"), Err(UrlError::Empty));
    }

    #[test]
    fn ac_ui_008_2_scheme_errors() {
        for s in [
            "example.com/v.mp4",
            "www.example.com",
            "ftp://example.com/v.mp4",
            "file:///home/u/v.mkv",
            "https:example.com/v.mp4",
        ] {
            assert_eq!(check(s), Err(UrlError::Scheme), "{s}");
        }
    }

    #[test]
    fn ac_ui_008_2_invalid() {
        for s in ["https://", "http://exa mple.com/v.mp4", "https://[::1/v.mp4"] {
            assert_eq!(check(s), Err(UrlError::Invalid), "{s}");
        }
    }

    #[test]
    fn ac_ui_008_2_messages() {
        assert_eq!(UrlError::Scheme.message(), "The URL must start with http:// or https://.");
        assert_eq!(UrlError::Invalid.message(), "This isn't a valid URL. Check it for typos.");
    }

    #[test]
    fn ac_ui_008_3_display_name() {
        assert_eq!(display_name("https://example.com/films/Ep%201.mkv?token=abc#t=3"), "Ep 1.mkv");
        assert_eq!(display_name("https://example.com/%D0%9A%D0%B8%D0%BD%D0%BE.mkv"), "Кино.mkv");
        assert_eq!(display_name("https://example.com/films/"), "films");
        assert_eq!(display_name("https://example.com/"), "example.com");
        assert_eq!(display_name("not a url"), "not a url");
    }
}
