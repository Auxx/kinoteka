//! Kinoteka's configuration and data folders (REQ-CONF-001).

use std::ffi::OsString;
use std::path::PathBuf;

const APP_NAME: &str = "Kinoteka";

/// The configuration folder: `KINOTEKA_CONFIG_DIR`, or `Kinoteka` under the
/// platform's per-user configuration folder. Not created here.
pub fn config_dir() -> PathBuf {
    resolve(std::env::var_os("KINOTEKA_CONFIG_DIR"), dirs::config_dir())
}

/// The data folder: `KINOTEKA_DATA_DIR`, or `Kinoteka` under the platform's
/// per-user local data folder. Not created here.
pub fn data_dir() -> PathBuf {
    resolve(std::env::var_os("KINOTEKA_DATA_DIR"), dirs::data_local_dir())
}

/// The folder whose `mpv.conf` an outside editor must open: `config_dir()`,
/// except in the MSIX with no override, where Windows may keep the file in
/// the package's private folder (AC-CONF-005.5, D-4.4).
pub fn editable_config_dir() -> PathBuf {
    let overridden = std::env::var_os("KINOTEKA_CONFIG_DIR").is_some_and(|v| !v.is_empty());
    let private = if overridden { None } else { crate::package::current_private_folders().map(|f| f.config) };
    crate::package::physical_config_dir(&config_dir(), private.as_deref())
}

/// Returns the override if it is set and not empty, else `base/Kinoteka`,
/// else `Kinoteka` relative to the working folder as a last resort.
pub fn resolve(override_var: Option<OsString>, base: Option<PathBuf>) -> PathBuf {
    match override_var {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => base.unwrap_or_default().join(APP_NAME),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac_conf_001_2_override_wins() {
        let got = resolve(Some(OsString::from("/tmp/x")), Some(PathBuf::from("/base")));
        assert_eq!(got, PathBuf::from("/tmp/x"));
    }

    #[test]
    fn ac_conf_001_2_empty_override_is_ignored() {
        let got = resolve(Some(OsString::new()), Some(PathBuf::from("/base")));
        assert_eq!(got, PathBuf::from("/base").join("Kinoteka"));
    }

    #[test]
    fn ac_conf_001_1_base_gets_kinoteka_appended() {
        let got = resolve(None, Some(PathBuf::from("/base")));
        assert_eq!(got, PathBuf::from("/base").join("Kinoteka"));
    }

    #[test]
    fn no_base_falls_back_to_relative() {
        assert_eq!(resolve(None, None), PathBuf::from("Kinoteka"));
    }
}
