//! Which GPUs drive the displays, for the default `hwdec` (REQ-CONF-002).

/// The display GPUs found: all NVIDIA, or anything else (mixed, other
/// vendors, none found, or detection failed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gpu {
    Nvidia,
    Other,
}

/// Detects the display GPUs. Always `Other` on Windows.
pub fn detect() -> Gpu {
    #[cfg(target_os = "linux")]
    let gpu = detect_in(std::path::Path::new("/sys/class/drm"));
    #[cfg(not(target_os = "linux"))]
    let gpu = Gpu::Other;
    gpu
}

/// Reads `{drm}/card*/device/vendor` (cards only, not connectors such as
/// `card0-DP-1`): `Nvidia` when there is at least one card and every card's
/// vendor is NVIDIA (`0x10de`), else `Other`. Cards without a vendor file
/// (firmware framebuffers, not GPUs) are skipped.
#[cfg(target_os = "linux")]
pub fn detect_in(drm: &std::path::Path) -> Gpu {
    const NVIDIA: &str = "0x10de";
    let Ok(entries) = std::fs::read_dir(drm) else {
        return Gpu::Other;
    };
    let mut cards = 0;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(n) = name.to_str().and_then(|n| n.strip_prefix("card")) else {
            continue;
        };
        if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        match std::fs::read_to_string(entry.path().join("device").join("vendor")) {
            Ok(v) if v.trim().eq_ignore_ascii_case(NVIDIA) => cards += 1,
            // Not a PCI device: simpledrm or efifb, left over from boot.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            _ => return Gpu::Other,
        }
    }
    if cards > 0 { Gpu::Nvidia } else { Gpu::Other }
}

#[cfg(test)]
mod tests {
    #[cfg(windows)]
    #[test]
    fn windows_is_always_other() {
        assert_eq!(super::detect(), super::Gpu::Other);
    }

    #[cfg(target_os = "linux")]
    mod linux {
        use super::super::*;
        use std::fs;
        use std::path::Path;

        fn card(drm: &Path, name: &str, vendor: &str) {
            let dev = drm.join(name).join("device");
            fs::create_dir_all(&dev).unwrap();
            fs::write(dev.join("vendor"), vendor).unwrap();
        }

        #[test]
        fn one_nvidia_card_is_nvidia() {
            let t = tempfile::tempdir().unwrap();
            card(t.path(), "card0", "0x10de\n");
            assert_eq!(detect_in(t.path()), Gpu::Nvidia);
        }

        #[test]
        fn amd_is_other() {
            let t = tempfile::tempdir().unwrap();
            card(t.path(), "card0", "0x1002\n");
            assert_eq!(detect_in(t.path()), Gpu::Other);
        }

        #[test]
        fn nvidia_plus_intel_is_other() {
            let t = tempfile::tempdir().unwrap();
            card(t.path(), "card0", "0x10de\n");
            card(t.path(), "card1", "0x8086\n");
            assert_eq!(detect_in(t.path()), Gpu::Other);
        }

        #[test]
        fn ignores_connectors() {
            let t = tempfile::tempdir().unwrap();
            card(t.path(), "card0", "0x10de\n");
            fs::create_dir_all(t.path().join("card0-DP-1")).unwrap();
            assert_eq!(detect_in(t.path()), Gpu::Nvidia);
        }

        #[test]
        fn skips_cards_without_a_vendor() {
            // simpledrm or efifb, left over from boot, is not a PCI device.
            let t = tempfile::tempdir().unwrap();
            fs::create_dir_all(t.path().join("card0").join("device")).unwrap();
            card(t.path(), "card1", "0x10de\n");
            assert_eq!(detect_in(t.path()), Gpu::Nvidia);
        }

        #[test]
        fn only_cards_without_a_vendor_is_other() {
            let t = tempfile::tempdir().unwrap();
            fs::create_dir_all(t.path().join("card0").join("device")).unwrap();
            assert_eq!(detect_in(t.path()), Gpu::Other);
        }

        #[test]
        fn no_cards_is_other() {
            let t = tempfile::tempdir().unwrap();
            fs::create_dir_all(t.path().join("renderD128")).unwrap();
            assert_eq!(detect_in(t.path()), Gpu::Other);
        }

        #[test]
        fn missing_folder_is_other() {
            let t = tempfile::tempdir().unwrap();
            assert_eq!(detect_in(&t.path().join("nope")), Gpu::Other);
        }
    }
}
