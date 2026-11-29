//! Kinoteka's `mpv.conf`: the default file (REQ-CONF-002), the ignored
//! options (REQ-CONF-004) and the filtered copy mpv loads (REQ-CONF-003).

pub mod defaults;
pub mod filter;
pub mod gpu;

use std::io;
use std::path::{Path, PathBuf};

use defaults::MPV_CONF;
use filter::{Ignored, filter_conf};

/// The folder in the data folder that mpv takes as its configuration folder.
/// It holds only the filtered copy of `mpv.conf`.
const MPV_DIR: &str = "mpv";

/// The filtered copy of `mpv.conf`, ready for mpv.
#[derive(Debug)]
pub struct PreparedConf {
    /// The folder holding the copy: mpv's `config-dir`.
    pub mpv_dir: PathBuf,
    /// The options the copy has commented out.
    pub ignored: Vec<Ignored>,
}

/// Reads `config_dir/mpv.conf` and writes it, minus the ignored options, to
/// `data_dir/mpv/mpv.conf`, creating the folder. A file that is missing or
/// can't be read counts as empty and is logged; one that isn't UTF-8 is read
/// with the invalid bytes replaced (AC-CONF-003.3). `Err` only when the copy
/// can't be written.
pub fn prepare(config_dir: &Path, data_dir: &Path) -> io::Result<PreparedConf> {
    let path = config_dir.join(MPV_CONF);
    let text = match std::fs::read(&path) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(e) => {
            log::warn!("can't read {}: {e}; starting without it", path.display());
            String::new()
        }
    };
    let (copy, ignored) = filter_conf(&text);
    let mpv_dir = data_dir.join(MPV_DIR);
    std::fs::create_dir_all(&mpv_dir)?;
    std::fs::write(mpv_dir.join(MPV_CONF), copy)?;
    Ok(PreparedConf { mpv_dir, ignored })
}

/// The warning logged for an ignored option (AC-CONF-004.4).
pub fn ignored_message(ignored: &Ignored) -> String {
    format!("mpv.conf line {}: {} is ignored (Kinoteka sets it)", ignored.line, ignored.option)
}

#[cfg(test)]
mod tests {
    use super::defaults::MPV_CONF;
    use super::filter::Ignored;
    use super::*;
    use std::fs;

    fn copy(prepared: &PreparedConf) -> String {
        fs::read_to_string(prepared.mpv_dir.join(MPV_CONF)).unwrap()
    }

    #[test]
    fn ac_conf_004_4_warning_text() {
        let i = Ignored { line: 7, option: "no-osc".into() };
        assert_eq!(ignored_message(&i), "mpv.conf line 7: no-osc is ignored (Kinoteka sets it)");
    }

    #[test]
    fn writes_the_filtered_copy() {
        let t = tempfile::tempdir().unwrap();
        let (config, data) = (t.path().join("config"), t.path().join("data"));
        fs::create_dir(&config).unwrap();
        fs::write(config.join(MPV_CONF), "vo=gpu\ninterpolation=yes\n").unwrap();
        let prepared = prepare(&config, &data).unwrap();
        assert_eq!(prepared.mpv_dir, data.join("mpv"));
        assert_eq!(copy(&prepared), "# ignored by Kinoteka: vo=gpu\ninterpolation=yes\n");
        assert_eq!(prepared.ignored, vec![Ignored { line: 1, option: "vo".into() }]);
    }

    #[test]
    fn rewrites_the_copy_at_each_start() {
        let t = tempfile::tempdir().unwrap();
        fs::write(t.path().join(MPV_CONF), "interpolation=yes\n").unwrap();
        prepare(t.path(), &t.path().join("data")).unwrap();
        fs::write(t.path().join(MPV_CONF), "tscale=oversample\n").unwrap();
        let prepared = prepare(t.path(), &t.path().join("data")).unwrap();
        assert_eq!(copy(&prepared), "tscale=oversample\n");
    }

    #[test]
    fn missing_file_gives_an_empty_copy() {
        let t = tempfile::tempdir().unwrap();
        let prepared = prepare(&t.path().join("nothing here"), &t.path().join("data")).unwrap();
        assert_eq!(copy(&prepared), "");
        assert!(prepared.ignored.is_empty());
    }

    #[test]
    fn unreadable_file_gives_an_empty_copy() {
        // A folder where the file should be can't be read as one.
        let t = tempfile::tempdir().unwrap();
        fs::create_dir(t.path().join(MPV_CONF)).unwrap();
        let prepared = prepare(t.path(), &t.path().join("data")).unwrap();
        assert_eq!(copy(&prepared), "");
    }

    #[test]
    fn non_utf8_is_read_lossily() {
        let t = tempfile::tempdir().unwrap();
        fs::write(t.path().join(MPV_CONF), b"# caf\xe9\nosc=no\nhwdec=nvdec\n").unwrap();
        let prepared = prepare(t.path(), &t.path().join("data")).unwrap();
        assert_eq!(copy(&prepared), "# caf\u{fffd}\n# ignored by Kinoteka: osc=no\nhwdec=nvdec\n");
        assert_eq!(prepared.ignored, vec![Ignored { line: 2, option: "osc".into() }]);
    }

    #[test]
    fn non_ascii_config_dir() {
        let t = tempfile::tempdir().unwrap();
        let config = t.path().join("Мои настройки");
        let data = t.path().join("données locales");
        fs::create_dir(&config).unwrap();
        fs::write(config.join(MPV_CONF), "deband=yes\n").unwrap();
        let prepared = prepare(&config, &data).unwrap();
        assert_eq!(copy(&prepared), "deband=yes\n");
    }

    #[test]
    fn reports_a_copy_that_cant_be_written() {
        let t = tempfile::tempdir().unwrap();
        let file = t.path().join("file");
        fs::write(&file, "x").unwrap();
        assert!(prepare(t.path(), &file).is_err());
    }
}
