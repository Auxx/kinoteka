//! mpv's own configuration folder has no effect on Kinoteka (AC-CONF-003.4).
//! Its own test binary: it changes environment variables, and one test runs.

use kinoteka::mpv::config::start_mpv;

#[test]
fn ac_conf_003_4_mpv_folder_is_not_read() {
    let t = tempfile::tempdir().unwrap();
    // mpv's own folder: `MPV_HOME` on every platform, `~/.config/mpv` on Linux.
    let mpv_home = t.path().join("mpv home");
    let xdg = t.path().join("xdg");
    for dir in [mpv_home.clone(), xdg.join("mpv")] {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mpv.conf"), "volume=11\n").unwrap();
    }
    // SAFETY: this binary runs this one test, on one thread, before mpv starts.
    unsafe {
        std::env::set_var("MPV_HOME", &mpv_home);
        std::env::set_var("XDG_CONFIG_HOME", &xdg);
    }
    let own = [("vo", "null"), ("ao", "null")];

    // The folder is real: mpv reads it when it looks for its own configuration.
    let plain = kinoteka::mpv::Mpv::new(&[("vo", "null"), ("ao", "null"), ("config", "yes")]).unwrap();
    assert_eq!(plain.get_property_string("volume").unwrap(), "11.000000");

    let copy = t.path().join("copy");
    std::fs::create_dir(&copy).unwrap();
    std::fs::write(copy.join("mpv.conf"), "").unwrap();
    for mpv_dir in [Some(copy.as_path()), None] {
        let mpv = start_mpv(&own, mpv_dir).unwrap();
        assert_eq!(mpv.get_property_string("volume").unwrap(), "100.000000", "{mpv_dir:?}");
    }
}
