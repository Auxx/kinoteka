use kinoteka::mpv::Mpv;

#[test]
fn mpv_version_matches_platform() {
    let mpv = Mpv::new(&[("vo", "null"), ("ao", "null")]).expect("mpv init");
    let version = mpv.get_property_string("mpv-version").expect("mpv-version");
    // Windows uses the pinned shinchiro build, Linux the system libmpv.
    let expected = if cfg!(windows) { "mpv v0.42" } else { "mpv v0.41" };
    assert!(version.starts_with(expected), "got {version}");
    mpv.shutdown();
}
