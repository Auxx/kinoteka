//! The `mpv.conf` Kinoteka creates when there is none (REQ-CONF-002).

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
///
/// The text goes to a temporary file first, which is moved into place only
/// if no `mpv.conf` has appeared meanwhile: a crash mid-write never leaves a
/// partial `mpv.conf` that later starts would keep, and two instances
/// starting at once can't both write it.
pub fn ensure_mpv_conf(config_dir: &Path, gpu: impl FnOnce() -> Gpu) -> io::Result<bool> {
    let path = config_dir.join(MPV_CONF);
    let exists =
        path.try_exists().map_err(|e| io::Error::new(e.kind(), format!("can't tell whether it exists: {e}")))?;
    if exists {
        return Ok(false);
    }
    let text = default_mpv_conf(default_hwdec(gpu()));
    std::fs::create_dir_all(config_dir)?;
    let mut tmp = tempfile::Builder::new().prefix(".mpv.conf.").tempfile_in(config_dir)?;
    tmp.write_all(text.as_bytes())?;
    tmp.as_file().sync_all()?;
    // On failure the temporary file is removed when dropped.
    match tmp.persist_noclobber(&path) {
        Ok(_) => Ok(true),
        Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e.error),
    }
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
    fn reports_a_folder_failure() {
        let t = tempfile::tempdir().unwrap();
        let file = t.path().join("file");
        fs::write(&file, "x").unwrap();
        assert!(ensure_mpv_conf(&file.join("Kinoteka"), || Gpu::Other).is_err());
    }

    #[test]
    fn never_shows_a_partial_file_under_its_name() {
        // A crash mid-write must not leave an empty `mpv.conf` that later
        // starts would keep: the file appears only once it is complete.
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join(MPV_CONF);
        let created = ensure_mpv_conf(t.path(), || {
            assert!(!path.exists(), "mpv.conf exists before its text is written");
            Gpu::Other
        });
        assert!(created.unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), default_mpv_conf("auto-safe"));
    }

    #[test]
    fn a_file_made_meanwhile_wins() {
        // Another instance creates `mpv.conf` while this one is working.
        let t = tempfile::tempdir().unwrap();
        let path = t.path().join(MPV_CONF);
        let created = ensure_mpv_conf(t.path(), || {
            fs::write(&path, "mine").unwrap();
            Gpu::Other
        });
        assert!(!created.unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), "mine");
    }

    #[test]
    fn leaves_nothing_else_in_the_folder() {
        let t = tempfile::tempdir().unwrap();
        ensure_mpv_conf(t.path(), || Gpu::Other).unwrap();
        let names: Vec<_> = fs::read_dir(t.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, [MPV_CONF]);
    }

    #[test]
    fn reports_when_it_cant_tell_whether_the_file_exists() {
        // A NUL in the path makes every file-system call fail.
        let err = ensure_mpv_conf(Path::new("bad\0dir"), || panic!("GPU detected")).unwrap_err();
        assert!(err.to_string().contains("can't tell whether it exists"), "{err}");
    }
}
