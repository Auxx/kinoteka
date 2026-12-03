use kinoteka::mpv::Mpv;

/// A `version` from `third_party/linux-deps.toml`, e.g. `pinned("mpv")`.
fn pinned(section: &str) -> String {
    let pins = include_str!("../third_party/linux-deps.toml");
    let header = format!("[{section}]");
    let mut inside = false;
    for line in pins.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == header;
        } else if inside && let Some(value) = line.strip_prefix("version = ") {
            return value.trim_matches('"').to_string();
        }
    }
    panic!("no {header} version in third_party/linux-deps.toml");
}

/// Whether this test binary was built against the KINOTEKA_DEPS prefix (read
/// at build time, as `build.rs` does: empty means unset).
fn built_with_prefix() -> bool {
    option_env!("KINOTEKA_DEPS").is_some_and(|p| !p.is_empty())
}

#[test]
fn pinned_versions_are_read() {
    assert!(pinned("mpv").starts_with("0.4"), "got {}", pinned("mpv"));
    assert!(!pinned("ffmpeg").is_empty());
}

#[test]
fn ac_pkg_006_3_mpv_version_matches_platform() {
    let mpv = Mpv::new(&[("vo", "null"), ("ao", "null")]).expect("mpv init");
    let version = mpv.get_property_string("mpv-version").expect("mpv-version");
    let ffmpeg = mpv.get_property_string("ffmpeg-version").expect("ffmpeg-version");
    mpv.shutdown();
    // Windows uses the pinned shinchiro build. Linux uses the pinned prefix
    // when built with KINOTEKA_DEPS, so a build that silently fell back to the
    // system libmpv or FFmpeg fails here; otherwise the system libmpv.
    if cfg!(windows) {
        assert!(version.starts_with("mpv v0.42"), "got {version}");
    } else if built_with_prefix() {
        let expected = format!("mpv v{}", pinned("mpv"));
        assert!(
            version == expected || version.starts_with(&format!("{expected} ")),
            "expected {expected}, got {version}"
        );
        let expected = pinned("ffmpeg");
        assert!(
            ffmpeg == expected || ffmpeg.starts_with(&format!("{expected}-")),
            "expected FFmpeg {expected}, got {ffmpeg}"
        );
    } else {
        assert!(version.starts_with("mpv v0.4"), "got {version}");
    }
}

/// Open URL plays `https` links in every package (AC-PKG-001.7): the FFmpeg
/// under test has a TLS library. On Windows this is the pinned libmpv.
#[test]
fn ac_pkg_001_7_ffmpeg_has_https() {
    let mpv = Mpv::new(&[("vo", "null"), ("ao", "null")]).expect("mpv init");
    let protocols = mpv.get_property_string("protocol-list").expect("protocol-list");
    mpv.shutdown();
    assert!(protocols.split(',').any(|p| p == "https"), "got {protocols}");
}
