//! The folder list: the video files next to the file being played, in natural
//! order (REQ-PLAY-001), and the neighbours Previous and Next move to
//! (REQ-PLAY-002).

use std::cmp::Ordering;
use std::ffi::OsStr;
use std::path::Path;

/// Extensions of the files that are in a folder list, lower case; compared
/// case-insensitively (REQ-PLAY-001).
pub const VIDEO_EXTENSIONS: &[&str] =
    &["mkv", "mp4", "m4v", "webm", "avi", "mov", "wmv", "ts", "m2ts", "mts", "mpg", "mpeg", "ogv", "flv"];

/// Whether the path's extension is one of [`VIDEO_EXTENSIONS`].
pub fn is_video(path: &Path) -> bool {
    path.extension()
        .and_then(OsStr::to_str)
        .is_some_and(|ext| VIDEO_EXTENSIONS.iter().any(|v| v.eq_ignore_ascii_case(ext)))
}

/// Compares two file names (not paths) in natural order (REQ-PLAY-001): the
/// stems run by run, then the shorter stem, then fewer leading zeros, then
/// the extension case-insensitively, then the exact bytes.
pub fn natural_cmp(a: &OsStr, b: &OsStr) -> Ordering {
    let (stem_a, ext_a) = split(a);
    let (stem_b, ext_b) = split(b);
    compare_stems(&stem_a, &stem_b)
        .then_with(|| lowercase(&ext_a).cmp(lowercase(&ext_b)))
        .then_with(|| a.as_encoded_bytes().cmp(b.as_encoded_bytes()))
}

/// The name's stem and extension (`a.b.mkv` → `a.b`, `mkv`), as text.
fn split(name: &OsStr) -> (String, String) {
    let path = Path::new(name);
    let stem = path.file_stem().unwrap_or(name).to_string_lossy().into_owned();
    let ext = path.extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default();
    (stem, ext)
}

fn lowercase(s: &str) -> impl Iterator<Item = char> + '_ {
    s.chars().flat_map(char::to_lowercase)
}

/// A run of ASCII digits or of other characters.
#[derive(Clone, Copy)]
enum Run<'a> {
    Text(&'a str),
    Digits(&'a str),
}

fn runs(s: &str) -> impl Iterator<Item = Run<'_>> {
    let mut rest = s;
    std::iter::from_fn(move || {
        let first = rest.chars().next()?;
        let digits = first.is_ascii_digit();
        let end = rest.find(|c: char| c.is_ascii_digit() != digits).unwrap_or(rest.len());
        let (run, tail) = rest.split_at(end);
        rest = tail;
        Some(if digits { Run::Digits(run) } else { Run::Text(run) })
    })
}

fn compare_stems(a: &str, b: &str) -> Ordering {
    let mut runs_a = runs(a).peekable();
    let mut runs_b = runs(b).peekable();
    // The first difference in leading zeros; it only decides when the stems
    // are otherwise equal.
    let mut zeros = Ordering::Equal;
    loop {
        let ordering = match (runs_a.next(), runs_b.next()) {
            (None, None) => return zeros,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(Run::Text(x)), Some(Run::Text(y))) => {
                match compare_text(x, y) {
                    // `x` is a prefix of `y`: where `y` goes on with text, `a`
                    // goes on with a number (text first) or ends (shorter first).
                    TextOrdering::Prefix => {
                        if runs_a.peek().is_some() {
                            Ordering::Greater
                        } else {
                            Ordering::Less
                        }
                    }
                    TextOrdering::Extends => {
                        if runs_b.peek().is_some() {
                            Ordering::Less
                        } else {
                            Ordering::Greater
                        }
                    }
                    TextOrdering::Decided(o) => o,
                }
            }
            (Some(Run::Text(_)), Some(Run::Digits(_))) => Ordering::Less,
            (Some(Run::Digits(_)), Some(Run::Text(_))) => Ordering::Greater,
            (Some(Run::Digits(x)), Some(Run::Digits(y))) => {
                let (vx, vy) = (x.trim_start_matches('0'), y.trim_start_matches('0'));
                if zeros.is_eq() {
                    zeros = (x.len() - vx.len()).cmp(&(y.len() - vy.len()));
                }
                vx.len().cmp(&vy.len()).then_with(|| vx.cmp(vy))
            }
        };
        if ordering.is_ne() {
            return ordering;
        }
    }
}

enum TextOrdering {
    /// The first text is a proper prefix of the second.
    Prefix,
    /// The second text is a proper prefix of the first.
    Extends,
    /// A character differs, or the texts are equal.
    Decided(Ordering),
}

/// Compares two text runs case-insensitively.
fn compare_text(x: &str, y: &str) -> TextOrdering {
    let mut cx = lowercase(x);
    let mut cy = lowercase(y);
    loop {
        match (cx.next(), cy.next()) {
            (None, None) => return TextOrdering::Decided(Ordering::Equal),
            (None, Some(_)) => return TextOrdering::Prefix,
            (Some(_), None) => return TextOrdering::Extends,
            (Some(p), Some(q)) if p != q => return TextOrdering::Decided(p.cmp(&q)),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(names: &[&str]) -> Vec<String> {
        let mut v: Vec<&str> = names.to_vec();
        v.sort_by(|a, b| natural_cmp(OsStr::new(a), OsStr::new(b)));
        v.into_iter().map(String::from).collect()
    }

    fn before(a: &str, b: &str) {
        assert_eq!(natural_cmp(OsStr::new(a), OsStr::new(b)), Ordering::Less, "{a} before {b}");
        assert_eq!(natural_cmp(OsStr::new(b), OsStr::new(a)), Ordering::Greater, "{b} after {a}");
    }

    #[test]
    fn ac_play_001_1_natural_order() {
        assert_eq!(sorted(&["10.mkv", "08.mkv", "11.mkv", "09.mkv"]), ["08.mkv", "09.mkv", "10.mkv", "11.mkv"]);
        before("9.mkv", "10.mkv");
    }

    #[test]
    fn ac_play_001_1_extension_ignored() {
        before("Ep 2.mp4", "Ep 10.mkv");
    }

    #[test]
    fn ac_play_001_2_case_insensitive() {
        before("A 2", "b 1");
        before("a 2", "B 1");
    }

    #[test]
    fn ac_play_001_2_extension_breaks_ties() {
        before("x.avi", "x.mkv");
        before("x.AVI", "x.mkv");
        before("Ep 1.mkv", "ep 1.mp4");
        // Same but for case: the exact bytes decide, so the order is total.
        before("EP 1.mkv", "Ep 1.mkv");
        assert_eq!(natural_cmp(OsStr::new("a.mkv"), OsStr::new("a.mkv")), Ordering::Equal);
    }

    #[test]
    fn ac_play_001_1_leading_zeros() {
        before("1", "01");
        before("01", "2");
        before("1", "2");
        assert_eq!(sorted(&["2.mkv", "01.mkv", "1.mkv"]), ["1.mkv", "01.mkv", "2.mkv"]);
    }

    #[test]
    fn long_numbers() {
        before("ep 2.mkv", "ep 99999999999999999999999.mkv");
        before("ep 99999999999999999999998.mkv", "ep 99999999999999999999999.mkv");
        before("ep 99999999999999999999999.mkv", "ep 100000000000000000000000.mkv");
    }

    #[test]
    fn ac_play_001_1_text_before_numbers() {
        before("ep a", "ep 1");
    }

    #[test]
    fn unicode_text_runs() {
        before("Серия 2.mkv", "Серия 10.mkv");
        before("серия 1.mkv", "СЕРИЯ 2.mkv");
        before("Épisode 9.mkv", "épisode 10.mkv");
        assert_eq!(natural_cmp(OsStr::new("Серия"), OsStr::new("серия")).is_ne(), true);
    }

    #[test]
    fn ac_play_001_1_prefix_first() {
        before("ep", "ep 1");
        before("ep.mkv", "ep 1.mkv");
    }

    #[test]
    fn ac_play_001_3_is_video_cases() {
        assert!(is_video(Path::new("A.MKV")));
        assert!(is_video(Path::new("dir/a.b.m2ts")));
        assert!(!is_video(Path::new("a.srt")));
        assert!(!is_video(Path::new("mkv")));
        assert!(!is_video(Path::new(".mkv")));
        assert!(!is_video(Path::new(".DS_Store")));
    }
}
