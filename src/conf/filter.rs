//! The `mpv.conf` options Kinoteka ignores, and the filter that comments them
//! out of a copy of the user's file (REQ-CONF-004).
//!
//! The filter works line by line and doesn't parse values. An ignored line
//! becomes a comment, so the copy has the user's line numbers and mpv's own
//! messages point at the right line. Lines inside `[profile]` sections are
//! filtered like any other, which also covers profiles mpv applies later.

/// One entry of [`IGNORED`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IgnoredOption {
    /// The option's name, without `--` or `no-`.
    pub name: &'static str,
    /// When true, every option whose name starts with `name` is ignored.
    pub prefix: bool,
    /// Why Kinoteka ignores it, as the README says.
    pub reason: &'static str,
}

const OUTPUT: &str = "Kinoteka chooses the video output and its window.";
const WINDOW: &str = "Kinoteka manages its own window.";
const COLOUR: &str = "Kinoteka sets the output colour space for each file.";
const INPUT: &str = "Kinoteka handles input and its own controls.";
const DROP: &str = "Kinoteka opens dropped files itself.";
const STAY_OPEN: &str = "Kinoteka needs mpv to stay open to play the next file.";
const POSITIONS: &str = "Kinoteka remembers positions itself.";
const ADVANCE: &str = "Kinoteka plays the next file when one ends.";
const PLAYING: &str = "Kinoteka starts every file it opens playing.";
const LOADING: &str = "Kinoteka loads `mpv.conf` itself.";

const fn exact(name: &'static str, reason: &'static str) -> IgnoredOption {
    IgnoredOption { name, prefix: false, reason }
}

const fn prefix(name: &'static str, reason: &'static str) -> IgnoredOption {
    IgnoredOption { name, prefix: true, reason }
}

/// The options Kinoteka ignores, the same on both platforms. The README's
/// `mpv.conf` section lists them too; a test keeps the two in step.
pub const IGNORED: &[IgnoredOption] = &[
    exact("vo", OUTPUT),
    exact("wid", OUTPUT),
    exact("gpu-api", OUTPUT),
    exact("gpu-context", OUTPUT),
    exact("fullscreen", WINDOW),
    exact("fs", WINDOW),
    exact("border", WINDOW),
    exact("geometry", WINDOW),
    prefix("autofit", WINDOW),
    exact("ontop", WINDOW),
    exact("force-window", WINDOW),
    exact("target-colorspace-hint", COLOUR),
    exact("target-trc", COLOUR),
    exact("target-prim", COLOUR),
    exact("target-peak", COLOUR),
    exact("input-default-bindings", INPUT),
    exact("input-vo-keyboard", INPUT),
    exact("input-conf", INPUT),
    exact("osc", INPUT),
    exact("cursor-autohide", INPUT),
    exact("drag-and-drop", DROP),
    exact("keep-open", STAY_OPEN),
    exact("idle", STAY_OPEN),
    exact("loop", ADVANCE),
    exact("loop-file", ADVANCE),
    exact("loop-playlist", ADVANCE),
    exact("start", POSITIONS),
    exact("pause", PLAYING),
    exact("save-position-on-quit", POSITIONS),
    exact("resume-playback", POSITIONS),
    prefix("watch-later", POSITIONS),
    exact("write-filename-in-watch-later-config", POSITIONS),
    exact("ignore-path-in-watch-later-config", POSITIONS),
    exact("include", LOADING),
    exact("config", LOADING),
    exact("config-dir", LOADING),
];

/// An option line the filter commented out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ignored {
    /// The line number in `mpv.conf`, from 1.
    pub line: usize,
    /// The option's name as written, e.g. `no-osc` or `--vo`.
    pub option: String,
}

/// What an ignored line is turned into, before the original line.
const IGNORED_MARK: &str = "# ignored by Kinoteka: ";

/// Returns `text` with every ignored option's line turned into a comment, and
/// the lines it changed. The result has as many lines as `text`, keeps its
/// line endings, and ends with a newline when `text` does.
pub fn filter_conf(text: &str) -> (String, Vec<Ignored>) {
    let mut out = String::with_capacity(text.len());
    let mut ignored = Vec::new();
    // mpv skips a byte order mark at the start of the file; it stays first.
    let (bom, text) = match text.strip_prefix(BOM) {
        Some(rest) => (BOM, rest),
        None => ("", text),
    };
    out.push_str(bom);
    for (i, raw) in text.split_inclusive('\n').enumerate() {
        let body = raw.strip_suffix('\n').unwrap_or(raw);
        let body = body.strip_suffix('\r').unwrap_or(body);
        let ending = &raw[body.len()..];
        match option_name(body) {
            Some((written, name)) if is_ignored(name) => {
                out.push_str(IGNORED_MARK);
                out.push_str(body);
                out.push_str(ending);
                ignored.push(Ignored { line: i + 1, option: written.to_owned() });
            }
            _ => out.push_str(raw),
        }
    }
    (out, ignored)
}

const BOM: &str = "\u{feff}";

/// The option on `line`: its name as written (`--vo`) and without one leading
/// `--` (`vo`). `None` when the line is blank, a comment or a `[section]`
/// header. Like mpv, the name ends at the first character that can't be part
/// of one, so `fs # comment` is `fs`.
fn option_name(line: &str) -> Option<(&str, &str)> {
    let line = line.trim_start();
    let bare = line.strip_prefix("--").unwrap_or(line);
    let len = bare.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or(bare.len());
    if len == 0 {
        return None;
    }
    let dashes = line.len() - bare.len();
    Some((&line[..dashes + len], &bare[..len]))
}

/// Whether the option `name` (without `--`) is on [`IGNORED`], in any form.
pub fn is_ignored(name: &str) -> bool {
    let listed = |name: &str| IGNORED.iter().any(|o| if o.prefix { name.starts_with(o.name) } else { name == o.name });
    listed(name) || name.strip_prefix("no-").is_some_and(listed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ignored(line: usize, option: &str) -> Ignored {
        Ignored { line, option: option.to_owned() }
    }

    /// Asserts that `text`'s only line is ignored as `option`.
    fn assert_one_ignored(text: &str, option: &str) {
        let (out, found) = filter_conf(text);
        assert_eq!(out, format!("# ignored by Kinoteka: {text}"));
        assert_eq!(found, vec![ignored(1, option)]);
    }

    #[test]
    fn keeps_other_options() {
        let text = "profile=high-quality\nhwdec=nvdec\n";
        assert_eq!(filter_conf(text), (text.to_owned(), vec![]));
    }

    #[test]
    fn ac_conf_004_1_ignores_listed_options() {
        let (out, found) = filter_conf("hwdec=nvdec\nvo=gpu-next\ninterpolation=yes\n");
        assert_eq!(out, "hwdec=nvdec\n# ignored by Kinoteka: vo=gpu-next\ninterpolation=yes\n");
        assert_eq!(found, vec![ignored(2, "vo")]);
    }

    #[test]
    fn ac_conf_004_2_no_prefix() {
        assert_one_ignored("no-osc\n", "no-osc");
    }

    #[test]
    fn ac_conf_004_2_dash_prefix() {
        assert_one_ignored("--keep-open=no\n", "--keep-open");
    }

    #[test]
    fn inline_comments() {
        assert_one_ignored("fs  # always full screen\n", "fs");
        assert_one_ignored("no-osc# hide it\n", "no-osc");
        assert_one_ignored("vo=gpu # the old one\n", "vo");
    }

    #[test]
    fn byte_order_mark() {
        let (out, found) = filter_conf("\u{feff}vo=gpu\nosc=no\n");
        assert_eq!(out, "\u{feff}# ignored by Kinoteka: vo=gpu\n# ignored by Kinoteka: osc=no\n");
        assert_eq!(found, vec![ignored(1, "vo"), ignored(2, "osc")]);
        let text = "\u{feff}hwdec=nvdec\n";
        assert_eq!(filter_conf(text), (text.to_owned(), vec![]));
    }

    #[test]
    fn ac_conf_004_2_alias() {
        assert_one_ignored("fs\n", "fs");
        assert_one_ignored("fullscreen=yes\n", "fullscreen");
    }

    #[test]
    fn drag_and_drop_is_ignored() {
        assert_one_ignored("drag-and-drop=replace\n", "drag-and-drop");
    }

    #[test]
    fn prefix_entries() {
        assert_one_ignored("autofit-larger=90%\n", "autofit-larger");
        assert_one_ignored("watch-later-dir=x\n", "watch-later-dir");
    }

    #[test]
    fn ac_conf_004_3_inside_a_profile() {
        let (out, found) = filter_conf("[hdr]\nprofile-cond=p[\"video-params/gamma\"]==\"pq\"\ntarget-peak=1000\n");
        assert_eq!(
            out,
            "[hdr]\nprofile-cond=p[\"video-params/gamma\"]==\"pq\"\n# ignored by Kinoteka: target-peak=1000\n"
        );
        assert_eq!(found, vec![ignored(3, "target-peak")]);
    }

    #[test]
    fn ac_play_003_4_looping_is_ignored() {
        assert_one_ignored("loop-file=inf\n", "loop-file");
        assert_one_ignored("loop-playlist\n", "loop-playlist");
        assert_one_ignored("loop=inf\n", "loop");
    }

    #[test]
    fn ac_play_004_8_start_and_pause_are_ignored() {
        assert_one_ignored("start=50%\n", "start");
        assert_one_ignored("pause=yes\n", "pause");
        assert_one_ignored("pause\n", "pause");
    }

    #[test]
    fn similar_names_stay() {
        let text = "osc-layout=x\nvo-something=1\nno-border-x\nab-loop-a=10\nstart-x=1\n";
        assert_eq!(filter_conf(text), (text.to_owned(), vec![]));
    }

    #[test]
    fn spaces_around_equals() {
        assert_one_ignored("  vo = gpu\n", "vo");
    }

    #[test]
    fn crlf_lines() {
        let (out, found) = filter_conf("hwdec=nvdec\r\nosc=no\r\n");
        assert_eq!(out, "hwdec=nvdec\r\n# ignored by Kinoteka: osc=no\r\n");
        assert_eq!(found, vec![ignored(2, "osc")]);
    }

    #[test]
    fn comments_and_blank_lines_stay() {
        let text = "# vo=gpu\n\n   \n  # osc=no\n[vo]\n";
        assert_eq!(filter_conf(text), (text.to_owned(), vec![]));
    }

    #[test]
    fn readme_lists_every_ignored_option() {
        let readme = include_str!("../../README.md");
        let mut lines = readme.lines().skip_while(|line| line.trim_end() != "## mpv.conf");
        assert!(lines.next().is_some(), "README has a `## mpv.conf` section");
        let rows: Vec<&str> =
            lines.take_while(|line| !line.starts_with("## ")).filter(|line| line.starts_with('|')).collect();
        for option in IGNORED {
            let listed = format!("`{}{}`", option.name, if option.prefix { "*" } else { "" });
            let row = rows.iter().find(|row| row.split(['|', ',']).any(|cell| cell.trim() == listed));
            let row = row.unwrap_or_else(|| panic!("README's mpv.conf table misses {listed}"));
            assert!(row.contains(option.reason), "README gives {listed} another reason than {:?}", option.reason);
        }
    }

    #[test]
    fn line_count_is_unchanged() {
        for text in ["", "vo=gpu", "vo=gpu\n", "a=1\n\nvo=gpu\nosc\n# x\n", "vo=gpu\r\nb=2"] {
            let (out, _) = filter_conf(text);
            assert_eq!(out.lines().count(), text.lines().count(), "{text:?}");
            assert_eq!(out.ends_with('\n'), text.ends_with('\n'), "{text:?}");
        }
    }
}
