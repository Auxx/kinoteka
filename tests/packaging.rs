//! The packages' files agree with the code they package (REQ-PKG-001).

use kinoteka::folder::VIDEO_EXTENSIONS;

/// The extensions the NSIS installer registers "Open with" for: the
/// `!insertmacro ${_OP} <ext>` lines of its `VideoExtensions` macro.
fn nsis_extensions() -> Vec<String> {
    let nsi = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/packaging/windows/kinoteka.nsi")).unwrap();
    nsi.lines().filter_map(|l| l.trim().strip_prefix("!insertmacro ${_OP} ")).map(|ext| ext.trim().to_owned()).collect()
}

#[test]
fn ac_pkg_001_4_nsis_registers_every_video_extension() {
    let mut nsis = nsis_extensions();
    nsis.sort();
    let mut code: Vec<String> = VIDEO_EXTENSIONS.iter().map(|e| (*e).to_owned()).collect();
    code.sort();
    assert_eq!(nsis, code, "kinoteka.nsi's VideoExtensions must list folder::VIDEO_EXTENSIONS");
}
