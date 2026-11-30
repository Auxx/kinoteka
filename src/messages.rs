//! The texts of the messages Kinoteka shows when a file can't be played or a
//! recent file no longer exists (REQ-PLAY-008).

use std::path::Path;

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
    Message { title: "Can't play this file".into(), text: format!("{}\n\nmpv says: {reason}", name(path)) }
}

/// The message for a recent file that no longer exists (AC-PLAY-008.2).
pub fn recent_file_missing(path: &Path) -> Message {
    Message {
        title: "File not found".into(),
        text: format!("{}\n\nIt may have been moved or deleted. It has been removed from Recent files.", name(path)),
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
    fn names_are_not_markup() {
        let path = Path::new("/x/<b>&amp;.mkv");
        assert!(cannot_play(path, "x").text.starts_with("<b>&amp;.mkv\n\n"));
        assert!(recent_file_missing(path).text.starts_with("<b>&amp;.mkv\n\n"));
    }
}
