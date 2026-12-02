//! The current file's audio and subtitle tracks, as mpv lists them in
//! `track-list`, and the menus built from them (REQ-PLAY-006).

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The kinds of track Kinoteka lists; video tracks are skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackKind {
    Audio,
    Subtitle,
}

/// One audio or subtitle track, from mpv's `track-list/N/...` fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub id: i64,
    pub kind: TrackKind,
    pub title: Option<String>,
    pub lang: Option<String>,
    pub codec: Option<String>,
    /// The channel layout (`demux-channels`), audio only.
    pub channels: Option<String>,
    pub selected: bool,
}

/// One kind's menu: a label and an mpv track id per entry, and the index of
/// the active entry, `-1` for none.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackMenu {
    pub labels: Vec<String>,
    pub ids: Vec<i64>,
    pub active: i32,
}

/// No entries, and none active.
impl Default for TrackMenu {
    fn default() -> Self {
        TrackMenu { labels: Vec::new(), ids: Vec::new(), active: -1 }
    }
}

/// A file's saved track of one kind (REQ-PLAY-006): an mpv track id, or
/// none (No audio, No subtitles). In `state.json` it is mpv's own value for
/// `aid`/`sid`: the id, or `"no"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackChoice {
    Off,
    Id(i64),
}

impl Serialize for TrackChoice {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            TrackChoice::Off => s.serialize_str("no"),
            TrackChoice::Id(id) => s.serialize_i64(*id),
        }
    }
}

/// Reads a saved track leniently: anything but a non-negative whole number
/// or `"no"` is no saved track, so one odd value never costs the rest of
/// `state.json` (AC-PLAY-006.10).
pub fn deserialize_choice<'de, D: Deserializer<'de>>(d: D) -> Result<Option<TrackChoice>, D::Error> {
    Ok(match serde_json::Value::deserialize(d)? {
        serde_json::Value::String(s) if s == "no" => Some(TrackChoice::Off),
        serde_json::Value::Number(n) => n.as_i64().filter(|id| *id >= 0).map(TrackChoice::Id),
        _ => None,
    })
}

/// What to save for `menu`'s kind: its active track, or [`TrackChoice::Off`]
/// when it has tracks and none is active; `None` when no track of the kind
/// is known (AC-PLAY-006.7).
pub fn active_choice(menu: &TrackMenu) -> Option<TrackChoice> {
    if menu.ids.is_empty() {
        return None;
    }
    Some(
        usize::try_from(menu.active)
            .ok()
            .and_then(|i| menu.ids.get(i))
            .map_or(TrackChoice::Off, |id| TrackChoice::Id(*id)),
    )
}

/// The command that restores `saved` for `kind`, given the file's `menu` of
/// that kind; `None` when nothing is saved, the file has no tracks of the
/// kind or not the saved one (mpv's pick stays, AC-PLAY-006.9), or the saved
/// choice is already active.
pub fn restore_command(kind: TrackKind, menu: &TrackMenu, saved: Option<TrackChoice>) -> Option<Vec<String>> {
    let saved = saved?;
    if active_choice(menu)? == saved {
        return None;
    }
    let id = match saved {
        TrackChoice::Off => None,
        TrackChoice::Id(id) if menu.ids.contains(&id) => Some(id),
        TrackChoice::Id(_) => return None,
    };
    Some(select_command(kind, id))
}

/// Reads the audio and subtitle tracks through `get`, which returns an mpv
/// property as a string (`track-list/count`, `track-list/0/type`, ...).
/// Video tracks, and tracks whose type or id can't be read, are skipped.
pub fn read_tracks(get: impl Fn(&str) -> Option<String>) -> Vec<Track> {
    let count: usize = get("track-list/count").and_then(|c| c.trim().parse().ok()).unwrap_or(0);
    (0..count)
        .filter_map(|n| {
            let field = |name: &str| get(&format!("track-list/{n}/{name}")).filter(|v| !v.is_empty());
            let kind = match field("type")?.as_str() {
                "audio" => TrackKind::Audio,
                "sub" => TrackKind::Subtitle,
                _ => return None,
            };
            Some(Track {
                id: field("id")?.trim().parse().ok()?,
                kind,
                title: field("title"),
                lang: field("lang"),
                codec: field("codec"),
                channels: if kind == TrackKind::Audio { field("demux-channels") } else { None },
                // A secondary subtitle (`secondary-sid`) is selected too, with
                // `main-selection` 1; only the main one is active.
                selected: field("selected").as_deref() == Some("yes")
                    && field("main-selection").is_none_or(|m| m.trim() == "0"),
            })
        })
        .collect()
}

/// The entry for `t`: `{id}: {name}` and ` ({details})` when there are any
/// (AC-PLAY-006.4).
pub fn label(t: &Track) -> String {
    let name = match (&t.title, &t.lang) {
        (Some(title), Some(lang)) => format!("{title} [{lang}]"),
        (Some(title), None) => title.clone(),
        (None, Some(lang)) => lang.clone(),
        (None, None) => "Track".to_owned(),
    };
    // `5.1(side)` -> `5.1`; mpv's names for 2.0 and 1.0 as numbers too; mpv's
    // `unknown6` (only a channel count) is no layout.
    let layout = t
        .channels
        .as_deref()
        .map(|c| match c.split('(').next().unwrap_or(c).trim() {
            "stereo" => "2.0",
            "mono" => "1.0",
            other => other,
        })
        .filter(|c| !c.is_empty() && !c.starts_with("unknown"));
    let details: Vec<String> = t.codec.iter().map(|c| c.to_uppercase()).chain(layout.map(str::to_owned)).collect();
    if details.is_empty() { format!("{}: {name}", t.id) } else { format!("{}: {name} ({})", t.id, details.join(" ")) }
}

/// The menu of the tracks of `kind` in `tracks`, in mpv's order.
pub fn menu(tracks: &[Track], kind: TrackKind) -> TrackMenu {
    let of_kind: Vec<&Track> = tracks.iter().filter(|t| t.kind == kind).collect();
    TrackMenu {
        labels: of_kind.iter().map(|t| label(t)).collect(),
        ids: of_kind.iter().map(|t| t.id).collect(),
        active: of_kind.iter().position(|t| t.selected).map_or(-1, |i| i as i32),
    }
}

/// The mpv command that switches to track `id` of `kind`, or to none.
pub fn select_command(kind: TrackKind, id: Option<i64>) -> Vec<String> {
    let property = match kind {
        TrackKind::Audio => "aid",
        TrackKind::Subtitle => "sid",
    };
    let value = id.map_or_else(|| "no".to_owned(), |id| id.to_string());
    vec!["set".to_owned(), property.to_owned(), value]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn track(id: i64, kind: TrackKind) -> Track {
        Track { id, kind, title: None, lang: None, codec: None, channels: None, selected: false }
    }

    fn fake(props: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = props.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        move |name| map.get(name).cloned()
    }

    #[test]
    fn reads_tracks() {
        let get = fake(&[
            ("track-list/count", "3"),
            ("track-list/0/type", "video"),
            ("track-list/0/id", "1"),
            ("track-list/0/codec", "hevc"),
            ("track-list/0/selected", "yes"),
            ("track-list/1/type", "audio"),
            ("track-list/1/id", "1"),
            ("track-list/1/lang", "eng"),
            ("track-list/1/codec", "eac3"),
            ("track-list/1/demux-channels", "5.1(side)"),
            ("track-list/1/selected", "yes"),
            ("track-list/2/type", "sub"),
            ("track-list/2/id", "3"),
            ("track-list/2/title", "Signs"),
            ("track-list/2/lang", "eng"),
            ("track-list/2/codec", "ass"),
            ("track-list/2/selected", "no"),
        ]);
        let tracks = read_tracks(get);
        assert_eq!(
            tracks,
            vec![
                Track {
                    id: 1,
                    kind: TrackKind::Audio,
                    title: None,
                    lang: Some("eng".into()),
                    codec: Some("eac3".into()),
                    channels: Some("5.1(side)".into()),
                    selected: true,
                },
                Track {
                    id: 3,
                    kind: TrackKind::Subtitle,
                    title: Some("Signs".into()),
                    lang: Some("eng".into()),
                    codec: Some("ass".into()),
                    channels: None,
                    selected: false,
                },
            ]
        );
    }

    /// `selected` is `yes` for a secondary subtitle too (`secondary-sid`);
    /// only the main one (`main-selection` 0) is the active track.
    #[test]
    fn ac_play_006_2_secondary_subtitle_is_not_active() {
        let get = fake(&[
            ("track-list/count", "2"),
            ("track-list/0/type", "sub"),
            ("track-list/0/id", "1"),
            ("track-list/0/selected", "yes"),
            ("track-list/0/main-selection", "1"),
            ("track-list/1/type", "sub"),
            ("track-list/1/id", "2"),
            ("track-list/1/selected", "yes"),
            ("track-list/1/main-selection", "0"),
        ]);
        let subs = menu(&read_tracks(get), TrackKind::Subtitle);
        assert_eq!(subs.active, 1);
    }

    #[test]
    fn bad_count_is_no_tracks() {
        assert!(read_tracks(fake(&[])).is_empty());
        assert!(read_tracks(fake(&[("track-list/count", "many")])).is_empty());
    }

    #[test]
    fn ac_play_006_4_labels() {
        let a = Track {
            lang: Some("eng".into()),
            codec: Some("eac3".into()),
            channels: Some("5.1(side)".into()),
            ..track(1, TrackKind::Audio)
        };
        assert_eq!(label(&a), "1: eng (EAC3 5.1)");
        let b = Track {
            title: Some("Commentary".into()),
            lang: Some("eng".into()),
            codec: Some("aac".into()),
            channels: Some("stereo".into()),
            ..track(2, TrackKind::Audio)
        };
        assert_eq!(label(&b), "2: Commentary [eng] (AAC 2.0)");
        let s = Track {
            title: Some("Signs".into()),
            lang: Some("eng".into()),
            codec: Some("ass".into()),
            ..track(3, TrackKind::Subtitle)
        };
        assert_eq!(label(&s), "3: Signs [eng] (ASS)");
    }

    #[test]
    fn label_with_missing_fields() {
        assert_eq!(label(&track(1, TrackKind::Audio)), "1: Track");
        let only_title = Track { title: Some("Director".into()), ..track(2, TrackKind::Subtitle) };
        assert_eq!(label(&only_title), "2: Director");
        let only_channels = Track { channels: Some("stereo".into()), ..track(4, TrackKind::Audio) };
        assert_eq!(label(&only_channels), "4: Track (2.0)");
    }

    /// Before a track is decoded mpv may know only its channel count
    /// (`unknown6`): that is no layout.
    #[test]
    fn label_without_an_unknown_layout() {
        let t = Track { codec: Some("ac3".into()), channels: Some("unknown6".into()), ..track(1, TrackKind::Audio) };
        assert_eq!(label(&t), "1: Track (AC3)");
    }

    /// mpv names 2.0 and 1.0 layouts `stereo` and `mono`; the entries show
    /// the numbers, as the other layouts do (AC-PLAY-006.4).
    #[test]
    fn ac_play_006_4_stereo_and_mono_as_numbers() {
        let with = |channels: &str| Track {
            codec: Some("aac".into()),
            channels: Some(channels.into()),
            ..track(2, TrackKind::Audio)
        };
        assert_eq!(label(&with("stereo")), "2: Track (AAC 2.0)");
        assert_eq!(label(&with("mono")), "2: Track (AAC 1.0)");
    }

    #[test]
    fn default_menu_has_nothing_active() {
        assert_eq!(TrackMenu::default(), TrackMenu { labels: vec![], ids: vec![], active: -1 });
    }

    #[test]
    fn label_keeps_the_title() {
        let t = Track { title: Some("[Надписи] (полные)".into()), ..track(5, TrackKind::Subtitle) };
        assert_eq!(label(&t), "5: [Надписи] (полные)");
    }

    #[test]
    fn menu_marks_the_active_track() {
        let tracks = vec![
            track(1, TrackKind::Audio),
            Track { selected: true, ..track(1, TrackKind::Subtitle) },
            Track { selected: true, ..track(2, TrackKind::Audio) },
            track(2, TrackKind::Subtitle),
        ];
        let audio = menu(&tracks, TrackKind::Audio);
        assert_eq!(audio, TrackMenu { labels: vec!["1: Track".into(), "2: Track".into()], ids: vec![1, 2], active: 1 });
        assert_eq!(menu(&tracks, TrackKind::Subtitle).active, 0);
    }

    #[test]
    fn no_tracks_of_a_kind() {
        let tracks = vec![track(1, TrackKind::Audio)];
        let subs = menu(&tracks, TrackKind::Subtitle);
        assert_eq!(subs, TrackMenu { labels: vec![], ids: vec![], active: -1 });
        assert_eq!(menu(&tracks, TrackKind::Audio).active, -1);
    }

    #[test]
    fn ac_play_006_3_select_none() {
        assert_eq!(select_command(TrackKind::Audio, None), ["set", "aid", "no"]);
        assert_eq!(select_command(TrackKind::Subtitle, None), ["set", "sid", "no"]);
    }

    #[test]
    fn select_a_track() {
        assert_eq!(select_command(TrackKind::Subtitle, Some(3)), ["set", "sid", "3"]);
        assert_eq!(select_command(TrackKind::Audio, Some(2)), ["set", "aid", "2"]);
    }

    fn menu_of(ids: &[i64], active: i32) -> TrackMenu {
        TrackMenu { labels: ids.iter().map(|i| i.to_string()).collect(), ids: ids.to_vec(), active }
    }

    #[test]
    fn ac_play_006_7_active_choice() {
        assert_eq!(active_choice(&menu_of(&[1, 2], 1)), Some(TrackChoice::Id(2)));
        assert_eq!(active_choice(&menu_of(&[1, 2], -1)), Some(TrackChoice::Off));
        // No tracks of the kind known (a file still loading, or none): nothing to save.
        assert_eq!(active_choice(&TrackMenu::default()), None);
    }

    #[test]
    fn ac_play_006_8_restores_a_saved_track() {
        let m = menu_of(&[1, 2, 3], 0);
        assert_eq!(
            restore_command(TrackKind::Audio, &m, Some(TrackChoice::Id(3))),
            Some(select_command(TrackKind::Audio, Some(3)))
        );
        assert_eq!(
            restore_command(TrackKind::Subtitle, &m, Some(TrackChoice::Off)),
            Some(select_command(TrackKind::Subtitle, None))
        );
    }

    #[test]
    fn ac_play_006_9_missing_track_keeps_mpvs_pick() {
        let m = menu_of(&[1, 2], 0);
        assert_eq!(restore_command(TrackKind::Audio, &m, Some(TrackChoice::Id(5))), None);
        assert_eq!(restore_command(TrackKind::Subtitle, &TrackMenu::default(), Some(TrackChoice::Id(1))), None);
    }

    #[test]
    fn already_active_or_nothing_saved_sends_nothing() {
        let m = menu_of(&[1, 2], 1);
        assert_eq!(restore_command(TrackKind::Audio, &m, Some(TrackChoice::Id(2))), None);
        assert_eq!(restore_command(TrackKind::Audio, &menu_of(&[1], -1), Some(TrackChoice::Off)), None);
        assert_eq!(restore_command(TrackKind::Audio, &m, None), None);
    }
}
