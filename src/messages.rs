//! The texts of the messages Kinoteka shows when a file can't be played or a
//! recent file no longer exists or can't be reached (REQ-PLAY-008), and the
//! main window's title (REQ-UI-006).

use std::path::Path;

use crate::paths::is_url;
use crate::web_url::display_name;

/// A message window's title and text. The text is plain text, never markup
/// (AC-PLAY-008.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub title: String,
    pub text: String,
}

/// The message for a file mpv can't play, with mpv's `reason`
/// (AC-PLAY-008.1).
pub fn cannot_play(path: &Path, reason: &str) -> Message {
    // A URL is shown whole: its last segment alone may not say which link
    // failed (AC-UI-008.4).
    let shown = if is_url(&path.to_string_lossy()) { path.to_string_lossy().into_owned() } else { name(path) };
    Message { title: "Can't play this file".into(), text: format!("{shown}\n\nmpv says: {reason}") }
}

/// The message for a recent file that no longer exists (AC-PLAY-008.2).
pub fn recent_file_missing(path: &Path) -> Message {
    Message {
        title: "File not found".into(),
        text: format!("{}\n\nIt may have been moved or deleted. It has been removed from Recent files.", name(path)),
    }
}

/// The message for a recent file whose folder can't be read: it stays on
/// Recent files (AC-PLAY-005.4, AC-PLAY-008.2).
pub fn recent_file_unreachable(path: &Path) -> Message {
    Message {
        title: "File not available".into(),
        text: format!(
            "{}\n\nIts drive or folder can't be reached. If it is on a removable or network drive, \
             connect the drive and try again. It stays in Recent files.",
            name(path)
        ),
    }
}

/// The message for a file the file dialog gave as a URL that isn't a local
/// file (`smb://…`): mpv is never asked, so the reason is Kinoteka's
/// (AC-PLAY-008.1). The URL is shown as it is, since there is no local name.
pub fn not_local(url: &str) -> Message {
    Message {
        title: "Can't play this file".into(),
        text: format!("{url}\n\nKinoteka can only play files on this computer or on a mounted drive."),
    }
}

/// The message for an `mpv.conf` that Edit mpv.conf can't open, with its
/// full path (AC-CONF-005.4).
pub fn cannot_open_conf(path: &Path) -> Message {
    Message { title: "Can't open mpv.conf".into(), text: path.display().to_string() }
}

/// The main window's title: the current file's name, shown as it is, then
/// `Kinoteka`; just `Kinoteka` with no file (AC-UI-006.1).
pub fn window_title(current: Option<&Path>) -> String {
    match current {
        Some(_) => format!("{} — Kinoteka", file_name(current)),
        None => "Kinoteka".into(),
    }
}

/// The current file's name, shown as it is, as the window title and the
/// full-screen controls show it; empty with no file (AC-UI-002.12).
pub fn file_name(current: Option<&Path>) -> String {
    match current {
        Some(path) => {
            let text = path.to_string_lossy();
            // A URL shows its file name, decoded and without the query
            // (AC-UI-008.3).
            if is_url(&text) { display_name(&text) } else { name(path) }
        }
        None => String::new(),
    }
}

/// The file name alone, not the full path; the whole path if it has none.
fn name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    const EP1: &str = r"C:\x\Ep 1.mkv";
    #[cfg(not(windows))]
    const EP1: &str = "/x/Ep 1.mkv";

    #[test]
    fn ac_play_008_1_cannot_play_text() {
        assert_eq!(
            cannot_play(Path::new(EP1), "unrecognized file format"),
            Message {
                title: "Can't play this file".into(),
                text: "Ep 1.mkv\n\nmpv says: unrecognized file format".into(),
            }
        );
    }

    #[test]
    fn ac_conf_005_4_cannot_open_conf_text() {
        assert_eq!(cannot_open_conf(Path::new(EP1)), Message { title: "Can't open mpv.conf".into(), text: EP1.into() });
    }

    #[test]
    fn ac_play_008_2_missing_text() {
        assert_eq!(
            recent_file_missing(Path::new(EP1)),
            Message {
                title: "File not found".into(),
                text: "Ep 1.mkv\n\nIt may have been moved or deleted. \
                       It has been removed from Recent files."
                    .into(),
            }
        );
    }

    #[test]
    fn ac_play_008_2_unreachable_text() {
        assert_eq!(
            recent_file_unreachable(Path::new(EP1)),
            Message {
                title: "File not available".into(),
                text: "Ep 1.mkv\n\nIts drive or folder can't be reached. If it is on a removable or network \
                       drive, connect the drive and try again. It stays in Recent files."
                    .into(),
            }
        );
    }

    #[test]
    fn ac_play_008_1_not_local_text() {
        assert_eq!(
            not_local("smb://nas/films/Ep%201.mkv"),
            Message {
                title: "Can't play this file".into(),
                text: "smb://nas/films/Ep%201.mkv\n\n\
                       Kinoteka can only play files on this computer or on a mounted drive."
                    .into(),
            }
        );
    }

    #[test]
    fn ac_ui_008_3_title_for_url() {
        let url = Path::new("https://example.com/f/Ep%201.mkv?t=1");
        assert_eq!(window_title(Some(url)), "Ep 1.mkv — Kinoteka");
    }

    #[test]
    fn ac_ui_008_4_cannot_play_url_shows_whole_url() {
        let url = "https://example.com/f/Ep%201.mkv?t=1";
        assert_eq!(
            cannot_play(Path::new(url), "loading failed"),
            Message { title: "Can't play this file".into(), text: format!("{url}\n\nmpv says: loading failed") }
        );
    }

    #[test]
    fn ac_ui_006_1_title_with_file() {
        let dir = Path::new("videos");
        assert_eq!(window_title(Some(&dir.join("Show S01E02.mkv"))), "Show S01E02.mkv — Kinoteka");
        assert_eq!(window_title(Some(&dir.join("Кино & Co.mkv"))), "Кино & Co.mkv — Kinoteka");
    }

    #[test]
    fn ac_ui_002_12_file_name_of_local_file() {
        assert_eq!(file_name(Some(Path::new(EP1))), "Ep 1.mkv");
    }

    #[test]
    fn ac_ui_002_12_file_name_of_url() {
        let url = Path::new("https://example.com/v/Ep%201.mkv?token=x");
        assert_eq!(file_name(Some(url)), "Ep 1.mkv");
    }

    #[test]
    fn ac_ui_002_12_file_name_as_it_is() {
        // A file name can't hold `/`, so the markup has no closing tag.
        #[cfg(windows)]
        const MARKUP: &str = r"C:\x\<b>A & B.mkv";
        #[cfg(not(windows))]
        const MARKUP: &str = "/x/<b>A & B.mkv";
        assert_eq!(file_name(Some(Path::new(MARKUP))), "<b>A & B.mkv");
    }

    #[test]
    fn ac_ui_002_12_no_file_no_name() {
        assert_eq!(file_name(None), "");
    }

    #[test]
    fn ac_ui_006_1_title_without_file() {
        assert_eq!(window_title(None), "Kinoteka");
    }

    // The texts are plain text and are never escaped; QML shows them with
    // `Text.PlainText` (qml/ErrorDialog.qml), which is what keeps a name like
    // this from being read as markup (AC-PLAY-008.5).
    #[test]
    fn names_are_not_markup() {
        let path = Path::new("/x/<b>&amp;.mkv");
        assert!(cannot_play(path, "x").text.starts_with("<b>&amp;.mkv\n\n"));
        assert!(recent_file_missing(path).text.starts_with("<b>&amp;.mkv\n\n"));
        assert!(recent_file_unreachable(path).text.starts_with("<b>&amp;.mkv\n\n"));
    }
}
