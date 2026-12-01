//! The Flatpak manifest against the Linux pins (AC-PKG-006.2).
//!
//! flatpak-builder needs every source in its manifest, so the sources of
//! `third_party/linux-deps.toml` are written there a second time. The check
//! fails when a pinned source has no manifest source with the same `url` and
//! `sha256`.

use std::fs;
use std::path::Path;

use toml_edit::{DocumentMut, Item};

/// The Linux pins.
pub const PINS: &str = "third_party/linux-deps.toml";
/// The Flatpak manifest.
pub const MANIFEST: &str = "packaging/flatpak/org.hexmode.Kinoteka.yml";

/// The number of pinned sources the manifest agrees with, or one message per
/// source it doesn't.
pub fn check(root: &Path) -> Result<usize, Vec<String>> {
    let read = |path: &str| fs::read_to_string(root.join(path)).map_err(|e| vec![format!("{path}: {e}")]);
    let (pins, manifest) = (read(PINS)?, read(MANIFEST)?);
    let pins = pinned_sources(&pins).map_err(|e| vec![format!("{PINS}: {e}")])?;
    let sources = manifest_sources(&manifest);
    let errors: Vec<String> = pins
        .iter()
        .filter_map(|pin| {
            let same_url: Vec<&Source> = sources.iter().filter(|s| s.url == pin.url).collect();
            if same_url.is_empty() {
                Some(format!("[{}] {}: no source in {MANIFEST} has this url", pin.name, pin.url))
            } else if !same_url.iter().any(|s| s.sha256 == pin.sha256) {
                let found: Vec<&str> = same_url.iter().map(|s| s.sha256.as_str()).collect();
                Some(format!(
                    "[{}] {}: {PINS} has sha256 {}, {MANIFEST} has {}",
                    pin.name,
                    pin.url,
                    pin.sha256,
                    found.join(", ")
                ))
            } else {
                None
            }
        })
        .collect();
    if errors.is_empty() { Ok(pins.len()) } else { Err(errors) }
}

/// A source: a pin of `linux-deps.toml`, or a manifest source.
#[derive(Default)]
struct Source {
    name: String,
    url: String,
    sha256: String,
}

/// Each section of `linux-deps.toml` with its `url` and `sha256`.
fn pinned_sources(text: &str) -> Result<Vec<Source>, String> {
    let doc: DocumentMut = text.parse().map_err(|e| format!("{e}"))?;
    doc.iter()
        .map(|(name, item)| {
            let field = |key: &str| {
                item.get(key).and_then(Item::as_str).map(str::to_string).ok_or(format!("[{name}] has no {key}"))
            };
            Ok(Source { name: name.to_string(), url: field("url")?, sha256: field("sha256")? })
        })
        .collect()
}

/// The `url` and `sha256` of every list item of the manifest that has a
/// `url`. A list item starts at a line `- …`; its keys are the `key: value`
/// lines up to the next one. Flow style (`{url: …}`) isn't read.
fn manifest_sources(text: &str) -> Vec<Source> {
    let mut sources = Vec::new();
    let mut current = Source::default();
    for line in text.lines() {
        let mut line = line.trim();
        if let Some(rest) = line.strip_prefix("- ") {
            sources.push(std::mem::take(&mut current));
            line = rest.trim_start();
        }
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = value.trim().trim_matches(['"', '\'']).to_string();
        match key.trim() {
            "url" => current.url = value,
            "sha256" => current.sha256 = value,
            _ => {}
        }
    }
    sources.push(current);
    sources.retain(|s| !s.url.is_empty());
    sources
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
    }

    /// A temp repository with the real pins and the manifest after `edit`.
    fn with_manifest(edit: impl Fn(&str) -> String) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (path, change) in [(PINS, false), (MANIFEST, true)] {
            let text = fs::read_to_string(repo_root().join(path)).unwrap();
            let dest = dir.path().join(path);
            fs::create_dir_all(dest.parent().unwrap()).unwrap();
            fs::write(dest, if change { edit(&text) } else { text }).unwrap();
        }
        dir
    }

    const FFMPEG_SHA: &str = "1a4d394ae63d190a526cd052eb4415c156b5c5e2df37efab41a7de0b8fde2433";
    const FFMPEG_URL: &str = "https://ffmpeg.org/releases/ffmpeg-9.1.tar.xz";

    #[test]
    fn ac_pkg_006_2_pins_agree() {
        let pins = fs::read_to_string(repo_root().join(PINS)).unwrap();
        let sections = pins.lines().filter(|l| l.starts_with('[')).count();
        assert_eq!(check(&repo_root()), Ok(sections));
    }

    #[test]
    fn ac_pkg_006_2_mismatched_pin_is_reported() {
        let dir = with_manifest(|t| t.replace(FFMPEG_SHA, &"0".repeat(64)));
        let errors = check(dir.path()).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("[ffmpeg]") && errors[0].contains(FFMPEG_SHA), "{}", errors[0]);
    }

    #[test]
    fn missing_module_is_reported() {
        let dir = with_manifest(|t| t.replace(FFMPEG_URL, "https://example.org/other.tar.xz"));
        let errors = check(dir.path()).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("[ffmpeg]") && errors[0].contains(FFMPEG_URL), "{}", errors[0]);
    }

    #[test]
    fn a_missing_file_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let errors = check(dir.path()).unwrap_err();
        assert!(errors[0].contains(PINS), "{errors:?}");
    }
}
