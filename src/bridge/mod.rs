pub mod app;
#[cfg(target_os = "linux")]
pub mod linux_app;
// cxx generates a public wrapper for each `unsafe fn` in a bridge without its
// doc comment, so Clippy can't see the `# Safety` sections written there.
#[allow(clippy::missing_safety_doc)]
pub mod player;
#[cfg(target_os = "linux")]
pub mod portal;
#[cfg(target_os = "linux")]
#[allow(clippy::missing_safety_doc)] // as for `player`
pub mod video;
