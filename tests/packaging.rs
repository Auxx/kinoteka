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

fn manifest() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/packaging/windows/AppxManifest.xml")).unwrap()
}

/// The value of the first `name="…"` attribute in `xml` after `after`.
fn attr(xml: &str, after: &str, name: &str) -> String {
    let rest = &xml[xml.find(after).unwrap_or_else(|| panic!("{after} missing"))..];
    let key = format!(" {name}=\"");
    let start = rest.find(&key).unwrap_or_else(|| panic!("{name} missing after {after}")) + key.len();
    rest[start..start + rest[start..].find('"').unwrap()].to_owned()
}

/// The `<uap:FileType>.ext</uap:FileType>` entries of the MSIX manifest.
fn msix_extensions() -> Vec<String> {
    manifest()
        .split("<uap:FileType>")
        .skip(1)
        .map(|s| s[..s.find("</uap:FileType>").unwrap()].trim().trim_start_matches('.').to_owned())
        .collect()
}

#[test]
fn ac_pkg_001_4_msix_registers_every_video_extension() {
    let mut msix = msix_extensions();
    msix.sort();
    let mut code: Vec<String> = VIDEO_EXTENSIONS.iter().map(|e| (*e).to_owned()).collect();
    code.sort();
    assert_eq!(msix, code, "AppxManifest.xml's FileTypeAssociation must list folder::VIDEO_EXTENSIONS");
}

#[test]
fn ac_pkg_003_1_msix_version_is_cargo_version_dot_zero() {
    let version = attr(&manifest(), "<Identity", "Version");
    assert_eq!(version, format!("{}.0", env!("CARGO_PKG_VERSION")));
}

#[test]
fn ac_pkg_003_2_msix_identity_is_the_reservation() {
    let m = manifest();
    assert_eq!(attr(&m, "<Identity", "Name"), "62205hexmode.org.Kinoteka");
    assert_eq!(attr(&m, "<Identity", "Publisher"), "CN=A139D0AB-B22F-434F-A983-4845D29D550E");
    assert_eq!(attr(&m, "<Identity", "ProcessorArchitecture"), "x64");
    assert!(m.contains("<DisplayName>Kinoteka</DisplayName>"));
    assert!(m.contains("<PublisherDisplayName>hexmode.org</PublisherDisplayName>"));
}

#[test]
fn ac_pkg_003_4_msix_keeps_write_virtualisation() {
    // The Store refused the restricted capability (D-4.4).
    let m = manifest();
    assert!(!m.contains("unvirtualizedResources"));
    assert!(!m.contains("FileSystemWriteVirtualization"));
}

/// The MIME types shared-mime-info gives each extension of the folder list;
/// `.avi`'s current name first, then its older alias.
const MIME: &[(&str, &[&str])] = &[
    ("mkv", &["video/x-matroska"]),
    ("mp4", &["video/mp4"]),
    ("m4v", &["video/x-m4v"]),
    ("webm", &["video/webm"]),
    ("avi", &["video/vnd.avi", "video/x-msvideo"]),
    ("mov", &["video/quicktime"]),
    ("wmv", &["video/x-ms-wmv"]),
    ("ts", &["video/mp2t"]),
    ("m2ts", &["video/mp2t"]),
    ("mts", &["video/mp2t"]),
    ("mpg", &["video/mpeg"]),
    ("mpeg", &["video/mpeg"]),
    ("ogv", &["video/ogg"]),
    ("flv", &["video/x-flv"]),
];

#[test]
fn ac_pkg_001_4_desktop_file_lists_every_video_extensions_mime_types() {
    let desktop =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/packaging/linux/org.hexmode.Kinoteka.desktop"))
            .unwrap();
    let listed: Vec<&str> = desktop
        .lines()
        .find_map(|l| l.strip_prefix("MimeType="))
        .expect("the desktop file has a MimeType line")
        .split(';')
        .filter(|m| !m.is_empty())
        .collect();
    let exts: Vec<&str> = MIME.iter().map(|(e, _)| *e).collect();
    assert_eq!(exts, VIDEO_EXTENSIONS, "MIME must follow folder::VIDEO_EXTENSIONS");
    for (ext, types) in MIME {
        for t in *types {
            assert!(listed.contains(t), ".{ext}: {t} missing from MimeType");
        }
    }
    // The desktop passes the chosen file as the argument (REQ-UI-005).
    assert!(desktop.lines().any(|l| l.starts_with("Exec=") && l.contains("%f")));
}

const FLATPAK: &str = include_str!("../packaging/flatpak/org.hexmode.Kinoteka.yml");

#[test]
fn ac_pkg_001_7_linux_ffmpeg_builds_with_gnutls() {
    let script = include_str!("../scripts/build-linux-deps.sh");
    assert!(FLATPAK.contains("- --enable-gnutls"));
    assert!(script.contains("--enable-gnutls") && script.contains("libgnutls28-dev"));
}

#[test]
fn ac_pkg_005_2_flatpak_has_network() {
    let finish = FLATPAK.split("finish-args:").nth(1).unwrap().split("\n\n").next().unwrap();
    assert!(finish.contains("- --share=network"), "{finish}");
}

#[test]
fn ac_pkg_005_2_flatpak_reads_kdeglobals() {
    let finish = FLATPAK.split("finish-args:").nth(1).unwrap().split("\n\n").next().unwrap();
    assert!(finish.contains("- --filesystem=xdg-config/kdeglobals:ro"), "{finish}");
    assert_eq!(finish.matches("--filesystem=").count(), 2, "{finish}");
}
