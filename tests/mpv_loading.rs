//! Two files asked for in quick succession, with the real libmpv: only the
//! last one counts as loaded, so positions aren't recorded under the wrong
//! file (AC-PLAY-004.1).

use std::ffi::OsStr;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use kinoteka::mpv::config::start_mpv;
use kinoteka::mpv::{Mpv, MpvEvent};
use kinoteka::playback::{LoadKind, PlaybackState};

/// A generated file; mpv needs nothing on disk for it.
const CLIP: &str = "av://lavfi:testsrc=duration=30:size=64x64";

fn start() -> (tempfile::TempDir, Mpv, Receiver<MpvEvent>) {
    let t = tempfile::tempdir().unwrap();
    std::fs::write(t.path().join("mpv.conf"), "").unwrap();
    let mpv = start_mpv(&[("vo", "null"), ("ao", "null"), ("keep-open", "yes")], Some(t.path())).unwrap();
    let (tx, rx) = channel();
    mpv.start_events(&[], move |e| {
        let _ = tx.send(e);
    });
    (t, mpv, rx)
}

/// Asks mpv for `CLIP` and returns its playlist entry.
fn load(mpv: &Mpv) -> i64 {
    let args = [OsStr::new("loadfile"), OsStr::new(CLIP), OsStr::new("replace")];
    mpv.command_os_int(&args, "playlist_entry_id").unwrap().expect("loadfile returns the playlist entry")
}

/// The events up to and including the next `FileLoaded`.
fn until_loaded(events: &Receiver<MpvEvent>) -> Vec<MpvEvent> {
    let mut seen = Vec::new();
    loop {
        let e = events.recv_timeout(Duration::from_secs(10)).expect("file didn't load");
        let done = e == MpvEvent::FileLoaded;
        if let MpvEvent::EndFile { error: Some(err), .. } = &e {
            panic!("file failed: {err}");
        }
        seen.push(e);
        if done {
            return seen;
        }
    }
}

#[test]
fn ac_play_004_1_only_the_last_file_asked_for_counts() {
    let (_t, mpv, events) = start();
    let a = load(&mpv);
    let mut state = PlaybackState::default();
    state.start_loading(Some(a));
    for e in until_loaded(&events) {
        state.apply(&e);
    }
    assert!(!state.is_loading());

    // B loads before Kinoteka has handled any of its events; C is asked for
    // meanwhile, as with Next pressed twice quickly.
    let b = load(&mpv);
    let mut queued = until_loaded(&events);
    let c = load(&mpv);
    queued.extend(until_loaded(&events));
    assert!(a != b && b != c, "{a} {b} {c}");
    state.start_loading(Some(b));
    state.start_loading(Some(c));

    let mut kinds = Vec::new();
    for e in &queued {
        if *e == MpvEvent::FileLoaded {
            kinds.push(state.load_kind());
        }
        state.apply(e);
    }
    assert_eq!(kinds, [LoadKind::Superseded, LoadKind::Requested]);
    assert!(queued.contains(&MpvEvent::EndFile { error: None, entry: b }), "{queued:?}");
    assert!(!state.is_loading());
    mpv.shutdown();
}
