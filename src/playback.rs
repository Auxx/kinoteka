//! Playback state mirrored from mpv, and the commands the controls send.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::adjustments::SavedAdjustments;
use crate::contrast::Contrast;
use crate::mpv::MpvEvent;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlaybackState {
    pub position: Option<f64>,
    pub duration: Option<f64>,
    pub paused: bool,
    pub eof: bool,
    pub has_file: bool,
    /// A file has loaded since start: the welcome screen is gone for good
    /// (REQ-UI-009).
    pub played: bool,
    /// A file was asked for and hasn't loaded yet: events until then may
    /// still be the old file's, or a file asked for before it.
    loading: bool,
    /// The playlist entry of the file asked for, as `loadfile` returned it;
    /// `None` when mpv didn't say, and then any file that loads is it.
    requested: Option<i64>,
    /// The playlist entries of the files asked for before `requested` while
    /// it was loading: mpv may still load one of them before it gets to the
    /// last request.
    earlier: Vec<i64>,
    /// The playlist entry mpv started opening last (`StartFile`).
    started: Option<i64>,
    /// The file asked for starts playing once it loads, unless Play/Pause
    /// was pressed while it loaded with an earlier file still shown.
    play_on_load: bool,
}

/// Whose file a `FileLoaded` is, as [`PlaybackState::load_kind`] tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadKind {
    /// The file Kinoteka asked for last.
    Requested,
    /// A file asked for before the last one, which mpv loaded before it got
    /// to the last request: it is about to be replaced, and doesn't count.
    Superseded,
    /// A file mpv opened itself (dropped on its window, a playlist entry),
    /// also while a file asked for was loading: mpv replaced that one.
    Own,
}

impl PlaybackState {
    /// Call when a file is asked for, with the playlist entry `loadfile`
    /// returned. Until that entry loads, the end of the file before it
    /// doesn't count, so auto-advance moves on from the file the user chose,
    /// not from its neighbour (AC-PLAY-003.1); nor does a file asked for
    /// earlier that mpv loads meanwhile.
    pub fn start_loading(&mut self, entry: Option<i64>) {
        match (self.loading, self.requested) {
            (true, Some(previous)) => self.earlier.push(previous),
            (true, None) => {}
            (false, _) => self.earlier.clear(),
        }
        self.loading = true;
        self.requested = entry;
        self.play_on_load = true;
    }

    /// Whether a file was asked for and hasn't loaded or failed yet.
    pub fn is_loading(&self) -> bool {
        self.loading
    }

    /// Whose file it is when mpv reports `FileLoaded` now: call before
    /// [`PlaybackState::apply`] gets that event.
    pub fn load_kind(&self) -> LoadKind {
        if !self.loading {
            LoadKind::Own
        } else if self.is_requested(self.started) {
            LoadKind::Requested
        } else if self.started.is_some_and(|s| self.earlier.contains(&s)) {
            LoadKind::Superseded
        } else {
            LoadKind::Own
        }
    }

    fn is_requested(&self, entry: Option<i64>) -> bool {
        self.requested.is_none() || entry == self.requested
    }

    /// Commands to send once the file asked for has loaded: start it playing
    /// (REQ-PLAY-002). Sending them before would unpause the old file for a
    /// moment. Empty after the first call, for a file mpv opened itself, and
    /// when Play/Pause was pressed while the file loaded.
    pub fn take_load_commands(&mut self) -> Vec<Vec<String>> {
        if !self.loading && std::mem::take(&mut self.play_on_load) { vec![pause_command(false)] } else { Vec::new() }
    }

    /// Updates the state from an mpv event. Returns true when this event
    /// reached the end of the file: `eof` turned from false to true, which
    /// happens once per end (REQ-PLAY-003), and not while a new file is
    /// loading.
    pub fn apply(&mut self, e: &MpvEvent) -> bool {
        let was_eof = self.eof;
        match e {
            MpvEvent::TimePos(p) => self.position = *p,
            MpvEvent::Duration(d) => self.duration = *d,
            MpvEvent::Pause(p) => self.paused = *p,
            MpvEvent::EofReached(e) => self.eof = *e,
            MpvEvent::StartFile { entry } => self.started = Some(*entry),
            // A file asked for before the last one is still waited past.
            MpvEvent::FileLoaded => match self.load_kind() {
                // A file asked for before the last one is still waited past.
                LoadKind::Superseded => {}
                LoadKind::Requested => {
                    self.has_file = true;
                    self.played = true;
                    self.loading = false;
                }
                // mpv's own file replaced any file still asked for: the
                // wait is over, and mpv's file isn't unpaused.
                LoadKind::Own => {
                    self.has_file = true;
                    self.played = true;
                    self.loading = false;
                    self.requested = None;
                    self.earlier.clear();
                    self.play_on_load = false;
                }
            },
            // A replaced, stopped or failed file. With keep-open, reaching
            // the end does not end the file, so this is never a normal EOF.
            // mpv ends the old file before it loads the new one, so a load
            // asked for is still pending, unless this end is the file asked
            // for failing: then the load is over, and a file mpv opens next
            // counts as its own. A file asked for earlier failing doesn't end
            // the wait for the last one.
            MpvEvent::EndFile { error, entry } => {
                let failed = error.is_some() && self.is_requested(Some(*entry));
                let loading = self.loading && !failed;
                *self = PlaybackState {
                    paused: self.paused,
                    played: self.played,
                    loading,
                    requested: if loading { self.requested } else { None },
                    earlier: if loading { std::mem::take(&mut self.earlier) } else { Vec::new() },
                    play_on_load: self.play_on_load && !failed,
                    ..Default::default()
                };
            }
            MpvEvent::ClientMessage(_)
            | MpvEvent::VideoReconfig
            | MpvEvent::TracksChanged
            | MpvEvent::Volume(_)
            | MpvEvent::Mute(_)
            | MpvEvent::Log { .. }
            | MpvEvent::Shutdown => {}
        }
        !was_eof && self.eof && !self.loading
    }

    fn known_duration(&self) -> Option<f64> {
        self.duration.filter(|d| *d > 0.0)
    }

    pub fn seekable(&self) -> bool {
        self.has_file && self.known_duration().is_some()
    }

    /// "m:ss / m:ss", or "h:mm:ss / h:mm:ss" when the file is an hour or longer.
    pub fn time_text(&self) -> String {
        match (self.has_file, self.known_duration()) {
            (true, Some(d)) => {
                let long = d >= 3600.0;
                let pos = self.position.unwrap_or(0.0).clamp(0.0, d);
                format!("{} / {}", fmt_time(pos, long), fmt_time(d, long))
            }
            _ => "--:-- / --:--".to_string(),
        }
    }

    /// Commands for the Play/Pause button. At the end of a file (mpv stays
    /// paused there because of keep-open) Play restarts from the beginning.
    /// The press also cancels the play on load of a file still loading:
    /// the user's choice wins. With no file shown it does nothing, like the
    /// disabled button (REQ-UI-003), so the first file always starts playing.
    pub fn toggle_commands(&mut self) -> Vec<Vec<String>> {
        if !self.has_file {
            return Vec::new();
        }
        self.play_on_load = false;
        if self.eof {
            vec![vec!["seek".into(), "0".into(), "absolute+exact".into()], pause_command(false)]
        } else if self.paused {
            vec![pause_command(false)]
        } else {
            vec![pause_command(true)]
        }
    }
}

/// The file the playlist entry `entry` was, for the message when it fails
/// (AC-PLAY-008.1): a file Kinoteka asked for (`requests`, by entry), else
/// the file mpv had loaded (`playing`: the file playing before one asked
/// for, or one mpv opened itself), else the current file (a request whose
/// entry mpv didn't say).
pub fn ended_file<'a>(
    entry: i64,
    requests: &'a [(i64, PathBuf)],
    playing: Option<&'a Path>,
    current: Option<&'a Path>,
) -> Option<&'a Path> {
    let requested = requests.iter().find(|(id, _)| *id == entry).map(|(_, p)| p.as_path());
    requested.or(playing).or(current)
}

fn pause_command(pause: bool) -> Vec<String> {
    vec!["set".into(), "pause".into(), if pause { "yes" } else { "no" }.into()]
}

fn fmt_time(seconds: f64, long: bool) -> String {
    let t = seconds.floor() as u64;
    let (h, m, s) = (t / 3600, t / 60 % 60, t % 60);
    if long { format!("{h}:{m:02}:{s:02}") } else { format!("{}:{s:02}", t / 60) }
}

/// Absolute seek; keyframe seeks while dragging, exact on release.
pub fn seek_command(seconds: f64, exact: bool) -> Vec<String> {
    let mode = if exact { "absolute+exact" } else { "absolute+keyframes" };
    vec!["seek".into(), seconds.to_string(), mode.into()]
}

/// mpv's volume as the slider shows it: 0 to 100. mpv allows up to
/// `volume-max` (130 by default); a higher volume shows as 100
/// (AC-PLAY-007.1).
pub fn slider_volume(v: f64) -> f64 {
    v.clamp(0.0, 100.0)
}

/// Sets mpv's volume to `v`, clamped to 0–100 (AC-PLAY-007.1) and rounded to
/// a whole number: the slider has no step.
pub fn volume_command(v: f64) -> Vec<String> {
    vec!["set".into(), "volume".into(), slider_volume(v).round().to_string()]
}

/// mpv's `volume` as `get_property_string` returns it ("40.000000").
pub fn parse_volume(s: &str) -> Option<f64> {
    s.parse().ok().filter(|v: &f64| v.is_finite())
}

/// mpv's `mute` as `get_property_string` returns it ("yes" or "no").
pub fn parse_mute(s: &str) -> Option<bool> {
    match s {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    }
}

/// How often the position of a playing file is saved, so a crash loses at
/// most this much (AC-PLAY-004.2).
pub const SAVE_EVERY: Duration = Duration::from_secs(30);

/// Whether [`SAVE_EVERY`] has passed since the save at `last`.
pub fn due_for_save(last: Instant, now: Instant) -> bool {
    now.saturating_duration_since(last) >= SAVE_EVERY
}

/// The `loadfile` command for `path`, starting at `start` seconds when the
/// file has a saved position (REQ-PLAY-004), and with its saved contrast and
/// saved picture adjustments as per-file options, which mpv drops when the
/// file ends (AC-PLAY-009.6, AC-PLAY-010.1).
/// The path stays an `OsStr`: on
/// Linux a file name need not be text. `f64`'s `Display` always writes a dot,
/// whatever the locale.
pub fn loadfile_command(
    path: &OsStr,
    start: Option<f64>,
    contrast: Option<Contrast>,
    adjustments: &SavedAdjustments,
) -> Vec<OsString> {
    let mut cmd: Vec<OsString> = vec!["loadfile".into(), path.into(), "replace".into()];
    let options: Vec<String> = start
        .map(|s| format!("start={s}"))
        .into_iter()
        .chain(contrast.map(Contrast::loadfile_option))
        .chain(adjustments.loadfile_options())
        .collect();
    if !options.is_empty() {
        // mpv >= 0.38 takes the playlist index before the per-file options.
        cmd.push("-1".into());
        cmd.push(options.join(",").into());
    }
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mpv::MpvEvent;
    use std::time::{Duration, Instant};

    fn cmds(v: &[&[&str]]) -> Vec<Vec<String>> {
        v.iter().map(|c| c.iter().map(|s| s.to_string()).collect()).collect()
    }

    fn playing(position: f64, duration: f64) -> PlaybackState {
        let mut s = PlaybackState::default();
        s.apply(&MpvEvent::FileLoaded);
        s.apply(&MpvEvent::TimePos(Some(position)));
        s.apply(&MpvEvent::Duration(Some(duration)));
        s
    }

    #[test]
    fn idle_state() {
        let s = PlaybackState::default();
        assert!(!s.seekable());
        assert_eq!(s.time_text(), "--:-- / --:--");
    }

    #[test]
    fn time_text_formats() {
        assert_eq!(playing(5.4, 125.0).time_text(), "0:05 / 2:05");
        assert_eq!(playing(3725.0, 7200.0).time_text(), "1:02:05 / 2:00:00");
    }

    #[test]
    fn unknown_duration_not_seekable() {
        let mut s = PlaybackState::default();
        s.apply(&MpvEvent::FileLoaded);
        assert!(s.has_file);
        assert!(!s.seekable());
        s.apply(&MpvEvent::Duration(Some(0.0)));
        assert!(!s.seekable());
        assert!(playing(0.0, 10.0).seekable());
    }

    #[test]
    fn toggle_commands_plain() {
        let mut s = playing(1.0, 10.0);
        s.apply(&MpvEvent::Pause(false));
        assert_eq!(s.toggle_commands(), cmds(&[&["set", "pause", "yes"]]));
        s.apply(&MpvEvent::Pause(true));
        assert_eq!(s.toggle_commands(), cmds(&[&["set", "pause", "no"]]));
    }

    /// Space from mpv's key binding on Windows with no file loaded does
    /// nothing (REQ-UI-003): no `pause` change carries over to the next file.
    #[test]
    fn ac_ui_003_1_toggle_without_file_does_nothing() {
        let mut s = PlaybackState { play_on_load: true, ..Default::default() };
        assert!(s.toggle_commands().is_empty());
        assert!(s.play_on_load);
    }

    #[test]
    fn toggle_commands_at_eof_restarts() {
        let mut s = playing(10.0, 10.0);
        s.apply(&MpvEvent::Pause(true));
        s.apply(&MpvEvent::EofReached(true));
        assert_eq!(s.toggle_commands(), cmds(&[&["seek", "0", "absolute+exact"], &["set", "pause", "no"]]));
    }

    #[test]
    fn seek_command_modes() {
        assert_eq!(seek_command(12.5, false), ["seek", "12.5", "absolute+keyframes"]);
        assert_eq!(seek_command(12.5, true), ["seek", "12.5", "absolute+exact"]);
    }

    /// A file that fails to load leaves the welcome screen (AC-UI-009.4).
    #[test]
    fn ac_ui_009_4_failed_open_keeps_welcome() {
        let mut s = PlaybackState::default();
        s.start_loading(Some(1));
        s.apply(&MpvEvent::StartFile { entry: 1 });
        s.apply(&MpvEvent::EndFile { error: Some("unrecognized file format".into()), entry: 1 });
        assert!(!s.played);
    }

    /// The first file that loads ends the welcome screen for good, also when
    /// a later file fails or is closed (AC-UI-009.5).
    #[test]
    fn ac_ui_009_5_first_load_ends_welcome_for_good() {
        let mut s = PlaybackState::default();
        assert!(!s.played);
        s.start_loading(Some(1));
        s.apply(&MpvEvent::StartFile { entry: 1 });
        s.apply(&MpvEvent::FileLoaded);
        assert!(s.played);
        s.start_loading(Some(2));
        s.apply(&MpvEvent::StartFile { entry: 2 });
        s.apply(&MpvEvent::EndFile { error: None, entry: 1 });
        s.apply(&MpvEvent::EndFile { error: Some("unrecognized file format".into()), entry: 2 });
        assert!(s.played);
    }

    /// A file asked for before the last one, loaded on the way, is not the
    /// first file loaded (LoadKind::Superseded).
    #[test]
    fn superseded_load_does_not_end_welcome() {
        let mut s = PlaybackState::default();
        s.start_loading(Some(1));
        s.start_loading(Some(2));
        s.apply(&MpvEvent::StartFile { entry: 1 });
        s.apply(&MpvEvent::FileLoaded);
        assert!(!s.played);
    }

    #[test]
    fn file_loaded_sets_has_file() {
        let mut s = PlaybackState::default();
        s.apply(&MpvEvent::FileLoaded);
        assert!(s.has_file);
    }

    #[test]
    fn video_reconfig_keeps_state() {
        let mut s = playing(10.0, 100.0);
        let before = s.clone();
        s.apply(&MpvEvent::VideoReconfig);
        assert_eq!(s, before);
    }

    #[test]
    fn tracks_changed_changes_nothing() {
        let mut s = playing(9.9, 10.0);
        let before = s.clone();
        assert!(!s.apply(&MpvEvent::TracksChanged));
        assert_eq!(s, before);
    }

    #[test]
    fn advances_when_eof_turns_true() {
        let mut s = playing(9.9, 10.0);
        assert!(s.apply(&MpvEvent::EofReached(true)));
    }

    #[test]
    fn advances_once_per_end() {
        let mut s = playing(9.9, 10.0);
        assert!(s.apply(&MpvEvent::EofReached(true)));
        assert!(!s.apply(&MpvEvent::EofReached(true)));
    }

    #[test]
    fn eof_false_does_not_advance() {
        let mut s = playing(1.0, 10.0);
        assert!(!s.apply(&MpvEvent::EofReached(false)));
        assert!(!s.apply(&MpvEvent::TimePos(Some(2.0))));
    }

    #[test]
    fn new_file_resets_eof() {
        let mut s = playing(9.9, 10.0);
        assert!(s.apply(&MpvEvent::EofReached(true)));
        s.apply(&MpvEvent::EndFile { error: None, entry: 1 });
        s.apply(&MpvEvent::FileLoaded);
        assert!(s.apply(&MpvEvent::EofReached(true)));
    }

    #[test]
    fn end_while_loading_is_ignored() {
        // The old file's end, queued before the new file was asked for.
        let mut s = playing(9.9, 10.0);
        s.start_loading(None);
        assert!(!s.apply(&MpvEvent::EofReached(true)));
    }

    #[test]
    fn loading_lasts_past_the_old_files_end() {
        let mut s = playing(9.9, 10.0);
        s.start_loading(None);
        s.apply(&MpvEvent::EndFile { error: None, entry: 1 });
        assert!(!s.apply(&MpvEvent::EofReached(true)));
    }

    #[test]
    fn loaded_file_can_end() {
        let mut s = playing(9.9, 10.0);
        s.start_loading(None);
        s.apply(&MpvEvent::EofReached(true));
        s.apply(&MpvEvent::EndFile { error: None, entry: 1 });
        s.apply(&MpvEvent::FileLoaded);
        assert!(s.apply(&MpvEvent::EofReached(true)));
    }

    #[test]
    fn a_file_asked_for_plays_once_loaded() {
        let mut s = playing(9.9, 10.0);
        s.apply(&MpvEvent::Pause(true));
        s.start_loading(None);
        assert!(s.is_loading());
        s.apply(&MpvEvent::EndFile { error: None, entry: 1 });
        s.apply(&MpvEvent::FileLoaded);
        assert!(!s.is_loading());
        assert_eq!(s.take_load_commands(), cmds(&[&["set", "pause", "no"]]));
        assert_eq!(s.take_load_commands(), cmds(&[]));
    }

    #[test]
    fn play_pause_while_loading_wins() {
        let mut s = playing(1.0, 10.0);
        s.start_loading(None);
        s.toggle_commands();
        s.apply(&MpvEvent::FileLoaded);
        assert_eq!(s.take_load_commands(), cmds(&[]));
    }

    #[test]
    fn a_file_mpv_loads_itself_is_not_unpaused() {
        let mut s = PlaybackState::default();
        s.apply(&MpvEvent::FileLoaded);
        assert_eq!(s.take_load_commands(), cmds(&[]));
    }

    #[test]
    fn loadfile_without_a_position() {
        let p = std::ffi::OsStr::new("/v/a.mkv");
        assert_eq!(loadfile_command(p, None, None, &SavedAdjustments::default()), ["loadfile", "/v/a.mkv", "replace"]);
    }

    #[test]
    fn loadfile_with_a_position() {
        let p = std::ffi::OsStr::new("/v/a.mkv");
        assert_eq!(
            loadfile_command(p, Some(1164.2), None, &SavedAdjustments::default()),
            ["loadfile", "/v/a.mkv", "replace", "-1", "start=1164.2"]
        );
    }

    #[test]
    fn ac_play_009_6_loadfile_with_contrast() {
        let p = std::ffi::OsStr::new("/v/a.mkv");
        assert_eq!(
            loadfile_command(p, None, Some(Contrast::Infinite), &SavedAdjustments::default()),
            ["loadfile", "/v/a.mkv", "replace", "-1", "target-contrast=inf"]
        );
        assert_eq!(
            loadfile_command(p, Some(12.5), Some(Contrast::Auto), &SavedAdjustments::default()),
            ["loadfile", "/v/a.mkv", "replace", "-1", "start=12.5,target-contrast=auto"]
        );
    }

    #[test]
    fn ac_play_010_1_loadfile_with_saved_adjustments() {
        let p = std::ffi::OsStr::new("/v/a.mkv");
        let adj = SavedAdjustments { brightness: Some(20.0), contrast: Some(-10.0), gamma: None };
        assert_eq!(
            loadfile_command(p, None, None, &adj),
            ["loadfile", "/v/a.mkv", "replace", "-1", "brightness=20,contrast=-10"]
        );
        // The anti-goal: nothing saved, no options at all.
        assert_eq!(loadfile_command(p, None, None, &SavedAdjustments::default()), ["loadfile", "/v/a.mkv", "replace"]);
        assert_eq!(
            loadfile_command(p, Some(12.5), Some(Contrast::Auto), &adj),
            ["loadfile", "/v/a.mkv", "replace", "-1", "start=12.5,target-contrast=auto,brightness=20,contrast=-10"]
        );
    }

    #[test]
    fn due_after_30s() {
        let t = Instant::now();
        assert!(due_for_save(t, t + SAVE_EVERY));
        assert!(due_for_save(t, t + Duration::from_secs(45)));
    }

    #[test]
    fn not_due_before_30s() {
        let t = Instant::now();
        assert!(!due_for_save(t, t));
        assert!(!due_for_save(t, t + Duration::from_millis(29_999)));
    }

    #[test]
    fn a_failed_load_ends_loading() {
        let mut s = playing(9.9, 10.0);
        s.start_loading(None);
        s.apply(&MpvEvent::EndFile { error: None, entry: 1 });
        s.apply(&MpvEvent::EndFile { error: Some("unrecognized file format".into()), entry: 2 });
        assert!(!s.is_loading());
        // A file mpv opens next is not unpaused for the failed request.
        s.apply(&MpvEvent::FileLoaded);
        assert_eq!(s.take_load_commands(), cmds(&[]));
    }

    #[test]
    fn slider_value_is_clamped() {
        assert_eq!(slider_volume(130.0), 100.0);
        assert_eq!(slider_volume(-5.0), 0.0);
        assert_eq!(slider_volume(42.5), 42.5);
    }

    #[test]
    fn volume_command_clamps() {
        assert_eq!(volume_command(40.0), ["set", "volume", "40"]);
        assert_eq!(volume_command(150.0), ["set", "volume", "100"]);
        assert_eq!(volume_command(-1.0), ["set", "volume", "0"]);
    }

    /// The volume slider has no step (it would draw tick marks), so the
    /// volume is rounded here.
    #[test]
    fn volume_command_rounds_to_whole_numbers() {
        assert_eq!(volume_command(40.4), ["set", "volume", "40"]);
        assert_eq!(volume_command(40.6), ["set", "volume", "41"]);
        assert_eq!(volume_command(99.7), ["set", "volume", "100"]);
    }

    #[test]
    fn volume_property_is_parsed() {
        assert_eq!(parse_volume("40.000000"), Some(40.0));
        assert_eq!(parse_volume("130.000000"), Some(130.0));
        assert_eq!(parse_volume(""), None);
        assert_eq!(parse_volume("nan"), None);
    }

    #[test]
    fn mute_property_is_parsed() {
        assert_eq!(parse_mute("yes"), Some(true));
        assert_eq!(parse_mute("no"), Some(false));
        assert_eq!(parse_mute(""), None);
    }

    #[test]
    fn volume_events_keep_state() {
        let mut s = playing(10.0, 100.0);
        let before = s.clone();
        assert!(!s.apply(&MpvEvent::Volume(40.0)));
        assert!(!s.apply(&MpvEvent::Mute(true)));
        assert_eq!(s, before);
    }

    #[test]
    fn end_file_error_resets_state() {
        let mut s = playing(10.0, 100.0);
        s.apply(&MpvEvent::EndFile { error: Some("unrecognized file format".into()), entry: 2 });
        assert!(!s.has_file);
        assert_eq!(s.position, None);
        assert_eq!(s.duration, None);
        assert_eq!(s.time_text(), "--:-- / --:--");
    }

    /// A (playing) → B asked for (entry 2) → C asked for (entry 3) before
    /// B's load was handled.
    fn two_quick_requests() -> PlaybackState {
        let mut s = playing(500.0, 2400.0);
        s.start_loading(Some(2));
        s.start_loading(Some(3));
        s.apply(&MpvEvent::EndFile { error: None, entry: 1 });
        s.apply(&MpvEvent::StartFile { entry: 2 });
        s
    }

    #[test]
    fn a_superseded_file_loading_is_not_the_one_asked_for() {
        let mut s = two_quick_requests();
        assert_eq!(s.load_kind(), LoadKind::Superseded);
        s.apply(&MpvEvent::FileLoaded);
        assert!(s.is_loading());
        assert!(!s.has_file);
        assert_eq!(s.take_load_commands(), cmds(&[]), "B is not unpaused");
    }

    #[test]
    fn the_last_request_loads_after_a_superseded_one() {
        let mut s = two_quick_requests();
        s.apply(&MpvEvent::FileLoaded);
        s.apply(&MpvEvent::TimePos(Some(0.5)));
        // B's end when C replaces it: still waiting, and B never "ended".
        assert!(!s.apply(&MpvEvent::EofReached(true)));
        s.apply(&MpvEvent::EndFile { error: None, entry: 2 });
        assert!(s.is_loading());
        s.apply(&MpvEvent::StartFile { entry: 3 });
        assert_eq!(s.load_kind(), LoadKind::Requested);
        s.apply(&MpvEvent::FileLoaded);
        assert!(!s.is_loading());
        assert!(s.has_file);
        assert_eq!(s.take_load_commands(), cmds(&[&["set", "pause", "no"]]));
    }

    #[test]
    fn a_superseded_file_failing_keeps_waiting() {
        let mut s = two_quick_requests();
        s.apply(&MpvEvent::EndFile { error: Some("loading failed".into()), entry: 2 });
        assert!(s.is_loading());
        s.apply(&MpvEvent::StartFile { entry: 3 });
        s.apply(&MpvEvent::FileLoaded);
        assert_eq!(s.take_load_commands(), cmds(&[&["set", "pause", "no"]]));
    }

    #[test]
    fn the_last_request_failing_ends_loading() {
        let mut s = two_quick_requests();
        s.apply(&MpvEvent::EndFile { error: Some("loading failed".into()), entry: 3 });
        assert!(!s.is_loading());
        assert_eq!(s.load_kind(), LoadKind::Own);
    }

    #[test]
    fn a_file_loading_with_nothing_asked_for_is_mpvs_own() {
        let mut s = PlaybackState::default();
        s.apply(&MpvEvent::StartFile { entry: 7 });
        assert_eq!(s.load_kind(), LoadKind::Own);
    }

    #[test]
    fn a_file_mpv_opens_while_one_loads_is_its_own() {
        // Next asks for entry 3; a file dropped on mpv's window replaces it.
        let mut s = playing(500.0, 2400.0);
        s.start_loading(Some(3));
        s.apply(&MpvEvent::EndFile { error: None, entry: 1 });
        s.apply(&MpvEvent::StartFile { entry: 3 });
        s.apply(&MpvEvent::EndFile { error: None, entry: 3 });
        s.apply(&MpvEvent::StartFile { entry: 4 });
        assert_eq!(s.load_kind(), LoadKind::Own);
        s.apply(&MpvEvent::FileLoaded);
        assert!(!s.is_loading());
        assert!(s.has_file);
        assert_eq!(s.take_load_commands(), cmds(&[]), "mpv's own file is not unpaused");
        s.apply(&MpvEvent::Duration(Some(10.0)));
        assert!(s.seekable());
        assert!(s.apply(&MpvEvent::EofReached(true)), "it can end, so auto-advance works");
    }

    #[test]
    fn earlier_requests_are_forgotten_once_a_load_is_over() {
        let mut s = two_quick_requests();
        s.apply(&MpvEvent::EndFile { error: Some("loading failed".into()), entry: 3 });
        // A new wait starts afresh: entry 2 is no longer one asked for.
        s.start_loading(Some(5));
        s.apply(&MpvEvent::StartFile { entry: 2 });
        assert_eq!(s.load_kind(), LoadKind::Own);
    }

    fn requests() -> Vec<(i64, PathBuf)> {
        vec![(2, PathBuf::from("/v/b.mkv")), (3, PathBuf::from("/v/c.mkv"))]
    }

    #[test]
    fn ac_play_008_1_a_failed_request_is_named_after_its_file() {
        let (playing, current) = (Path::new("/v/a.mkv"), Path::new("/v/c.mkv"));
        let r = requests();
        assert_eq!(ended_file(2, &r, Some(playing), Some(current)), Some(Path::new("/v/b.mkv")));
        assert_eq!(ended_file(3, &r, None, Some(current)), Some(Path::new("/v/c.mkv")));
    }

    #[test]
    fn ac_play_008_1_the_playing_file_failing_is_named_after_it() {
        // A fails with a read error while B is asked for.
        let r = requests();
        let named = ended_file(1, &r, Some(Path::new("/v/a.mkv")), Some(Path::new("/v/c.mkv")));
        assert_eq!(named, Some(Path::new("/v/a.mkv")));
    }

    #[test]
    fn a_request_without_an_entry_is_named_after_the_current_file() {
        assert_eq!(ended_file(7, &[], None, Some(Path::new("/v/c.mkv"))), Some(Path::new("/v/c.mkv")));
    }

    #[test]
    fn without_an_entry_any_file_that_loads_is_the_one_asked_for() {
        let mut s = playing(1.0, 10.0);
        s.start_loading(None);
        s.apply(&MpvEvent::StartFile { entry: 9 });
        assert_eq!(s.load_kind(), LoadKind::Requested);
    }
}
