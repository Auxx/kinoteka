//! Play → Contrast: mpv's `target-contrast` for the current file, its
//! default from `mpv.conf`, and the saved contrast (REQ-PLAY-009).
//!
//! The menu's entries are 0 Auto, 1 Infinite and, when `mpv.conf` sets a
//! number, 2 for that number.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// mpv's option, and the property that sets it for the current file only:
/// mpv puts the global (`mpv.conf`) value back when the file ends.
const OPTION: &str = "target-contrast";
const FILE_LOCAL: &str = "file-local-options/target-contrast";

/// A file's saved contrast. In `state.json` it is mpv's own value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Contrast {
    Auto,
    Infinite,
}

impl Contrast {
    /// mpv's value for `target-contrast`.
    pub fn mpv_value(self) -> &'static str {
        match self {
            Contrast::Auto => "auto",
            Contrast::Infinite => "inf",
        }
    }

    /// The per-file `loadfile` option that applies it.
    pub fn loadfile_option(self) -> String {
        format!("{OPTION}={}", self.mpv_value())
    }
}

impl Serialize for Contrast {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.mpv_value())
    }
}

/// Reads a saved contrast leniently: anything but `"auto"` or `"inf"` is
/// none, so one odd value never costs the rest of `state.json`
/// (AC-PLAY-009.7).
pub fn deserialize_contrast<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Contrast>, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::String(s) if s == "auto" => Some(Contrast::Auto),
        serde_json::Value::String(s) if s == "inf" => Some(Contrast::Infinite),
        _ => None,
    })
}

/// The contrast a file without a saved one plays with: `target-contrast`
/// after `mpv.conf` is loaded (AC-PLAY-009.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContrastDefault {
    Auto,
    Infinite,
    Ratio(u32),
}

impl ContrastDefault {
    /// The number `mpv.conf` sets, for the menu's third entry.
    pub fn ratio(&self) -> Option<u32> {
        match self {
            ContrastDefault::Ratio(n) => Some(*n),
            _ => None,
        }
    }

    fn mpv_value(&self) -> String {
        match self {
            ContrastDefault::Auto => "auto".into(),
            ContrastDefault::Infinite => "inf".into(),
            ContrastDefault::Ratio(n) => n.to_string(),
        }
    }
}

/// The default from mpv's `target-contrast` as `get_property_string`
/// returns it; anything Kinoteka can't read is mpv's own default, `auto`.
pub fn parse_default(s: Option<&str>) -> ContrastDefault {
    let s = s.unwrap_or_default().trim();
    if s == "inf" {
        return ContrastDefault::Infinite;
    }
    match s.parse::<f64>() {
        Ok(n) if n.is_finite() && n >= 1.0 && n <= f64::from(u32::MAX) => ContrastDefault::Ratio(n.round() as u32),
        _ => ContrastDefault::Auto,
    }
}

/// The menu entry marked for a file with `saved` (AC-PLAY-009.2).
pub fn active_index(default: &ContrastDefault, saved: Option<Contrast>) -> i32 {
    match (saved, default) {
        (Some(Contrast::Auto), _) | (None, ContrastDefault::Auto) => 0,
        (Some(Contrast::Infinite), _) | (None, ContrastDefault::Infinite) => 1,
        (None, ContrastDefault::Ratio(_)) => 2,
    }
}

/// What choosing a menu entry means for the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContrastPick {
    /// Save this contrast for the file.
    Choice(Contrast),
    /// Remove the file's saved contrast: it follows `mpv.conf` again.
    Default,
}

/// What choosing entry `index` means; `None` for no such entry. The entry
/// that equals the default is [`ContrastPick::Default`] (AC-PLAY-009.4).
pub fn pick(default: &ContrastDefault, index: i32) -> Option<ContrastPick> {
    let chosen = match index {
        0 => Contrast::Auto,
        1 => Contrast::Infinite,
        2 => return default.ratio().map(|_| ContrastPick::Default),
        _ => return None,
    };
    let is_default = matches!(
        (chosen, default),
        (Contrast::Auto, ContrastDefault::Auto) | (Contrast::Infinite, ContrastDefault::Infinite)
    );
    Some(if is_default { ContrastPick::Default } else { ContrastPick::Choice(chosen) })
}

/// The command that sets the contrast in effect for the current file only
/// (AC-PLAY-009.3): `saved`, else the default.
pub fn set_command(default: &ContrastDefault, saved: Option<Contrast>) -> Vec<String> {
    let value = saved.map_or_else(|| default.mpv_value(), |c| c.mpv_value().to_owned());
    vec!["set".to_owned(), FILE_LOCAL.to_owned(), value]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac_play_009_2_default_from_mpv() {
        assert_eq!(parse_default(Some("auto")), ContrastDefault::Auto);
        assert_eq!(parse_default(Some("inf")), ContrastDefault::Infinite);
        assert_eq!(parse_default(Some("5000")), ContrastDefault::Ratio(5000));
        // Anything else falls back to mpv's own default.
        assert_eq!(parse_default(Some("5000.000000")), ContrastDefault::Ratio(5000));
        assert_eq!(parse_default(Some("")), ContrastDefault::Auto);
        assert_eq!(parse_default(Some("lots")), ContrastDefault::Auto);
        assert_eq!(parse_default(None), ContrastDefault::Auto);
    }

    #[test]
    fn ratio_only_for_a_number() {
        assert_eq!(ContrastDefault::Ratio(5000).ratio(), Some(5000));
        assert_eq!(ContrastDefault::Auto.ratio(), None);
        assert_eq!(ContrastDefault::Infinite.ratio(), None);
    }

    #[test]
    fn ac_play_009_2_marked_entry() {
        use ContrastDefault as D;
        assert_eq!(active_index(&D::Auto, None), 0);
        assert_eq!(active_index(&D::Infinite, None), 1);
        assert_eq!(active_index(&D::Ratio(5000), None), 2);
        assert_eq!(active_index(&D::Ratio(5000), Some(Contrast::Auto)), 0);
        assert_eq!(active_index(&D::Auto, Some(Contrast::Infinite)), 1);
    }

    #[test]
    fn ac_play_009_4_picking_the_default_clears() {
        use ContrastDefault as D;
        assert_eq!(pick(&D::Auto, 1), Some(ContrastPick::Choice(Contrast::Infinite)));
        assert_eq!(pick(&D::Auto, 0), Some(ContrastPick::Default));
        assert_eq!(pick(&D::Infinite, 1), Some(ContrastPick::Default));
        assert_eq!(pick(&D::Infinite, 0), Some(ContrastPick::Choice(Contrast::Auto)));
        assert_eq!(pick(&D::Ratio(5000), 0), Some(ContrastPick::Choice(Contrast::Auto)));
        assert_eq!(pick(&D::Ratio(5000), 2), Some(ContrastPick::Default));
        // No number entry without a number; out of range is nothing.
        assert_eq!(pick(&D::Auto, 2), None);
        assert_eq!(pick(&D::Auto, -1), None);
        assert_eq!(pick(&D::Ratio(5000), 3), None);
    }

    #[test]
    fn ac_play_009_3_set_command() {
        use ContrastDefault as D;
        let set = |v: &str| vec!["set".to_string(), "file-local-options/target-contrast".into(), v.into()];
        assert_eq!(set_command(&D::Auto, Some(Contrast::Infinite)), set("inf"));
        assert_eq!(set_command(&D::Ratio(5000), None), set("5000"));
        assert_eq!(set_command(&D::Infinite, Some(Contrast::Auto)), set("auto"));
        assert_eq!(set_command(&D::Infinite, None), set("inf"));
        assert_eq!(set_command(&D::Auto, None), set("auto"));
    }

    #[test]
    fn ac_play_009_7_lenient_reading() {
        #[derive(serde::Deserialize)]
        struct W {
            #[serde(default, deserialize_with = "deserialize_contrast")]
            c: Option<Contrast>,
        }
        let read = |j: &str| serde_json::from_str::<W>(j).unwrap().c;
        assert_eq!(read(r#"{"c":"inf"}"#), Some(Contrast::Infinite));
        assert_eq!(read(r#"{"c":"auto"}"#), Some(Contrast::Auto));
        assert_eq!(read(r#"{"c":"max"}"#), None);
        assert_eq!(read(r#"{"c":3}"#), None);
        assert_eq!(read(r#"{"c":null}"#), None);
        assert_eq!(read(r#"{}"#), None);
    }

    #[test]
    fn written_as_mpv_values() {
        assert_eq!(serde_json::to_string(&Contrast::Infinite).unwrap(), r#""inf""#);
        assert_eq!(serde_json::to_string(&Contrast::Auto).unwrap(), r#""auto""#);
        assert_eq!(Contrast::Infinite.mpv_value(), "inf");
        assert_eq!(Contrast::Auto.mpv_value(), "auto");
    }
}
