//! Playback state mirrored from mpv, and the commands the controls send.

use crate::mpv::MpvEvent;
use crate::mpv::config::{MSG_EXIT_FS, MSG_TOGGLE_FS};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlaybackState {
    pub position: Option<f64>,
    pub duration: Option<f64>,
    pub paused: bool,
    pub eof: bool,
    pub has_file: bool,
    /// A file was asked for and hasn't loaded yet: events until then may
    /// still be the old file's.
    loading: bool,
}

impl PlaybackState {
    /// Call when a file is asked for. Until it loads, the end of the file
    /// before it doesn't count, so auto-advance moves on from the file the
    /// user chose, not from its neighbour (AC-PLAY-003.1).
    pub fn start_loading(&mut self) {
        self.loading = true;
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
            MpvEvent::FileLoaded => {
                self.has_file = true;
                self.loading = false;
            }
            // A replaced, stopped or failed file. With keep-open, reaching
            // the end does not end the file, so this is never a normal EOF.
            // mpv ends the old file before it loads the new one, so a load
            // asked for is still pending.
            MpvEvent::EndFile { .. } => {
                let (paused, loading) = (self.paused, self.loading);
                *self = PlaybackState { paused, loading, ..Default::default() };
            }
            MpvEvent::ClientMessage(_) | MpvEvent::VideoReconfig | MpvEvent::Log { .. } | MpvEvent::Shutdown => {}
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
    pub fn toggle_commands(&self) -> Vec<Vec<String>> {
        let set = |v: &str| vec!["set".to_string(), "pause".to_string(), v.to_string()];
        if self.eof {
            vec![vec!["seek".into(), "0".into(), "absolute+exact".into()], set("no")]
        } else if self.paused {
            vec![set("no")]
        } else {
            vec![set("yes")]
        }
    }
}

fn fmt_time(seconds: f64, long: bool) -> String {
    let t = seconds.floor() as u64;
    let (h, m, s) = (t / 3600, t / 60 % 60, t % 60);
    if long { format!("{h}:{m:02}:{s:02}") } else { format!("{}:{s:02}", t / 60) }
}

/// What a client message from mpv's key bindings asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsRequest {
    Toggle,
    Exit,
}

/// Maps a `script-message` sent by our mpv key bindings to a request.
pub fn fs_request(args: &[String]) -> Option<FsRequest> {
    match args.first().map(String::as_str) {
        Some(MSG_TOGGLE_FS) => Some(FsRequest::Toggle),
        Some(MSG_EXIT_FS) => Some(FsRequest::Exit),
        _ => None,
    }
}

/// Absolute seek; keyframe seeks while dragging, exact on release.
pub fn seek_command(seconds: f64, exact: bool) -> Vec<String> {
    let mode = if exact { "absolute+exact" } else { "absolute+keyframes" };
    vec!["seek".into(), seconds.to_string(), mode.into()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mpv::MpvEvent;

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
    fn fullscreen_message_mapping() {
        let args = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(fs_request(&args(&["kinoteka-toggle-fullscreen"])), Some(FsRequest::Toggle));
        assert_eq!(fs_request(&args(&["kinoteka-exit-fullscreen"])), Some(FsRequest::Exit));
        assert_eq!(fs_request(&args(&["osc-visibility", "auto"])), None);
        assert_eq!(fs_request(&[]), None);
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
        s.apply(&MpvEvent::EndFile { error: None });
        s.apply(&MpvEvent::FileLoaded);
        assert!(s.apply(&MpvEvent::EofReached(true)));
    }

    #[test]
    fn end_while_loading_is_ignored() {
        // The old file's end, queued before the new file was asked for.
        let mut s = playing(9.9, 10.0);
        s.start_loading();
        assert!(!s.apply(&MpvEvent::EofReached(true)));
    }

    #[test]
    fn loading_lasts_past_the_old_files_end() {
        let mut s = playing(9.9, 10.0);
        s.start_loading();
        s.apply(&MpvEvent::EndFile { error: None });
        assert!(!s.apply(&MpvEvent::EofReached(true)));
    }

    #[test]
    fn loaded_file_can_end() {
        let mut s = playing(9.9, 10.0);
        s.start_loading();
        s.apply(&MpvEvent::EofReached(true));
        s.apply(&MpvEvent::EndFile { error: None });
        s.apply(&MpvEvent::FileLoaded);
        assert!(s.apply(&MpvEvent::EofReached(true)));
    }

    #[test]
    fn end_file_error_resets_state() {
        let mut s = playing(10.0, 100.0);
        s.apply(&MpvEvent::EndFile { error: Some("unrecognized file format".into()) });
        assert!(!s.has_file);
        assert_eq!(s.position, None);
        assert_eq!(s.duration, None);
        assert_eq!(s.time_text(), "--:-- / --:--");
    }
}
