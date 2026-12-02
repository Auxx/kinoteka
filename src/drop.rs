//! Which file a drop on the video opens (REQ-UI-007).

use std::path::PathBuf;

use crate::folder::{is_video, natural_cmp};
use crate::paths::url_to_path;

/// The file to open for a drop of `urls`: of the local files among them
/// (folders and other URLs are skipped, AC-UI-007.3), the video files win,
/// and of those the first by name in natural order (AC-UI-007.2). `None`
/// when no local file was dropped.
pub fn pick_dropped(urls: &[String]) -> Option<PathBuf> {
    let files: Vec<PathBuf> = urls.iter().filter_map(|u| url_to_path(u).ok()).filter(|p| !p.is_dir()).collect();
    let videos: Vec<&PathBuf> = files.iter().filter(|p| is_video(p)).collect();
    let candidates = if videos.is_empty() { files.iter().collect() } else { videos };
    candidates
        .into_iter()
        .min_by(|a, b| natural_cmp(a.file_name().unwrap_or_default(), b.file_name().unwrap_or_default()))
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn url(path: &Path) -> String {
        url::Url::from_file_path(path).unwrap().to_string()
    }

    /// Creates `names` (files, or folders when they end in `/`) in a new
    /// temporary folder and returns it with their paths.
    fn folder(names: &[&str]) -> (tempfile::TempDir, Vec<PathBuf>) {
        let t = tempfile::tempdir().unwrap();
        let paths = names
            .iter()
            .map(|n| {
                let p = t.path().join(n.trim_end_matches('/'));
                if n.ends_with('/') {
                    std::fs::create_dir(&p).unwrap();
                } else {
                    std::fs::write(&p, b"").unwrap();
                }
                p
            })
            .collect();
        (t, paths)
    }

    #[test]
    fn ac_ui_007_1_one_file() {
        let (_t, p) = folder(&["a.mkv"]);
        assert_eq!(pick_dropped(&[url(&p[0])]), Some(p[0].clone()));
    }

    #[test]
    fn ac_ui_007_2_video_files_win_then_natural_order() {
        let (_t, p) = folder(&["notes.txt", "Ep 10.mkv", "Ep 2.mkv"]);
        assert_eq!(pick_dropped(&[url(&p[0]), url(&p[1]), url(&p[2])]), Some(p[2].clone()));
    }

    #[test]
    fn ac_ui_007_2_without_a_video_file_the_first_file_in_natural_order() {
        let (_t, p) = folder(&["b.xyz", "a.xyz"]);
        assert_eq!(pick_dropped(&[url(&p[0]), url(&p[1])]), Some(p[1].clone()));
    }

    #[test]
    fn ac_ui_007_3_folders_and_web_links_are_skipped() {
        let (_t, p) = folder(&["sub/", "a.mkv"]);
        assert_eq!(pick_dropped(&[url(&p[0]), "https://example.com/v.mkv".into()]), None);
        assert_eq!(pick_dropped(&[url(&p[0]), url(&p[1])]), Some(p[1].clone()));
        assert_eq!(pick_dropped(&["not a url".into()]), None);
        assert_eq!(pick_dropped(&[]), None);
    }
}
