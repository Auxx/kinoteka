use kinoteka::mpv::Mpv;

#[test]
fn mpv_version_is_042() {
    let mpv = Mpv::new(&[("vo", "null"), ("ao", "null")]).expect("mpv init");
    let version = mpv.get_property_string("mpv-version").expect("mpv-version");
    assert!(version.starts_with("mpv v0.42"), "got {version}");
    mpv.shutdown();
}
