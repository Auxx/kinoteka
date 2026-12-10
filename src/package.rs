//! The MSIX package Kinoteka may run from (REQ-PKG-003, D-4.4).
//!
//! The MSIX keeps Windows' file-system write virtualisation, which redirects
//! by folder: when the real `Kinoteka` folder under `%APPDATA%` or
//! `%LOCALAPPDATA%` doesn't exist, its files go to the package's private
//! folder; when it exists, they are read and written there, new ones too. Kinoteka's own reads and writes go
//! through Windows' merged view; only an outside editor needs the physical
//! path.

use std::path::{Path, PathBuf};

use crate::conf::defaults::MPV_CONF;

const APP_NAME: &str = "Kinoteka";

/// The package's private copies of the configuration and data folders.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrivateFolders {
    /// Where `%APPDATA%\Kinoteka` is kept when the real folder doesn't exist.
    pub config: PathBuf,
    /// Where `%LOCALAPPDATA%\Kinoteka` is kept when the real folder doesn't exist.
    pub data: PathBuf,
}

/// The private folders of the package `family` under `local_app_data`
/// (`%LOCALAPPDATA%`): `Packages\<family>\LocalCache\{Roaming,Local}\Kinoteka`.
pub fn private_folders(local_app_data: &Path, family: &str) -> PrivateFolders {
    let base = local_app_data.join("Packages").join(family).join("LocalCache");
    PrivateFolders { config: base.join("Roaming").join(APP_NAME), data: base.join("Local").join(APP_NAME) }
}

/// This run's private folders; `None` when Kinoteka isn't packaged.
pub fn current_private_folders() -> Option<PrivateFolders> {
    let family = family_name()?;
    Some(private_folders(&dirs::data_local_dir()?, &family))
}

/// The folder whose `mpv.conf` Kinoteka actually loads, following Windows'
/// open rule: the private copy if it exists, else the real file if it
/// exists, else the private folder. With no private
/// folder (unpackaged, or an override), `config_dir` itself.
pub fn physical_config_dir(config_dir: &Path, private_config: Option<&Path>) -> PathBuf {
    match private_config {
        None => config_dir.to_path_buf(),
        Some(private) if private.join(MPV_CONF).exists() => private.to_path_buf(),
        Some(_) if config_dir.join(MPV_CONF).exists() => config_dir.to_path_buf(),
        Some(private) => private.to_path_buf(),
    }
}

/// The current package's family name; `None` when Kinoteka isn't packaged.
#[cfg(windows)]
pub fn family_name() -> Option<String> {
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFamilyName;
    use windows::core::PWSTR;

    let mut buf = vec![0u16; 256];
    let mut len = buf.len() as u32;
    // SAFETY: `buf` holds `len` UTF-16 units; Windows writes at most that many.
    let result = unsafe { GetCurrentPackageFamilyName(&mut len, Some(PWSTR(buf.as_mut_ptr()))) };
    if result != ERROR_SUCCESS {
        return None; // APPMODEL_ERROR_NO_PACKAGE when unpackaged
    }
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    (end > 0).then(|| String::from_utf16_lossy(&buf[..end]))
}

/// Not on Windows: never packaged as an MSIX.
#[cfg(not(windows))]
pub fn family_name() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_folders_under_local_cache() {
        let local = Path::new(r"C:\Users\a\AppData\Local");
        let f = private_folders(local, "62205hexmode.org.Kinoteka_abc");
        let base = local.join("Packages").join("62205hexmode.org.Kinoteka_abc").join("LocalCache");
        assert_eq!(f.config, base.join("Roaming").join("Kinoteka"));
        assert_eq!(f.data, base.join("Local").join("Kinoteka"));
    }

    #[test]
    fn private_folders_keep_non_ascii() {
        let f = private_folders(Path::new(r"C:\Users\Кино\AppData\Local"), "fam");
        assert!(f.config.starts_with(r"C:\Users\Кино\AppData\Local"));
    }

    #[test]
    fn no_private_folder_means_config_dir() {
        let t = tempfile::tempdir().unwrap();
        assert_eq!(physical_config_dir(t.path(), None), t.path());
    }

    /// `real` and `private` folders in a temp folder, with `mpv.conf` where asked.
    fn folders(in_real: bool, in_private: bool) -> (tempfile::TempDir, PathBuf, PathBuf) {
        let t = tempfile::tempdir().unwrap();
        let (real, private) = (t.path().join("real"), t.path().join("private"));
        for (dir, has) in [(&real, in_real), (&private, in_private)] {
            std::fs::create_dir_all(dir).unwrap();
            if has {
                std::fs::write(dir.join(MPV_CONF), "").unwrap();
            }
        }
        (t, real, private)
    }

    #[test]
    fn private_file_wins() {
        let (_t, real, private) = folders(true, true);
        assert_eq!(physical_config_dir(&real, Some(&private)), private);
    }

    #[test]
    fn real_file_only_is_used() {
        let (_t, real, private) = folders(true, false);
        assert_eq!(physical_config_dir(&real, Some(&private)), real);
    }

    #[test]
    fn neither_file_means_private() {
        let (_t, real, private) = folders(false, false);
        assert_eq!(physical_config_dir(&real, Some(&private)), private);
    }

    #[test]
    fn unpackaged_test_run_has_no_family() {
        assert_eq!(family_name(), None);
    }
}
