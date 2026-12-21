//! Kinoteka's own state: recent files with their saved positions and saved
//! tracks, saved contrast and saved picture adjustments, and the volume and
//! mute (REQ-PLAY-004, REQ-PLAY-005, REQ-PLAY-006, REQ-PLAY-007,
//! REQ-PLAY-009, REQ-PLAY-010).

use std::io::{self, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;

use serde::{Deserialize, Serialize};

use crate::adjustments::{SavedAdjustments, deserialize_adjustments};
use crate::contrast::{Contrast, deserialize_contrast};
use crate::tracks::{TrackChoice, deserialize_choice};

/// The file in the data folder that holds [`AppState`].
pub const STATE_FILE: &str = "state.json";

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
    /// mpv's volume as last reported. `None` until mpv first reports one
    /// (the first start, or an older `state.json`), and then `mpv.conf`
    /// decides; once saved, it wins over `volume=` in `mpv.conf`
    /// (AC-PLAY-007.3, 007.4).
    pub volume: Option<f64>,
    /// mpv's mute as last reported; `None` and saved as for `volume`.
    pub muted: Option<bool>,
    /// Set when `state.json` exists but couldn't be read: [`AppState::save`]
    /// then writes nothing, so the file survives this run (AC-PLAY-004.7).
    #[serde(skip)]
    read_only: bool,
}

/// One entry of Recent files.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecentFile {
    pub path: PathBuf,
    /// The saved position in seconds; `None` for none or a finished file.
    pub position: Option<f64>,
    /// The saved audio track; `None` for none saved (REQ-PLAY-006).
    #[serde(deserialize_with = "deserialize_choice", skip_serializing_if = "Option::is_none")]
    pub audio: Option<TrackChoice>,
    /// The saved subtitle track; `None` for none saved.
    #[serde(deserialize_with = "deserialize_choice", skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<TrackChoice>,
    /// The saved contrast; `None` for none, when the file follows
    /// `mpv.conf` (REQ-PLAY-009).
    #[serde(deserialize_with = "deserialize_contrast", skip_serializing_if = "Option::is_none")]
    pub contrast: Option<Contrast>,
    /// The file's saved picture adjustments; not written when empty, so the
    /// file follows `mpv.conf` for them (REQ-PLAY-010).
    #[serde(deserialize_with = "deserialize_adjustments", skip_serializing_if = "SavedAdjustments::is_empty")]
    pub adjustments: SavedAdjustments,
}

impl AppState {
    /// Reads `state.json` from `data_dir`. A missing file is empty state; a
    /// file that isn't Kinoteka's state is renamed to `state.json.bad`; a file
    /// that can't be read is left alone and never written this run
    /// (AC-PLAY-004.7).
    pub fn load(data_dir: &Path) -> AppState {
        let file = data_dir.join(STATE_FILE);
        let bytes = match std::fs::read(&file) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return AppState::default(),
            Err(e) => {
                log::error!("Can't read {}: {e}; starting without recent files, and not saving them", file.display());
                return AppState { read_only: true, ..AppState::default() };
            }
        };
        match serde_json::from_slice(&bytes) {
            Ok(state) => state,
            Err(e) => {
                let bad = data_dir.join(format!("{STATE_FILE}.bad"));
                match std::fs::rename(&file, &bad) {
                    Ok(()) => {
                        log::warn!("{} isn't Kinoteka's state ({e}); moved it to {}", file.display(), bad.display());
                        AppState::default()
                    }
                    Err(rename_error) => {
                        log::error!(
                            "{} isn't Kinoteka's state ({e}) and can't be moved aside ({rename_error}); not saving",
                            file.display()
                        );
                        AppState { read_only: true, ..AppState::default() }
                    }
                }
            }
        }
    }

    /// Writes `state.json` in `data_dir` (created if needed) through a
    /// temporary file, flushed to disk and then renamed over it. Recent files
    /// whose path isn't valid Unicode stay in memory but aren't written: JSON
    /// can't hold them, and they must not stop the rest from being saved.
    pub fn save(&self, data_dir: &Path) -> io::Result<()> {
        if self.read_only {
            return Ok(());
        }
        let mut saved = self.clone();
        saved.recent.retain(|r| {
            let ok = r.path.to_str().is_some();
            if !ok {
                log::warn!("Not saving {} in Recent files: its path isn't valid Unicode", r.path.display());
            }
            ok
        });
        let text = serde_json::to_string_pretty(&saved).map_err(io::Error::other)?;
        std::fs::create_dir_all(data_dir)?;
        // A unique name, so two running instances never write the same file.
        let mut tmp =
            tempfile::Builder::new().prefix(&format!("{STATE_FILE}.")).suffix(".tmp").tempfile_in(data_dir)?;
        tmp.write_all(text.as_bytes())?;
        tmp.as_file().sync_all()?;
        tmp.persist(data_dir.join(STATE_FILE)).map_err(|e| e.error)?;
        Ok(())
    }

    /// Records that `path` was opened: it moves (or is added) to the front of
    /// Recent files, keeping its saved position; the oldest beyond
    /// [`MAX_RECENT`] are dropped with their positions (REQ-PLAY-005).
    pub fn opened(&mut self, path: &Path) {
        let path = normalize(path);
        let entry = match self.index_of(&path) {
            Some(i) => self.recent.remove(i),
            None => RecentFile { path, ..RecentFile::default() },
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

    /// Saves the tracks `path` is playing with (AC-PLAY-006.7); a `None` kind
    /// keeps what was saved for it. A file not on Recent files is ignored.
    /// A finished file keeps its tracks: [`AppState::stopped`] leaves them.
    pub fn save_tracks(&mut self, path: &Path, audio: Option<TrackChoice>, subtitle: Option<TrackChoice>) {
        let Some(i) = self.index_of(&normalize(path)) else {
            return;
        };
        let entry = &mut self.recent[i];
        entry.audio = audio.or(entry.audio);
        entry.subtitle = subtitle.or(entry.subtitle);
    }

    /// The saved audio and subtitle track of `path`.
    pub fn saved_tracks(&self, path: &Path) -> (Option<TrackChoice>, Option<TrackChoice>) {
        self.index_of(&normalize(path)).map_or((None, None), |i| (self.recent[i].audio, self.recent[i].subtitle))
    }

    /// Saves the contrast chosen for `path`; `None` removes it, so the file
    /// follows `mpv.conf` again (AC-PLAY-009.4, 009.5). A file not on Recent
    /// files is ignored; a finished file keeps it.
    pub fn save_contrast(&mut self, path: &Path, contrast: Option<Contrast>) {
        if let Some(i) = self.index_of(&normalize(path)) {
            self.recent[i].contrast = contrast;
        }
    }

    /// The saved contrast of `path`.
    pub fn saved_contrast(&self, path: &Path) -> Option<Contrast> {
        self.index_of(&normalize(path)).and_then(|i| self.recent[i].contrast)
    }

    /// Saves the picture adjustments of `path`; empty ones remove them, so the
    /// file follows `mpv.conf` for them again (REQ-PLAY-010). A file not on
    /// Recent files is ignored; a finished file keeps them.
    pub fn save_adjustments(&mut self, path: &Path, adjustments: SavedAdjustments) {
        if let Some(i) = self.index_of(&normalize(path)) {
            self.recent[i].adjustments = adjustments;
        }
    }

    /// The saved picture adjustments of `path`.
    pub fn saved_adjustments(&self, path: &Path) -> SavedAdjustments {
        self.index_of(&normalize(path)).map_or(SavedAdjustments::default(), |i| self.recent[i].adjustments)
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

/// Writes `state.json` on its own thread, so a slow disk never holds up the
/// UI. Saves are written in order; when several are queued only the newest
/// is written. Errors are logged and playback goes on (AC-PLAY-004.6).
pub struct Saver {
    tx: Option<Sender<AppState>>,
    thread: Option<JoinHandle<()>>,
}

impl Saver {
    pub fn new(data_dir: PathBuf) -> Saver {
        let (tx, rx) = channel::<AppState>();
        let thread = std::thread::Builder::new().name("state-saver".into()).spawn(move || {
            while let Ok(mut state) = rx.recv() {
                while let Ok(newer) = rx.try_recv() {
                    state = newer;
                }
                if let Err(e) = state.save(&data_dir) {
                    log::error!("can't save {STATE_FILE}: {e}");
                }
            }
        });
        match thread {
            Ok(thread) => Saver { tx: Some(tx), thread: Some(thread) },
            Err(e) => {
                log::error!("can't start the thread that saves {STATE_FILE}: {e}; not saving");
                Saver { tx: None, thread: None }
            }
        }
    }

    /// Queues `state` to be written.
    pub fn save(&self, state: &AppState) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(state.clone());
        }
    }

    /// Writes what is queued and stops the thread; later saves are ignored.
    /// Call before exit, so the last state reaches the disk.
    pub fn finish(&mut self) {
        self.tx = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Saver {
    fn drop(&mut self) {
        self.finish();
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

    fn sample() -> AppState {
        let mut state = AppState::default();
        state.opened(Path::new("a.mkv"));
        state.opened(Path::new("b.mkv"));
        state.stopped(Path::new("a.mkv"), 1164.2, Some(2400.0), false);
        state.volume = Some(70.0);
        state.muted = Some(false);
        state
    }

    fn entries(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> =
            std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }

    fn write_state(dir: &Path, text: &str) {
        std::fs::write(dir.join(STATE_FILE), text).unwrap();
    }

    #[test]
    fn ac_play_005_6_round_trip() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("Kinoteka");
        sample().save(&dir).unwrap();
        assert_eq!(AppState::load(&dir), sample());
    }

    #[test]
    fn missing_file_is_empty_state() {
        let t = tempfile::tempdir().unwrap();
        assert_eq!(AppState::load(t.path()), AppState::default());
    }

    #[test]
    fn ac_play_004_7_corrupt_file_is_kept_aside() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join("state.json.bad"), "older").unwrap();
        write_state(t.path(), "{\"rec");
        assert_eq!(AppState::load(t.path()), AppState::default());
        assert_eq!(std::fs::read_to_string(t.path().join("state.json.bad")).unwrap(), "{\"rec");
        assert!(!t.path().join(STATE_FILE).exists());
    }

    #[test]
    fn wrong_shape_is_kept_aside() {
        let t = tempfile::tempdir().unwrap();
        write_state(t.path(), r#"{"recent": 5}"#);
        assert_eq!(AppState::load(t.path()), AppState::default());
        assert!(t.path().join("state.json.bad").exists());
    }

    #[test]
    fn ac_play_004_7_unreadable_file_is_left_alone() {
        let t = tempfile::tempdir().unwrap();
        // A folder named state.json can't be read as a file, like a locked one.
        std::fs::create_dir(t.path().join(STATE_FILE)).unwrap();
        let state = AppState::load(t.path());
        assert!(state.recent.is_empty());
        assert_eq!((state.volume, state.muted), (None, None));
        assert!(t.path().join(STATE_FILE).is_dir());
        assert!(!t.path().join("state.json.bad").exists());
        let mut state = state;
        state.opened(Path::new("a.mkv"));
        state.save(t.path()).unwrap();
        assert!(t.path().join(STATE_FILE).is_dir());
        assert_eq!(entries(t.path()), vec![STATE_FILE.to_string()], "no temporary file left");
    }

    #[test]
    fn partial_file_loads() {
        let t = tempfile::tempdir().unwrap();
        write_state(t.path(), r#"{"muted": true}"#);
        let state = AppState::load(t.path());
        assert_eq!(state.muted, Some(true));
        assert_eq!(state.volume, None);
        assert!(state.recent.is_empty());
    }

    #[test]
    fn unknown_fields_are_ignored() {
        let t = tempfile::tempdir().unwrap();
        write_state(t.path(), r#"{"volume": 40.0, "future": [1, 2], "recent": [{"path": "x.mkv", "extra": 1}]}"#);
        let state = AppState::load(t.path());
        assert_eq!(state.volume, Some(40.0));
        assert_eq!(state.recent_paths(), vec![PathBuf::from("x.mkv")]);
        assert_eq!(state.recent[0].position, None);
    }

    #[test]
    fn save_replaces_atomically() {
        let t = tempfile::tempdir().unwrap();
        write_state(t.path(), "old");
        sample().save(t.path()).unwrap();
        assert_eq!(entries(t.path()), vec![STATE_FILE.to_string()], "no temporary file left");
        assert_eq!(AppState::load(t.path()), sample());
    }

    /// A path serde can't write as a string must not stop the rest from
    /// being saved.
    fn assert_saves_without(bad: PathBuf) {
        let t = tempfile::tempdir().unwrap();
        let mut state = AppState::default();
        state.opened(Path::new("good.mkv"));
        state.opened(&bad);
        state.volume = Some(30.0);
        state.save(t.path()).unwrap();
        let loaded = AppState::load(t.path());
        assert_eq!(loaded.recent_paths(), vec![p("good.mkv")]);
        assert_eq!(loaded.volume, Some(30.0));
        assert_eq!(state.recent.len(), 2, "kept in memory for this run");
    }

    #[cfg(windows)]
    #[test]
    fn non_unicode_path_is_not_saved_windows() {
        use std::os::windows::ffi::OsStringExt;
        let name = std::ffi::OsString::from_wide(&[0xD800, u16::from(b'a'), u16::from(b'.'), u16::from(b'm')]);
        assert_saves_without(std::env::temp_dir().join(name));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn non_unicode_path_is_not_saved_linux() {
        use std::os::unix::ffi::OsStrExt;
        assert_saves_without(Path::new("/films").join(std::ffi::OsStr::from_bytes(b"\xff.mkv")));
    }

    #[test]
    fn non_ascii_paths_round_trip() {
        let t = tempfile::tempdir().unwrap();
        let mut state = AppState::default();
        state.opened(Path::new("Фильмы/Сезон 1/01 — пилот.mkv"));
        state.opened(Path::new("映画/第1話.mkv"));
        state.save(t.path()).unwrap();
        assert_eq!(AppState::load(t.path()), state);
    }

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
    fn zero_duration_is_finished() {
        let mut state = state_with(&["a.mkv"]);
        state.stopped(Path::new("a.mkv"), 10.0, Some(100.0), false);
        state.stopped(Path::new("a.mkv"), 3.0, Some(0.0), false);
        assert_eq!(state.resume_position(Path::new("a.mkv")), None);
    }

    #[test]
    fn first_spelling_is_kept() {
        let mut state = AppState::default();
        state.opened(Path::new("A.mkv"));
        state.opened(Path::new("a.mkv"));
        let expected = if cfg!(windows) { vec![p("A.mkv")] } else { vec![p("a.mkv"), p("A.mkv")] };
        assert_eq!(state.recent_paths(), expected);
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

    #[test]
    fn the_saver_writes_the_latest_state() {
        let t = tempfile::tempdir().unwrap();
        let mut saver = Saver::new(t.path().to_path_buf());
        saver.save(&state_with(&["a.mkv"]));
        saver.save(&state_with(&["b.mkv", "a.mkv"]));
        saver.finish();
        assert_eq!(AppState::load(t.path()).recent_paths(), vec![p("b.mkv"), p("a.mkv")]);
    }

    #[test]
    fn the_saver_ignores_saves_after_finish() {
        let t = tempfile::tempdir().unwrap();
        let mut saver = Saver::new(t.path().to_path_buf());
        saver.save(&state_with(&["a.mkv"]));
        saver.finish();
        saver.save(&state_with(&["b.mkv"]));
        saver.finish();
        assert_eq!(AppState::load(t.path()).recent_paths(), vec![p("a.mkv")]);
    }

    #[test]
    fn ac_play_006_7_tracks_round_trip_as_mpv_values() {
        let t = tempfile::tempdir().unwrap();
        let mut state = state_with(&["a.mkv"]);
        state.save_tracks(&p("a.mkv"), Some(TrackChoice::Id(2)), Some(TrackChoice::Off));
        state.save(t.path()).unwrap();
        let text: String = std::fs::read_to_string(t.path().join(STATE_FILE)).unwrap().split_whitespace().collect();
        assert!(text.contains(r#""audio":2"#), "{text}");
        assert!(text.contains(r#""subtitle":"no""#), "{text}");
        assert_eq!(
            AppState::load(t.path()).saved_tracks(&p("a.mkv")),
            (Some(TrackChoice::Id(2)), Some(TrackChoice::Off))
        );
    }

    #[test]
    fn no_saved_tracks_are_not_written() {
        let t = tempfile::tempdir().unwrap();
        state_with(&["a.mkv"]).save(t.path()).unwrap();
        let text = std::fs::read_to_string(t.path().join(STATE_FILE)).unwrap();
        assert!(!text.contains("audio") && !text.contains("subtitle"), "{text}");
    }

    #[test]
    fn ac_play_006_7_none_leaves_a_kind_as_saved() {
        let mut state = state_with(&["a.mkv"]);
        state.save_tracks(&p("a.mkv"), Some(TrackChoice::Id(2)), Some(TrackChoice::Id(4)));
        state.save_tracks(&p("a.mkv"), Some(TrackChoice::Id(1)), None);
        assert_eq!(state.saved_tracks(&p("a.mkv")), (Some(TrackChoice::Id(1)), Some(TrackChoice::Id(4))));
    }

    #[test]
    fn tracks_of_a_file_not_in_recent_files_are_not_saved() {
        let mut state = state_with(&["a.mkv"]);
        state.save_tracks(&p("b.mkv"), Some(TrackChoice::Id(2)), None);
        assert_eq!(state.saved_tracks(&p("b.mkv")), (None, None));
        assert_eq!(state.recent_paths(), vec![p("a.mkv")]);
    }

    #[test]
    fn ac_play_006_7_finished_file_keeps_its_tracks() {
        let mut state = state_with(&["a.mkv"]);
        state.save_tracks(&p("a.mkv"), Some(TrackChoice::Id(2)), None);
        state.stopped(&p("a.mkv"), 100.0, Some(100.0), true);
        assert_eq!(state.resume_position(&p("a.mkv")), None);
        assert_eq!(state.saved_tracks(&p("a.mkv")).0, Some(TrackChoice::Id(2)));
    }

    #[test]
    fn ac_play_006_7_tracks_dropped_with_the_entry() {
        let mut state = state_with(&["a.mkv"]);
        state.save_tracks(&p("a.mkv"), Some(TrackChoice::Id(2)), None);
        state.remove(&p("a.mkv"));
        state.opened(&p("a.mkv"));
        assert_eq!(state.saved_tracks(&p("a.mkv")), (None, None));
    }

    #[test]
    fn ac_play_006_10_bad_track_value_is_dropped_alone() {
        let t = tempfile::tempdir().unwrap();
        write_state(
            t.path(),
            r#"{"recent":[{"path":"a.mkv","position":5.0,"audio":"x","subtitle":-1},{"path":"b.mkv","audio":1.5}]}"#,
        );
        let state = AppState::load(t.path());
        assert_eq!(state.recent.len(), 2);
        assert_eq!(state.recent[0].position, Some(5.0));
        assert_eq!(state.saved_tracks(Path::new("a.mkv")), (None, None));
        assert_eq!(state.saved_tracks(Path::new("b.mkv")), (None, None));
        assert!(!t.path().join("state.json.bad").exists());
    }

    #[test]
    fn ac_play_009_5_contrast_round_trips_as_mpv_value() {
        let t = tempfile::tempdir().unwrap();
        let mut state = state_with(&["a.mkv", "b.mkv"]);
        state.save_contrast(&p("a.mkv"), Some(Contrast::Infinite));
        state.save(t.path()).unwrap();
        let text: String = std::fs::read_to_string(t.path().join(STATE_FILE)).unwrap().split_whitespace().collect();
        assert!(text.contains(r#""contrast":"inf""#), "{text}");
        assert_eq!(text.matches("contrast").count(), 1, "none written for b.mkv: {text}");
        let loaded = AppState::load(t.path());
        assert_eq!(loaded.saved_contrast(&p("a.mkv")), Some(Contrast::Infinite));
        assert_eq!(loaded.saved_contrast(&p("b.mkv")), None);
    }

    #[test]
    fn ac_play_009_4_none_clears() {
        let mut state = state_with(&["a.mkv"]);
        state.save_contrast(&p("a.mkv"), Some(Contrast::Auto));
        assert_eq!(state.saved_contrast(&p("a.mkv")), Some(Contrast::Auto));
        state.save_contrast(&p("a.mkv"), None);
        assert_eq!(state.saved_contrast(&p("a.mkv")), None);
    }

    #[test]
    fn ac_play_009_5_kept_when_finished_dropped_with_the_entry() {
        let mut state = state_with(&["a.mkv"]);
        state.save_contrast(&p("a.mkv"), Some(Contrast::Infinite));
        state.stopped(&p("a.mkv"), 100.0, Some(100.0), true);
        assert_eq!(state.saved_contrast(&p("a.mkv")), Some(Contrast::Infinite));
        state.remove(&p("a.mkv"));
        state.opened(&p("a.mkv"));
        assert_eq!(state.saved_contrast(&p("a.mkv")), None);
    }

    #[test]
    fn contrast_of_a_file_not_in_recent_files_is_not_saved() {
        let mut state = state_with(&["a.mkv"]);
        state.save_contrast(&p("b.mkv"), Some(Contrast::Infinite));
        assert_eq!(state.saved_contrast(&p("b.mkv")), None);
        assert_eq!(state.recent_paths(), vec![p("a.mkv")]);
    }

    #[test]
    fn ac_play_009_7_bad_contrast_is_dropped_alone() {
        let t = tempfile::tempdir().unwrap();
        write_state(
            t.path(),
            r#"{"recent":[{"path":"a.mkv","position":5.0,"audio":2,"contrast":"max"},{"path":"b.mkv","contrast":3}]}"#,
        );
        let state = AppState::load(t.path());
        assert_eq!(state.recent.len(), 2);
        assert_eq!(state.recent[0].position, Some(5.0));
        // The entries are read as written (a path from the file is not made
        // absolute), so they are checked directly, not looked up by path.
        assert_eq!(state.recent[0].audio, Some(TrackChoice::Id(2)));
        assert_eq!(state.recent[0].contrast, None);
        assert_eq!(state.recent[1].contrast, None);
        assert!(!t.path().join("state.json.bad").exists());
    }

    #[test]
    fn ac_play_010_3_round_trip() {
        let t = tempfile::tempdir().unwrap();
        let mut state = state_with(&["a.mkv", "b.mkv"]);
        state.save_adjustments(
            &p("a.mkv"),
            SavedAdjustments { brightness: Some(20.0), contrast: None, gamma: Some(-10.0) },
        );
        state.save(t.path()).unwrap();
        let text: String = std::fs::read_to_string(t.path().join(STATE_FILE)).unwrap().split_whitespace().collect();
        assert!(text.contains(r#""adjustments":{"#), "{text}");
        assert_eq!(text.matches("adjustments").count(), 1, "none written for b.mkv: {text}");
        let loaded = AppState::load(t.path());
        assert_eq!(loaded.saved_adjustments(&p("a.mkv")).brightness, Some(20.0));
        assert_eq!(loaded.saved_adjustments(&p("b.mkv")), SavedAdjustments::default());
    }

    #[test]
    fn ac_play_010_3_none_is_not_written() {
        let t = tempfile::tempdir().unwrap();
        state_with(&["a.mkv"]).save(t.path()).unwrap();
        let text = std::fs::read_to_string(t.path().join(STATE_FILE)).unwrap();
        assert!(!text.contains("adjustments"), "{text}");
    }

    #[test]
    fn ac_play_010_3_kept_when_finished_dropped_with_the_entry() {
        let mut state = state_with(&["a.mkv"]);
        let adj = SavedAdjustments { brightness: Some(20.0), contrast: None, gamma: None };
        state.save_adjustments(&p("a.mkv"), adj);
        state.stopped(&p("a.mkv"), 100.0, Some(100.0), true);
        assert_eq!(state.saved_adjustments(&p("a.mkv")), adj);
        state.remove(&p("a.mkv"));
        state.opened(&p("a.mkv"));
        assert_eq!(state.saved_adjustments(&p("a.mkv")), SavedAdjustments::default());
    }

    #[test]
    fn ac_play_010_5_bad_adjustment_is_dropped_alone() {
        let t = tempfile::tempdir().unwrap();
        write_state(
            t.path(),
            r#"{"recent":[{"path":"a.mkv","position":5.0,"adjustments":{"brightness":"x","contrast":2}},{"path":"b.mkv","adjustments":"no"}]}"#,
        );
        let state = AppState::load(t.path());
        assert_eq!(state.recent.len(), 2);
        assert_eq!(state.recent[0].position, Some(5.0));
        assert_eq!(state.recent[0].adjustments.contrast, Some(2.0));
        assert!(state.recent[0].adjustments.brightness.is_none());
        assert!(state.recent[1].adjustments.is_empty());
        assert!(!t.path().join("state.json.bad").exists());
    }

    #[test]
    fn adjustments_of_a_file_not_in_recent_files_are_not_saved() {
        let mut state = state_with(&["a.mkv"]);
        state.save_adjustments(&p("b.mkv"), SavedAdjustments { brightness: Some(20.0), ..Default::default() });
        assert_eq!(state.saved_adjustments(&p("b.mkv")), SavedAdjustments::default());
        assert_eq!(state.recent_paths(), vec![p("a.mkv")]);
    }
}
