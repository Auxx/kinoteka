// Referenced so its Qt initialiser is linked into every binary, including
// `cargo test` binaries that don't use any cxx-qt-lib types directly.
extern crate cxx_qt_lib;

pub mod adjustments;
pub mod app_dirs;
pub mod bridge;
pub mod cli;
pub mod color;
pub mod conf;
pub mod contrast;
pub mod drop;
pub mod editor;
pub mod folder;
pub mod geometry;
pub mod logging;
pub mod messages;
pub mod mpv;
pub mod package;
pub mod paths;
pub mod playback;
pub mod state;
pub mod tracks;
#[cfg(windows)]
pub mod video_host;
pub mod web_url;

/// Kinoteka's version, from `Cargo.toml` (REQ-REL-005): the startup log
/// line and the About window (REQ-UI-004).
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn app_version_is_the_crate_version() {
        assert_eq!(super::app_version(), env!("CARGO_PKG_VERSION"));
    }
}
