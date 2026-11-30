// Referenced so its Qt initialiser is linked into every binary, including
// `cargo test` binaries that don't use any cxx-qt-lib types directly.
extern crate cxx_qt_lib;

pub mod app_dirs;
pub mod bridge;
pub mod cli;
pub mod color;
pub mod conf;
pub mod editor;
pub mod folder;
pub mod geometry;
pub mod logging;
pub mod messages;
pub mod mpv;
pub mod paths;
pub mod playback;
pub mod state;
pub mod tracks;
#[cfg(windows)]
pub mod video_host;
