//! The `mpv.conf` Kinoteka creates when there is none (REQ-CONF-002).

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;

use super::gpu::Gpu;

/// The configuration file's name in the configuration folder.
pub const MPV_CONF: &str = "mpv.conf";

/// The `hwdec` for a new file: `nvdec` on Linux when every display GPU is
/// NVIDIA, else `auto-safe` (always on Windows).
pub fn default_hwdec(gpu: Gpu) -> &'static str {
    match gpu {
        Gpu::Nvidia if cfg!(target_os = "linux") => "nvdec",
        _ => "auto-safe",
    }
}

/// The default file's text, with a final newline.
pub fn default_mpv_conf(hwdec: &str) -> String {
    format!(
        "# Kinoteka's mpv configuration. Kinoteka created this file once and never
# changes it: it is yours to edit. Options that Kinoteka sets itself are
# ignored; see https://github.com/Auxx/kinoteka#mpvconf for the list.
# Changes take effect the next time Kinoteka starts.

profile=high-quality
hwdec={hwdec}
video-sync=display-resample
interpolation=yes
tscale=oversample
"
    )
}

/// Creates `config_dir` and `mpv.conf` in it with the default text, unless
/// the file already exists: then nothing is written (AC-CONF-002.3). `gpu`
/// is only called when the file is created. `Ok(true)` when it was created.
pub fn ensure_mpv_conf(config_dir: &Path, gpu: impl FnOnce() -> Gpu) -> io::Result<bool> {
    let path = config_dir.join(MPV_CONF);
    if path.exists() {
        return Ok(false);
    }
    std::fs::create_dir_all(config_dir)?;
    // `create_new`: two instances starting at once can't both write it.
    let mut file = match OpenOptions::new().write(true).create_new(true).open(&path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => return Ok(false),
        Err(e) => return Err(e),
    };
    let text = default_mpv_conf(default_hwdec(gpu()));
    if let Err(e) = file.write_all(text.as_bytes()) {
        // Don't leave a half-written file that later starts would keep.
        drop(file);
        let _ = std::fs::remove_file(&path);
        return Err(e);
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const NVDEC_TEXT: &str = "\
# Kinoteka's mpv configuration. Kinoteka created this file once and never
# changes it: it is yours to edit. Options that Kinoteka sets itself are
# ignored; see https://github.com/Auxx/kinoteka#mpvconf for the list.
# Changes take effect the next time Kinoteka starts.

profile=high-quality
hwdec=nvdec
video-sync=display-resample
interpolation=yes
tscale=oversample
";

    #[test]
    fn ac_conf_002_2_default_text() {
        assert_eq!(default_mpv_conf("nvdec"), NVDEC_TEXT);
    }

    #[test]
    fn hwdec_on_nvidia() {
        let want = if cfg!(target_os = "linux") { "nvdec" } else { "auto-safe" };
        assert_eq!(default_hwdec(Gpu::Nvidia), want);
    }

    #[test]
    fn hwdec_otherwise() {
        assert_eq!(default_hwdec(Gpu::Other), "auto-safe");
    }

    #[test]
    fn creates_the_folder_and_the_file() {
        let t = tempfile::tempdir().unwrap();
        let dir = t.path().join("a").join("Kinoteka");
        assert!(ensure_mpv_conf(&dir, || Gpu::Other).unwrap());
        let text = fs::read_to_string(dir.join(MPV_CONF)).unwrap();
        assert_eq!(text, default_mpv_conf("auto-safe"));
    }

    #[test]
    fn ac_conf_002_3_leaves_an_existing_file_alone() {
        let t = tempfile::tempdir().unwrap();
        fs::write(t.path().join(MPV_CONF), "").unwrap();
        let created = ensure_mpv_conf(t.path(), || panic!("GPU detected for an existing file")).unwrap();
        assert!(!created);
        assert_eq!(fs::read_to_string(t.path().join(MPV_CONF)).unwrap(), "");
    }

    #[test]
    fn reports_a_write_failure() {
        let t = tempfile::tempdir().unwrap();
        let file = t.path().join("file");
        fs::write(&file, "x").unwrap();
        assert!(ensure_mpv_conf(&file.join("Kinoteka"), || Gpu::Other).is_err());
    }
}
