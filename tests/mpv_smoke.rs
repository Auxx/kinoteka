use kinoteka::mpv::Mpv;

/// The pinned mpv version in `third_party/linux-deps.toml` (`[mpv]`'s `version`).
fn pinned_linux_mpv() -> String {
    let pins = include_str!("../third_party/linux-deps.toml");
    let mut in_mpv = false;
    for line in pins.lines().map(str::trim) {
        if line.starts_with('[') {
            in_mpv = line == "[mpv]";
        } else if in_mpv && let Some(value) = line.strip_prefix("version = ") {
            return value.trim_matches('"').to_string();
        }
    }
    panic!("no [mpv] version in third_party/linux-deps.toml");
}

#[test]
fn pinned_linux_mpv_is_read() {
    assert!(pinned_linux_mpv().starts_with("0.4"), "got {}", pinned_linux_mpv());
}

#[test]
fn mpv_version_matches_platform() {
    let mpv = Mpv::new(&[("vo", "null"), ("ao", "null")]).expect("mpv init");
    let version = mpv.get_property_string("mpv-version").expect("mpv-version");
    // Windows uses the pinned shinchiro build. Linux uses the pinned prefix
    // when KINOTEKA_DEPS points at it, so a build that silently fell back to
    // the system libmpv fails here; otherwise the system libmpv.
    let expected = if cfg!(windows) {
        "mpv v0.42".to_string()
    } else if std::env::var_os("KINOTEKA_DEPS").is_some() {
        format!("mpv v{} ", pinned_linux_mpv())
    } else {
        "mpv v0.4".to_string()
    };
    assert!(format!("{version} ").starts_with(&expected), "expected {expected}, got {version}");
    mpv.shutdown();
}
