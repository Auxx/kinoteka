//! mpv's `brightness`, `contrast` and `gamma` for the current file, their
//! defaults from `mpv.conf`, and the saved values (REQ-PLAY-010).
//!
//! Each runs from -100 to 100, 0 is neutral, and the values may be
//! fractions. A change applies to the current file only, through mpv's
//! per-file options; mpv puts the global (`mpv.conf`) values back when the
//! file ends.

use serde::{Deserialize, Deserializer, Serialize};

/// The three options, in the order the panel and the saved values list them.
pub const NAMES: [&str; 3] = ["brightness", "contrast", "gamma"];

/// mpv's range for each of the three.
pub const MIN: f64 = -100.0;
pub const MAX: f64 = 100.0;

/// A drag within this distance of 0 snaps to it (AC-UI-002.14).
pub const SNAP_RADIUS: f64 = 4.0;

/// `v` within mpv's range.
pub fn clamp(v: f64) -> f64 {
    v.clamp(MIN, MAX)
}

/// What a drag's raw value gives: 0 within [`SNAP_RADIUS`] of it, else the
/// nearest whole number, within the range (AC-UI-002.14).
pub fn snap(v: f64) -> f64 {
    let v = clamp(v);
    if v.abs() <= SNAP_RADIUS { 0.0 } else { v.round() }
}

/// `v` stepped by `steps` whole numbers, stopping at the ends (the wheel and
/// the shortcuts don't snap).
pub fn step(v: f64, steps: f64) -> f64 {
    clamp(v + steps)
}

/// The default from mpv's option as `get_property_string` returns it;
/// anything Kinoteka can't read is mpv's own default, 0 (AC-PLAY-010.2).
pub fn parse_default(s: Option<&str>) -> f64 {
    s.unwrap_or_default().trim().parse().ok().filter(|n: &f64| n.is_finite()).map_or(0.0, clamp)
}

/// A file's saved picture adjustments. In `state.json` each is mpv's own
/// value, kept only when it differs from the default (REQ-PLAY-010).
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct SavedAdjustments {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brightness: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contrast: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gamma: Option<f64>,
}

impl SavedAdjustments {
    /// Whether no value is saved: the file follows `mpv.conf` for all three.
    pub fn is_empty(&self) -> bool {
        self.brightness.is_none() && self.contrast.is_none() && self.gamma.is_none()
    }

    /// The per-file `loadfile` options for the values set, in [`NAMES`] order,
    /// or `None` when none is set.
    pub fn loadfile_options(&self) -> Option<String> {
        let options: Vec<String> = NAMES
            .iter()
            .zip([self.brightness, self.contrast, self.gamma])
            .filter_map(|(name, value)| value.map(|v| format!("{name}={v}")))
            .collect();
        (!options.is_empty()).then(|| options.join(","))
    }
}

/// Reads saved adjustments leniently: an object keeps the finite numbers
/// within -100..100 of its three keys, and anything else, a whole
/// non-object included, is none, so one odd value never costs the rest of
/// `state.json` (AC-PLAY-010.5).
pub fn deserialize_adjustments<'de, D: Deserializer<'de>>(d: D) -> Result<SavedAdjustments, D::Error> {
    let serde_json::Value::Object(map) = serde_json::Value::deserialize(d)? else {
        return Ok(SavedAdjustments::default());
    };
    let value =
        |name: &str| map.get(name).and_then(|v| v.as_f64()).filter(|n: &f64| n.is_finite() && (MIN..=MAX).contains(n));
    Ok(SavedAdjustments { brightness: value("brightness"), contrast: value("contrast"), gamma: value("gamma") })
}

/// The command that sets `name` in effect for the current file only:
/// mpv's option per file only, like `target-contrast` (AC-PLAY-010.1).
pub fn set_command(name: &str, value: f64) -> Vec<String> {
    vec!["set".to_owned(), format!("file-local-options/{name}"), value.to_string()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac_play_010_1_values_clamp() {
        assert_eq!(clamp(42.5), 42.5);
        assert_eq!(clamp(150.0), 100.0);
        assert_eq!(clamp(-150.0), -100.0);
        // The wheel and the shortcuts step without snapping, and stop at the ends.
        assert_eq!(step(0.5, 1.0), 1.5);
        assert_eq!(step(100.0, 1.0), 100.0);
        assert_eq!(step(-100.0, -1.0), -100.0);
    }

    #[test]
    fn ac_ui_002_14_a_drag_snaps_to_zero_within_4() {
        assert_eq!(snap(0.0), 0.0);
        assert_eq!(snap(2.5), 0.0);
        assert_eq!(snap(4.0), 0.0);
        assert_eq!(snap(-4.0), 0.0);
        assert_eq!(snap(4.2), 4.0);
        assert_eq!(snap(-5.6), -6.0);
        assert_eq!(snap(150.0), 100.0);
    }

    #[test]
    fn ac_play_010_2_default_from_mpv() {
        assert_eq!(parse_default(Some("0.000000")), 0.0);
        assert_eq!(parse_default(Some("25")), 25.0);
        // Anything Kinoteka can't read is mpv's own default, 0.
        assert_eq!(parse_default(Some("")), 0.0);
        assert_eq!(parse_default(Some("lots")), 0.0);
        assert_eq!(parse_default(Some("nan")), 0.0);
        assert_eq!(parse_default(None), 0.0);
        assert_eq!(parse_default(Some("150")), 100.0);
    }

    #[test]
    fn ac_play_010_3_lenient_reading() {
        #[derive(serde::Deserialize)]
        struct W {
            #[serde(default, deserialize_with = "deserialize_adjustments")]
            a: SavedAdjustments,
        }
        let read = |j: &str| serde_json::from_str::<W>(j).unwrap().a;
        assert_eq!(
            read(r#"{"a":{"brightness":20}}"#),
            SavedAdjustments { brightness: Some(20.0), ..Default::default() }
        );
        // One odd value is dropped alone; the others stay.
        let s = read(r#"{"a":{"brightness":20,"contrast":"x","gamma":150}}"#);
        assert_eq!(s.brightness, Some(20.0));
        assert_eq!(s.contrast, None);
        assert_eq!(s.gamma, None);
        // A whole object that isn't one is dropped alone too.
        assert!(read(r#"{"a":"x"}"#).is_empty());
        assert!(read(r#"{"a":{}}"#).is_empty());
        assert!(read(r#"{}"#).is_empty());
        assert!(SavedAdjustments::default().is_empty());
    }

    #[test]
    fn ac_play_010_3_written_only_when_set() {
        assert_eq!(serde_json::to_string(&SavedAdjustments::default()).unwrap(), "{}");
        let s = SavedAdjustments { brightness: Some(20.0), contrast: None, gamma: Some(-10.0) };
        assert_eq!(serde_json::to_string(&s).unwrap(), r#"{"brightness":20.0,"gamma":-10.0}"#);
        assert_eq!(s.loadfile_options().as_deref(), Some("brightness=20,gamma=-10"));
        assert_eq!(SavedAdjustments::default().loadfile_options(), None);
    }

    #[test]
    fn ac_play_010_1_set_command() {
        assert_eq!(set_command("brightness", 20.0), ["set", "file-local-options/brightness", "20"]);
        assert_eq!(set_command("gamma", -2.5), ["set", "file-local-options/gamma", "-2.5"]);
    }
}
