//! The folder list: the video files next to the file being played, in natural
//! order (REQ-PLAY-001), and the neighbours Previous and Next move to
//! (REQ-PLAY-002).

use std::cmp::Ordering;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use crate::paths::is_url;

/// The video files directly in `dir`, in natural order; empty when the folder
/// can't be read (REQ-PLAY-001). The folder is read on every call.
pub fn folder_list(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut list: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        // `fs::metadata` follows symbolic links, so a link to a file counts.
        .filter(|path| is_video(path) && std::fs::metadata(path).is_ok_and(|m| m.is_file()))
        .collect();
    list.sort_by(|a, b| natural_cmp(file_name(a), file_name(b)));
    list
}

fn file_name(path: &Path) -> &OsStr {
    path.file_name().unwrap_or(path.as_os_str())
}

/// Whether two names in one folder name the same file: on Windows names are
/// case-insensitive, so `EP 1.MKV` is `Ep 1.mkv`.
fn same_name(a: &OsStr, b: &OsStr) -> bool {
    if cfg!(windows) { a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase() } else { a == b }
}

/// The files Previous and Next move to from the current file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Neighbours {
    pub previous: Option<PathBuf>,
    pub next: Option<PathBuf>,
}

/// The video files sorting just before and after `current` in its folder's
/// list, read now (REQ-PLAY-001, REQ-PLAY-002). `current` need not be on the
/// list, nor exist. A URL has no folder (AC-UI-008.3).
pub fn neighbours(current: &Path) -> Neighbours {
    if is_url(&current.to_string_lossy()) {
        return Neighbours::default();
    }
    let (Some(dir), Some(name)) = (current.parent(), current.file_name()) else {
        return Neighbours::default();
    };
    if dir.as_os_str().is_empty() {
        return Neighbours::default();
    }
    let mut result = Neighbours::default();
    for path in folder_list(dir) {
        let other = file_name(&path);
        if same_name(other, name) {
            continue;
        }
        if natural_cmp(other, name).is_lt() {
            result.previous = Some(path);
        } else if result.next.is_none() {
            result.next = Some(path);
        }
    }
    result
}

/// Whether a file can be opened, for a Recent files entry (AC-PLAY-005.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    /// The file is there.
    Exists,
    /// Its folder can be read and the file isn't in it: moved or deleted.
    Missing,
    /// Neither the file nor its folder can be read: an unplugged drive, a
    /// network share that is down, no permission, or a deleted folder.
    Unreachable,
}

/// Whether `path` exists, and if not, whether that is known for sure: only
/// when its folder can be read is a file that isn't there [`FileStatus::Missing`].
pub fn file_status(path: &Path) -> FileStatus {
    match path.try_exists() {
        Ok(true) => FileStatus::Exists,
        Ok(false) if path.parent().is_some_and(|dir| std::fs::read_dir(dir).is_ok()) => FileStatus::Missing,
        _ => FileStatus::Unreachable,
    }
}

/// Extensions of the files that are in a folder list, lower case; compared
/// case-insensitively (REQ-PLAY-001).
pub const VIDEO_EXTENSIONS: &[&str] =
    &["mkv", "mp4", "m4v", "webm", "avi", "mov", "wmv", "ts", "m2ts", "mts", "mpg", "mpeg", "ogv", "flv"];

/// The Open dialog's patterns for video files: `*.mkv` for each of
/// [`VIDEO_EXTENSIONS`]. Linux file dialogs match patterns case-sensitively,
/// so there each also comes in upper case (`*.MKV`); Windows matches without
/// case. A mixed-case extension (`.Mkv`) is still only under All files.
pub fn open_dialog_patterns() -> Vec<String> {
    let lower = VIDEO_EXTENSIONS.iter().map(|e| format!("*.{e}"));
    let upper = VIDEO_EXTENSIONS.iter().filter(|_| cfg!(not(windows))).map(|e| format!("*.{}", e.to_uppercase()));
    lower.chain(upper).collect()
}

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

    #[test]
    fn ac_ui_008_3_url_has_no_neighbours() {
        let n = neighbours(Path::new("https://example.com/films/a.mkv"));
        assert!(n.previous.is_none() && n.next.is_none());
    }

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
        assert!(natural_cmp(OsStr::new("Серия"), OsStr::new("серия")).is_ne());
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

    /// A fresh folder holding empty files with these names.
    fn folder_with(names: &[&str]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for name in names {
            std::fs::write(dir.path().join(name), b"").unwrap();
        }
        dir
    }

    fn names(paths: &[PathBuf]) -> Vec<String> {
        paths.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect()
    }

    fn neighbour_names(current: &Path) -> (Option<String>, Option<String>) {
        let n = neighbours(current);
        let name = |p: Option<PathBuf>| p.map(|p| p.file_name().unwrap().to_string_lossy().into_owned());
        (name(n.previous), name(n.next))
    }

    #[test]
    fn lists_videos_in_order() {
        let dir = folder_with(&["10.mkv", "9.mp4", "Ep 2.webm", "1.MKV"]);
        let list = folder_list(dir.path());
        // Text before a number in the same place, so `Ep 2` comes first.
        assert_eq!(names(&list), ["Ep 2.webm", "1.MKV", "9.mp4", "10.mkv"]);
        assert!(list.iter().all(|p| p.parent() == Some(dir.path())));
    }

    #[test]
    fn ac_play_001_3_skips_non_video_files() {
        let dir = folder_with(&["ep1.mkv", "cover.jpg", "ep1.srt", ".DS_Store", "mkv", "A.MKV"]);
        assert_eq!(names(&folder_list(dir.path())), ["A.MKV", "ep1.mkv"]);
    }

    #[test]
    fn ac_play_001_3_skips_subfolders() {
        let dir = folder_with(&["a.mkv"]);
        std::fs::create_dir(dir.path().join("x.mkv")).unwrap();
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        std::fs::write(dir.path().join("sub").join("b.mkv"), b"").unwrap();
        assert_eq!(names(&folder_list(dir.path())), ["a.mkv"]);
    }

    #[cfg(unix)]
    #[test]
    fn ac_play_001_3_symlink_to_a_file_counts() {
        let dir = folder_with(&["a.mkv"]);
        std::os::unix::fs::symlink(dir.path().join("a.mkv"), dir.path().join("b.mkv")).unwrap();
        std::os::unix::fs::symlink(dir.path().join("gone.mkv"), dir.path().join("c.mkv")).unwrap();
        assert_eq!(names(&folder_list(dir.path())), ["a.mkv", "b.mkv"]);
    }

    #[test]
    fn ac_play_002_1_middle_file() {
        let dir = folder_with(&["08.mkv", "09.mkv", "10.mkv", "11.mkv"]);
        assert_eq!(neighbour_names(&dir.path().join("09.mkv")), (Some("08.mkv".into()), Some("10.mkv".into())));
    }

    #[test]
    fn ac_play_002_2_first_and_last() {
        let dir = folder_with(&["08.mkv", "09.mkv", "10.mkv"]);
        assert_eq!(neighbour_names(&dir.path().join("08.mkv")), (None, Some("09.mkv".into())));
        assert_eq!(neighbour_names(&dir.path().join("10.mkv")), (Some("09.mkv".into()), None));
    }

    #[test]
    fn ac_play_002_2_single_file_has_none() {
        let dir = folder_with(&["only.mkv", "cover.jpg"]);
        assert_eq!(neighbours(&dir.path().join("only.mkv")), Neighbours::default());
    }

    #[test]
    fn ac_play_001_5_deleted_current_file_still_has_neighbours() {
        let dir = folder_with(&["08.mkv", "09.mkv", "10.mkv"]);
        std::fs::remove_file(dir.path().join("09.mkv")).unwrap();
        assert_eq!(neighbour_names(&dir.path().join("09.mkv")), (Some("08.mkv".into()), Some("10.mkv".into())));
    }

    #[test]
    fn ac_play_001_5_unknown_extension_current_file() {
        let dir = folder_with(&["08.mkv", "09.xyz", "10.mkv"]);
        assert_eq!(neighbour_names(&dir.path().join("09.xyz")), (Some("08.mkv".into()), Some("10.mkv".into())));
    }

    #[test]
    fn ac_play_001_6_unreadable_folder_has_no_neighbours() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("gone").join("09.mkv");
        assert!(folder_list(missing.parent().unwrap()).is_empty());
        assert_eq!(neighbours(&missing), Neighbours::default());
        assert_eq!(neighbours(Path::new("09.mkv")), Neighbours::default());
    }

    #[test]
    fn ac_play_001_4_reads_the_folder_again() {
        let dir = folder_with(&["10.mkv", "11.mkv"]);
        let current = dir.path().join("11.mkv");
        assert_eq!(neighbour_names(&current), (Some("10.mkv".into()), None));
        std::fs::write(dir.path().join("12.mkv"), b"").unwrap();
        std::fs::remove_file(dir.path().join("10.mkv")).unwrap();
        assert_eq!(neighbour_names(&current), (None, Some("12.mkv".into())));
    }

    /// The current file's name as typed may differ in case from the name on
    /// disk; on Windows that is the same file, never its own neighbour.
    #[cfg(windows)]
    #[test]
    fn current_file_in_another_case_is_not_its_own_neighbour() {
        let dir = folder_with(&["Ep 1.mkv", "Ep 2.mkv"]);
        assert_eq!(neighbour_names(&dir.path().join("EP 1.MKV")), (None, Some("Ep 2.mkv".into())));
        assert_eq!(neighbour_names(&dir.path().join("ep 2.mkv")), (Some("Ep 1.mkv".into()), None));
    }

    #[test]
    fn open_dialog_patterns_cover_every_video_extension() {
        let patterns = open_dialog_patterns();
        for ext in VIDEO_EXTENSIONS {
            assert!(patterns.contains(&format!("*.{ext}")), "*.{ext}");
            // Linux dialogs match case-sensitively; Windows' doesn't.
            let upper = format!("*.{}", ext.to_uppercase());
            assert_eq!(patterns.contains(&upper), cfg!(not(windows)), "{upper}");
        }
    }

    #[test]
    fn ac_play_005_4_a_file_that_is_there_exists() {
        let dir = folder_with(&["Ep 1.mkv"]);
        assert_eq!(file_status(&dir.path().join("Ep 1.mkv")), FileStatus::Exists);
    }

    #[test]
    fn ac_play_005_4_a_file_gone_from_a_readable_folder_is_missing() {
        let dir = folder_with(&["Ep 1.mkv"]);
        assert_eq!(file_status(&dir.path().join("Ep 2.mkv")), FileStatus::Missing);
    }

    #[test]
    fn ac_play_005_4_a_file_whose_folder_is_gone_is_unreachable() {
        // As on an unplugged drive: the folder itself isn't there.
        let dir = folder_with(&[]);
        assert_eq!(file_status(&dir.path().join("Disk").join("Ep 1.mkv")), FileStatus::Unreachable);
    }
}
