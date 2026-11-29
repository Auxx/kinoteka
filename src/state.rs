//! Kinoteka's own state: recent files with their saved positions, and the
//! volume and mute (REQ-PLAY-004, REQ-PLAY-005, REQ-PLAY-007).

use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

/// How many files Recent files keeps (REQ-PLAY-005).
pub const MAX_RECENT: usize = 20;

/// A file stopped at or past this fraction of its duration is finished
/// (REQ-PLAY-004).
pub const FINISHED_FRACTION: f64 = 0.95;

/// Everything Kinoteka keeps between runs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    /// Newest first, at most [`MAX_RECENT`], no two the same file.
    pub recent: Vec<RecentFile>,
    /// `None` until the user changes it, so `mpv.conf` decides (AC-PLAY-007.4).
    pub volume: Option<f64>,
    /// `None` until the user changes it, so `mpv.conf` decides (AC-PLAY-007.4).
    pub muted: Option<bool>,
}

/// One entry of Recent files.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecentFile {
    pub path: PathBuf,
    /// The saved position in seconds; `None` for none or a finished file.
    pub position: Option<f64>,
}

impl AppState {
    /// Records that `path` was opened: it moves (or is added) to the front of
    /// Recent files, keeping its saved position; the oldest beyond
    /// [`MAX_RECENT`] are dropped with their positions (REQ-PLAY-005).
    pub fn opened(&mut self, path: &Path) {
        let path = normalize(path);
        let entry = match self.index_of(&path) {
            Some(i) => self.recent.remove(i),
            None => RecentFile { path, position: None },
        };
        self.recent.insert(0, entry);
        self.recent.truncate(MAX_RECENT);
    }

    /// Records that playback of `path` stopped at `position` seconds. Clears
    /// the saved position of a finished file (`at_end`, or within the last 5%
    /// of a known `duration`), else saves it (REQ-PLAY-004). A file not on
    /// Recent files is ignored.
    pub fn stopped(&mut self, path: &Path, position: f64, duration: Option<f64>, at_end: bool) {
        let Some(i) = self.index_of(&normalize(path)) else {
            return;
        };
        // mpv can report a position a little before 0 or past the end.
        let position = position.max(0.0);
        let finished = at_end || duration.is_some_and(|d| position >= FINISHED_FRACTION * d);
        self.recent[i].position = if finished { None } else { Some(position) };
    }

    /// The saved position of `path`, if it has one.
    pub fn resume_position(&self, path: &Path) -> Option<f64> {
        self.index_of(&normalize(path)).and_then(|i| self.recent[i].position)
    }

    /// Removes `path` from Recent files, with its saved position.
    pub fn remove(&mut self, path: &Path) {
        if let Some(i) = self.index_of(&normalize(path)) {
            self.recent.remove(i);
        }
    }

    /// Empties Recent files, dropping every saved position (AC-PLAY-005.5).
    pub fn clear_recent(&mut self) {
        self.recent.clear();
    }

    /// The paths on Recent files, newest first.
    pub fn recent_paths(&self) -> Vec<PathBuf> {
        self.recent.iter().map(|r| r.path.clone()).collect()
    }

    fn index_of(&self, normalized: &Path) -> Option<usize> {
        self.recent.iter().position(|r| same_path(&r.path, normalized))
    }
}

/// `path` made absolute, with `.` and `..` removed lexically; symbolic links
/// and short names are not resolved.
pub fn normalize(path: &Path) -> PathBuf {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut out = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(out.components().next_back(), Some(Component::Normal(_))) {
                    out.pop();
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// Whether two normalized paths name the same file: case-insensitively on
/// Windows, exactly on Linux (REQ-PLAY-005).
pub fn same_path(a: &Path, b: &Path) -> bool {
    if cfg!(windows) {
        let lower = |p: &Path| p.to_string_lossy().chars().flat_map(char::to_lowercase).collect::<String>();
        lower(a) == lower(b)
    } else {
        a == b
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(name: &str) -> PathBuf {
        normalize(Path::new(name))
    }

    /// A state whose Recent files are `names`, newest first.
    fn state_with(names: &[&str]) -> AppState {
        let mut state = AppState::default();
        for name in names.iter().rev() {
            state.opened(Path::new(name));
        }
        state
    }

    #[test]
    fn ac_play_005_1_newest_first() {
        let mut state = AppState::default();
        state.opened(Path::new("a.mkv"));
        state.opened(Path::new("b.mkv"));
        assert_eq!(state.recent_paths(), vec![p("b.mkv"), p("a.mkv")]);
    }

    #[test]
    fn ac_play_005_2_no_duplicates() {
        let mut state = state_with(&["c.mkv", "b.mkv", "a.mkv"]);
        state.opened(Path::new("a.mkv"));
        assert_eq!(state.recent_paths(), vec![p("a.mkv"), p("c.mkv"), p("b.mkv")]);
    }

    #[test]
    fn ac_play_005_1_keeps_twenty() {
        let mut state = AppState::default();
        state.opened(Path::new("0.mkv"));
        state.stopped(Path::new("0.mkv"), 10.0, Some(100.0), false);
        for i in 1..=MAX_RECENT {
            state.opened(Path::new(&format!("{i}.mkv")));
        }
        assert_eq!(state.recent.len(), MAX_RECENT);
        assert_eq!(state.recent_paths()[0], p("20.mkv"));
        assert_eq!(state.recent_paths()[MAX_RECENT - 1], p("1.mkv"));
        assert_eq!(state.resume_position(Path::new("0.mkv")), None);
        state.opened(Path::new("0.mkv"));
        assert_eq!(state.resume_position(Path::new("0.mkv")), None);
    }

    #[test]
    fn ac_play_004_2_saves_a_position() {
        let mut state = state_with(&["a.mkv"]);
        state.stopped(Path::new("a.mkv"), 42.5, Some(100.0), false);
        assert_eq!(state.resume_position(Path::new("a.mkv")), Some(42.5));
    }

    #[test]
    fn ac_play_004_3_last_five_percent_is_finished() {
        let mut state = state_with(&["a.mkv"]);
        state.stopped(Path::new("a.mkv"), 95.0, Some(100.0), false);
        assert_eq!(state.resume_position(Path::new("a.mkv")), None);
        state.stopped(Path::new("a.mkv"), 94.9, Some(100.0), false);
        assert_eq!(state.resume_position(Path::new("a.mkv")), Some(94.9));
    }

    #[test]
    fn ac_play_004_3_end_is_finished() {
        let mut state = state_with(&["a.mkv"]);
        state.stopped(Path::new("a.mkv"), 10.0, Some(100.0), false);
        state.stopped(Path::new("a.mkv"), 50.0, Some(100.0), true);
        assert_eq!(state.resume_position(Path::new("a.mkv")), None);
    }

    #[test]
    fn ac_play_004_4_unknown_duration_keeps_the_position() {
        let mut state = state_with(&["a.mkv"]);
        state.stopped(Path::new("a.mkv"), 5000.0, None, false);
        assert_eq!(state.resume_position(Path::new("a.mkv")), Some(5000.0));
        state.stopped(Path::new("a.mkv"), 5000.0, None, true);
        assert_eq!(state.resume_position(Path::new("a.mkv")), None);
    }

    #[test]
    fn positions_are_clamped() {
        let mut state = state_with(&["a.mkv"]);
        state.stopped(Path::new("a.mkv"), -0.2, Some(100.0), false);
        assert_eq!(state.resume_position(Path::new("a.mkv")), Some(0.0));
        state.stopped(Path::new("a.mkv"), 100.3, Some(100.0), false);
        assert_eq!(state.resume_position(Path::new("a.mkv")), None);
    }

    #[test]
    fn reopening_keeps_the_position() {
        let mut state = state_with(&["a.mkv", "b.mkv"]);
        state.stopped(Path::new("b.mkv"), 30.0, Some(100.0), false);
        state.opened(Path::new("b.mkv"));
        assert_eq!(state.recent_paths()[0], p("b.mkv"));
        assert_eq!(state.resume_position(Path::new("b.mkv")), Some(30.0));
    }

    #[test]
    fn stopped_for_an_unlisted_file_is_ignored() {
        let mut state = state_with(&["a.mkv"]);
        let before = state.clone();
        state.stopped(Path::new("other.mkv"), 30.0, Some(100.0), false);
        assert_eq!(state, before);
        assert_eq!(state.resume_position(Path::new("other.mkv")), None);
    }

    #[test]
    fn remove_and_clear() {
        let mut state = state_with(&["a.mkv", "b.mkv", "c.mkv"]);
        state.stopped(Path::new("b.mkv"), 30.0, Some(100.0), false);
        state.remove(Path::new("b.mkv"));
        assert_eq!(state.recent_paths(), vec![p("a.mkv"), p("c.mkv")]);
        state.opened(Path::new("b.mkv"));
        assert_eq!(state.resume_position(Path::new("b.mkv")), None);
        state.clear_recent();
        assert!(state.recent_paths().is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn windows_paths_match_case_insensitively() {
        let mut state = AppState::default();
        state.opened(Path::new(r"C:\Films\A.mkv"));
        state.stopped(Path::new(r"c:\films\a.MKV"), 12.0, Some(100.0), false);
        state.opened(Path::new(r"c:\films\a.mkv"));
        assert_eq!(state.recent.len(), 1);
        assert_eq!(state.resume_position(Path::new(r"C:\FILMS\A.MKV")), Some(12.0));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_paths_are_case_sensitive() {
        let mut state = AppState::default();
        state.opened(Path::new("/films/A.mkv"));
        state.opened(Path::new("/films/a.mkv"));
        assert_eq!(state.recent.len(), 2);
    }

    #[test]
    fn dot_dot_is_one_entry() {
        let mut state = AppState::default();
        state.opened(Path::new("x/../a.mkv"));
        state.opened(Path::new("./a.mkv"));
        state.opened(Path::new("a.mkv"));
        assert_eq!(state.recent_paths(), vec![p("a.mkv")]);
        assert!(state.recent_paths()[0].is_absolute());
    }
}
