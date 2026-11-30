//! A track chosen in one file doesn't carry over to the next (AC-PLAY-006.6),
//! with the real libmpv.

use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use kinoteka::mpv::config::start_mpv;
use kinoteka::mpv::{Mpv, MpvEvent};

/// A generated file with a video and an audio track; mpv needs nothing on
/// disk for it. The video keeps it playing with the audio off.
const CLIP: &str = "av://lavfi:testsrc=duration=30:size=64x64[out0];sine=frequency=440:duration=30[out1]";

fn start(conf: &str) -> (tempfile::TempDir, Mpv, Receiver<MpvEvent>) {
    let t = tempfile::tempdir().unwrap();
    std::fs::write(t.path().join("mpv.conf"), conf).unwrap();
    let mpv = start_mpv(&[("vo", "null"), ("ao", "null")], Some(t.path())).unwrap();
    let (tx, rx) = channel();
    mpv.start_events(&[], move |e| {
        let _ = tx.send(e);
    });
    (t, mpv, rx)
}

fn load_and_wait(mpv: &Mpv, events: &Receiver<MpvEvent>) {
    mpv.command(&["loadfile", CLIP]).unwrap();
    loop {
        match events.recv_timeout(Duration::from_secs(10)).expect("file didn't load") {
            MpvEvent::FileLoaded => return,
            MpvEvent::EndFile { error: Some(e), .. } => panic!("file failed: {e}"),
            _ => {}
        }
    }
}

#[test]
fn ac_play_006_6_choice_does_not_carry_over() {
    let (_t, mpv, events) = start("");
    load_and_wait(&mpv, &events);
    assert_ne!(mpv.get_property_string("aid").unwrap(), "no", "mpv picks the audio track");
    mpv.command(&["set", "aid", "no"]).unwrap();
    assert_eq!(mpv.get_property_string("aid").unwrap(), "no");

    load_and_wait(&mpv, &events);
    assert_ne!(mpv.get_property_string("aid").unwrap(), "no", "the next file starts with mpv's pick");
    mpv.shutdown();
}

#[test]
fn user_reset_on_next_file_is_kept() {
    let (_t, mpv, _events) = start("reset-on-next-file=pause\n");
    let list = mpv.get_property_string("reset-on-next-file").unwrap();
    let entries: Vec<&str> = list.split(',').collect();
    for name in ["pause", "aid", "sid"] {
        assert!(entries.contains(&name), "{name} in {list}");
    }
    mpv.shutdown();
}
