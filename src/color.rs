//! Mapping mpv's video colour parameters to a Wayland image description
//! (color-management-v1) for the video surface, and to mpv's output targets.
//!
//! This copies what standalone mpv does with `target-colorspace-hint=yes`:
//! the surface is tagged with the file's own colour space and HDR metadata,
//! mpv outputs that colour space untouched, and the compositor tone-maps.

/// Named primaries; the values are `wp_color_manager_v1.primaries`.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Primaries {
    Srgb = 1,
    Bt2020 = 6,
    DciP3 = 8,
    DisplayP3 = 9,
}

/// Named transfer functions; the values are
/// `wp_color_manager_v1.transfer_function`.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transfer {
    Gamma22 = 2,
    Pq = 11,
    Hlg = 13,
}

/// The parts of mpv's `video-params` that describe the colour space.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VideoColor {
    /// `video-params/primaries`, e.g. `bt.2020`.
    pub primaries: String,
    /// `video-params/gamma`, e.g. `pq`.
    pub gamma: String,
    /// Mastering display luminance, cd/m².
    pub min_luma: Option<f64>,
    pub max_luma: Option<f64>,
    pub max_cll: Option<f64>,
    pub max_fall: Option<f64>,
    /// Mastering display primaries as (x, y): red, green, blue, white.
    pub mastering_primaries: Option<[(f64, f64); 4]>,
}

/// What the video surface is tagged with.
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceColor {
    pub primaries: Primaries,
    pub transfer: Transfer,
    /// (min, max) mastering luminance, cd/m².
    pub mastering_luminance: Option<(f64, f64)>,
    pub mastering_primaries: Option<[(f64, f64); 4]>,
    pub max_cll: Option<u32>,
    pub max_fall: Option<u32>,
}

impl VideoColor {
    /// Reads the colour parameters through `get` (an mpv property getter).
    pub fn from_mpv(get: impl Fn(&str) -> Option<String>) -> VideoColor {
        let num = |k: &str| get(&format!("video-params/{k}")).and_then(|v| v.trim().parse::<f64>().ok());
        let xy = |c: &str| Some((num(&format!("prim-{c}-x"))?, num(&format!("prim-{c}-y"))?));
        let mastering_primaries = (|| Some([xy("red")?, xy("green")?, xy("blue")?, xy("white")?]))();
        VideoColor {
            primaries: get("video-params/primaries").unwrap_or_default(),
            gamma: get("video-params/gamma").unwrap_or_default(),
            min_luma: num("min-luma"),
            max_luma: num("max-luma"),
            max_cll: num("max-cll"),
            max_fall: num("max-fall"),
            mastering_primaries,
        }
    }
}

impl SurfaceColor {
    /// What an untagged surface means to KWin: SDR, sRGB primaries, gamma
    /// 2.2. Used when the compositor rejects a file's tag, so that mpv's
    /// output and the surface still agree.
    pub fn untagged() -> SurfaceColor {
        SurfaceColor {
            primaries: Primaries::Srgb,
            transfer: Transfer::Gamma22,
            mastering_luminance: None,
            mastering_primaries: None,
            max_cll: None,
            max_fall: None,
        }
    }
}

impl Primaries {
    /// mpv's name for these primaries (`--target-prim`).
    pub fn mpv_name(self) -> &'static str {
        match self {
            Primaries::Srgb => "bt.709",
            Primaries::Bt2020 => "bt.2020",
            Primaries::DciP3 => "dci-p3",
            Primaries::DisplayP3 => "display-p3",
        }
    }
}

impl Transfer {
    /// mpv's name for this transfer function (`--target-trc`).
    pub fn mpv_name(self) -> &'static str {
        match self {
            Transfer::Gamma22 => "gamma2.2",
            Transfer::Pq => "pq",
            Transfer::Hlg => "hlg",
        }
    }

    fn is_hdr(self) -> bool {
        matches!(self, Transfer::Pq | Transfer::Hlg)
    }
}

/// Maps the file's colour space to the surface tag. Anything unknown is
/// treated as SDR BT.709 with gamma 2.2 (what KWin assumes for untagged
/// surfaces). HDR metadata is only kept for PQ and HLG.
pub fn surface_color(v: &VideoColor) -> SurfaceColor {
    let primaries = match v.primaries.as_str() {
        "bt.2020" => Primaries::Bt2020,
        "dci-p3" => Primaries::DciP3,
        "display-p3" => Primaries::DisplayP3,
        _ => Primaries::Srgb,
    };
    let transfer = match v.gamma.as_str() {
        "pq" => Transfer::Pq,
        "hlg" => Transfer::Hlg,
        _ => Transfer::Gamma22,
    };
    let hdr = transfer.is_hdr();
    let positive = |x: Option<f64>| x.filter(|v| *v > 0.0);
    let whole = |x: Option<f64>| positive(x).map(|v| v.round() as u32).filter(|v| *v > 0);
    SurfaceColor {
        primaries,
        transfer,
        mastering_luminance: match (v.min_luma, positive(v.max_luma)) {
            (Some(min), Some(max)) if hdr && min >= 0.0 && min < max => Some((min, max)),
            _ => None,
        },
        mastering_primaries: v.mastering_primaries.filter(|_| hdr),
        max_cll: whole(v.max_cll).filter(|_| hdr),
        max_fall: whole(v.max_fall).filter(|_| hdr),
    }
}

/// mpv's output targets for a surface tagged with `c`. For PQ the peak is
/// 10000 cd/m² (the whole PQ range), so mpv never tone-maps and the
/// compositor does, as with `target-colorspace-hint`. Every call sets all
/// three, so switching files never keeps the previous file's values.
pub fn mpv_targets(c: &SurfaceColor) -> Vec<(&'static str, String)> {
    let peak = if c.transfer == Transfer::Pq { "10000" } else { "auto" };
    vec![
        ("target-prim", c.primaries.mpv_name().to_string()),
        ("target-trc", c.transfer.mpv_name().to_string()),
        ("target-peak", peak.to_string()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn hdr10() -> VideoColor {
        VideoColor {
            primaries: "bt.2020".into(),
            gamma: "pq".into(),
            min_luma: Some(0.005),
            max_luma: Some(1000.0),
            max_cll: Some(1000.0),
            max_fall: Some(400.0),
            mastering_primaries: None,
        }
    }

    fn color(primaries: &str, gamma: &str) -> VideoColor {
        VideoColor { primaries: primaries.into(), gamma: gamma.into(), ..Default::default() }
    }

    fn targets(c: &SurfaceColor) -> Vec<(&'static str, String)> {
        mpv_targets(c)
    }

    fn pairs(v: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
        v.iter().map(|(k, v)| (*k, v.to_string())).collect()
    }

    #[test]
    fn hdr10_maps_to_pq_bt2020() {
        let c = surface_color(&hdr10());
        assert_eq!(c.primaries, Primaries::Bt2020);
        assert_eq!(c.transfer, Transfer::Pq);
        assert_eq!(c.mastering_luminance, Some((0.005, 1000.0)));
        assert_eq!(c.max_cll, Some(1000));
        assert_eq!(c.max_fall, Some(400));
        assert_eq!(
            targets(&c),
            pairs(&[("target-prim", "bt.2020"), ("target-trc", "pq"), ("target-peak", "10000")])
        );
    }

    #[test]
    fn sdr_bt709_maps_to_gamma22() {
        let c = surface_color(&color("bt.709", "bt.1886"));
        assert_eq!(c.primaries, Primaries::Srgb);
        assert_eq!(c.transfer, Transfer::Gamma22);
        assert_eq!(c.mastering_luminance, None);
        assert_eq!(c.mastering_primaries, None);
        assert_eq!(c.max_cll, None);
        assert_eq!(c.max_fall, None);
        assert_eq!(
            targets(&c),
            pairs(&[("target-prim", "bt.709"), ("target-trc", "gamma2.2"), ("target-peak", "auto")])
        );
    }

    #[test]
    fn sdr_resets_target_peak() {
        let _ = targets(&surface_color(&hdr10()));
        let t = targets(&surface_color(&color("bt.709", "bt.1886")));
        assert!(t.contains(&("target-peak", "auto".to_string())));
    }

    #[test]
    fn hlg_maps_to_hlg() {
        let c = surface_color(&color("bt.2020", "hlg"));
        assert_eq!(c.primaries, Primaries::Bt2020);
        assert_eq!(c.transfer, Transfer::Hlg);
        let t = targets(&c);
        assert!(t.contains(&("target-trc", "hlg".to_string())));
        assert!(t.contains(&("target-peak", "auto".to_string())));
    }

    #[test]
    fn wide_gamut_sdr_keeps_primaries() {
        let c = surface_color(&color("display-p3", "srgb"));
        assert_eq!(c.primaries, Primaries::DisplayP3);
        assert_eq!(c.transfer, Transfer::Gamma22);
        assert!(targets(&c).contains(&("target-prim", "display-p3".to_string())));
        assert_eq!(surface_color(&color("dci-p3", "bt.1886")).primaries, Primaries::DciP3);
    }

    #[test]
    fn unknown_params_default_to_sdr() {
        let c = surface_color(&color("", "auto"));
        assert_eq!(c.primaries, Primaries::Srgb);
        assert_eq!(c.transfer, Transfer::Gamma22);
        assert_eq!(c.mastering_luminance, None);
        assert_eq!(c.max_cll, None);
    }

    #[test]
    fn zero_cll_is_unset() {
        let v = VideoColor { max_cll: Some(0.0), max_fall: Some(0.0), max_luma: None, ..hdr10() };
        let c = surface_color(&v);
        assert_eq!(c.max_cll, None);
        assert_eq!(c.max_fall, None);
        assert_eq!(c.mastering_luminance, None);
    }

    #[test]
    fn sdr_drops_hdr_metadata() {
        let v = VideoColor { max_luma: Some(100.0), min_luma: Some(0.1), ..color("bt.709", "bt.1886") };
        assert_eq!(surface_color(&v).mastering_luminance, None);
    }

    #[test]
    fn untagged_fallback_is_sdr() {
        // If the compositor rejects a tag, the surface is left untagged (KWin
        // assumes sRGB / gamma 2.2), so mpv must output exactly that.
        let c = SurfaceColor::untagged();
        assert_eq!(c.primaries, Primaries::Srgb);
        assert_eq!(c.transfer, Transfer::Gamma22);
        assert_eq!(c.mastering_luminance, None);
        assert_eq!(c.max_cll, None);
        assert_eq!(
            mpv_targets(&c),
            pairs(&[("target-prim", "bt.709"), ("target-trc", "gamma2.2"), ("target-peak", "auto")])
        );
    }

    #[test]
    fn from_mpv_parses_numbers() {
        let mut m: HashMap<&str, &str> = HashMap::from([
            ("video-params/primaries", "bt.2020"),
            ("video-params/gamma", "pq"),
            ("video-params/max-luma", "1000.000000"),
            ("video-params/prim-red-x", "0.708"),
            ("video-params/prim-red-y", "0.292"),
            ("video-params/prim-green-x", "0.170"),
            ("video-params/prim-green-y", "0.797"),
            ("video-params/prim-blue-x", "0.131"),
            ("video-params/prim-blue-y", "0.046"),
            ("video-params/prim-white-x", "0.3127"),
            ("video-params/prim-white-y", "0.3290"),
        ]);
        let get = |m: &HashMap<&str, &str>| {
            let m = m.clone();
            VideoColor::from_mpv(move |k| m.get(k).map(|v| v.to_string()))
        };
        let v = get(&m);
        assert_eq!(v.primaries, "bt.2020");
        assert_eq!(v.gamma, "pq");
        assert_eq!(v.max_luma, Some(1000.0));
        assert_eq!(v.min_luma, None);
        assert_eq!(
            v.mastering_primaries,
            Some([(0.708, 0.292), (0.170, 0.797), (0.131, 0.046), (0.3127, 0.3290)])
        );
        m.remove("video-params/prim-white-y");
        assert_eq!(get(&m).mastering_primaries, None);
    }
}
