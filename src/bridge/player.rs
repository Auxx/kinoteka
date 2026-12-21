//! The `Player` QML element: mirrors mpv state into QML and forwards commands.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;

        include!("helpers.h");
        type QQuickItem;
        type QQuickWindow;
        /// Returns the native window ID of `item`'s window, or 0 if it has none.
        ///
        /// # Safety
        ///
        /// `item` must be null or point to a live `QQuickItem`.
        unsafe fn kinoteka_window_id(item: *mut QQuickItem) -> u64;
        /// Makes `child` a child window of `item`'s window.
        ///
        /// # Safety
        ///
        /// `child` and `item` must each be null or point to a live object.
        unsafe fn kinoteka_embed_window(child: *mut QQuickWindow, item: *mut QQuickItem);
        /// Asks the desktop to open the file `path`; false if it can't.
        fn kinoteka_open_file(path: &QString) -> bool;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i32, initial_screen, READ, CONSTANT)]
        /// Testing aid (`--quit-after`): seconds until the window closes, or 0.
        #[qproperty(i32, quit_after, READ, CONSTANT)]
        #[qproperty(f64, position)]
        #[qproperty(f64, duration)]
        #[qproperty(bool, paused)]
        #[qproperty(bool, has_file)]
        /// True until the first file loads: the welcome screen shows
        /// instead of the video (REQ-UI-009).
        #[qproperty(bool, welcome, READ, NOTIFY)]
        #[qproperty(bool, seekable)]
        #[qproperty(QString, time_text)]
        #[qproperty(bool, has_previous)]
        #[qproperty(bool, has_next)]
        #[qproperty(bool, fullscreen, READ, NOTIFY)]
        /// Recent files: full paths, newest first (REQ-PLAY-005).
        #[qproperty(QStringList, recent_files, READ, NOTIFY)]
        /// The current file's audio tracks, labelled (REQ-PLAY-006).
        #[qproperty(QStringList, audio_tracks, READ, NOTIFY)]
        /// True while a file asked for is loading: the track lists are
        /// empty until it has loaded (the menus say so).
        #[qproperty(bool, tracks_loading)]
        /// The index in `audioTracks` of the active one; -1 for none.
        #[qproperty(i32, audio_index, READ, NOTIFY)]
        /// The current file's subtitle tracks, labelled (REQ-PLAY-006).
        #[qproperty(QStringList, subtitle_tracks, READ, NOTIFY)]
        /// The index in `subtitleTracks` of the active one; -1 for none.
        #[qproperty(i32, subtitle_index, READ, NOTIFY)]
        /// The Contrast entry marked for the current file: 0 Auto, 1
        /// Infinite, 2 the `mpv.conf` number (REQ-PLAY-009).
        #[qproperty(i32, contrast_index, READ, NOTIFY)]
        /// The number `mpv.conf` sets for `target-contrast`, as text; empty
        /// when it sets none, or `auto` or `inf` (AC-PLAY-009.1).
        #[qproperty(QString, contrast_default, READ, NOTIFY)]
        /// mpv's volume, 0 to 100 (REQ-PLAY-007).
        #[qproperty(f64, volume, READ, NOTIFY)]
        /// mpv's mute; the volume stays as it was (AC-PLAY-007.2).
        #[qproperty(bool, muted, READ, NOTIFY)]
        /// The value in effect for the current file (REQ-PLAY-010).
        #[qproperty(f64, adjust_brightness, READ, NOTIFY)]
        #[qproperty(f64, adjust_contrast, READ, NOTIFY)]
        #[qproperty(f64, adjust_gamma, READ, NOTIFY)]
        /// The adjustment panel's state, shared by the windowed control bar
        /// and the full-screen controls, so it stays as it is across files
        /// and when full screen is entered or left (AC-UI-002.15).
        #[qproperty(bool, adjustments_open, READ, NOTIFY)]
        /// The Open dialog's patterns for video files (REQ-PLAY-001).
        #[qproperty(QStringList, video_patterns, READ, CONSTANT)]
        /// Kinoteka's version, for the About window (REQ-UI-004).
        #[qproperty(QString, app_version, READ, CONSTANT)]
        /// mpv's `mpv-version`; empty until mpv has started (REQ-UI-004).
        #[qproperty(QString, mpv_version, READ, NOTIFY)]
        /// The main window's title: the current file's name and Kinoteka
        /// (REQ-UI-006).
        #[qproperty(QString, window_title, READ, NOTIFY)]
        /// The current file's name, for the full-screen controls; empty
        /// with no file (AC-UI-002.12).
        #[qproperty(QString, file_name, READ, NOTIFY)]
        type Player = super::PlayerRust;

        /// Creates the video child window inside `item`'s window and starts mpv.
        #[qinvokable]
        unsafe fn attach_video(self: Pin<&mut Player>, item: *mut QQuickItem);

        /// Makes `window` a child window of `item`'s window (Wayland
        /// full-screen overlay: a subsurface above the video).
        #[qinvokable]
        unsafe fn embed_window(self: &Player, window: *mut QQuickWindow, item: *mut QQuickItem);

        /// Places the video window, in logical coordinates of the main window.
        #[qinvokable]
        fn set_video_rect(self: Pin<&mut Player>, x: f64, y: f64, w: f64, h: f64, dpr: f64);

        /// Opens a `file:` URL from the file dialog.
        #[qinvokable]
        fn open_file_url(self: Pin<&mut Player>, url: &QString);

        /// Open URL (REQ-UI-008): plays the `http`/`https` link typed as
        /// `text`. Returns "" once mpv has it, else the error to show under
        /// the field, and the current file goes on playing.
        #[qinvokable]
        fn open_web_url(self: Pin<&mut Player>, text: &QString) -> QString;

        /// Whether a drag of `urls` over the video has a file to open
        /// (AC-UI-007.3).
        #[qinvokable]
        fn can_drop(self: &Player, urls: &QStringList) -> bool;

        /// Opens the file a drop of `urls` on the video picks (REQ-UI-007).
        #[qinvokable]
        fn open_dropped(self: Pin<&mut Player>, urls: &QStringList);

        /// Previous button: the file before the current one in the folder list.
        #[qinvokable]
        fn play_previous(self: Pin<&mut Player>);

        /// Next button: the file after the current one in the folder list.
        #[qinvokable]
        fn play_next(self: Pin<&mut Player>);

        /// Recent files entry `index`: opens it at its saved position, or
        /// removes it when the file no longer exists, or keeps it when its
        /// folder can't be reached (AC-PLAY-005.3, 005.4).
        #[qinvokable]
        fn open_recent(self: Pin<&mut Player>, index: i32);

        /// Empties Recent files, with every saved position (AC-PLAY-005.5).
        #[qinvokable]
        fn clear_recent(self: Pin<&mut Player>);
        /// File → Edit mpv.conf (REQ-CONF-005); a failure is reported
        /// through `errorOccurred`.
        #[qinvokable]
        fn edit_config(self: Pin<&mut Player>);

        /// Audio track entry `index` of `audioTracks`; -1 is No audio.
        #[qinvokable]
        fn select_audio(self: Pin<&mut Player>, index: i32);

        /// Subtitle track entry `index` of `subtitleTracks`; -1 is No
        /// subtitles.
        #[qinvokable]
        fn select_subtitle(self: Pin<&mut Player>, index: i32);

        /// Contrast entry `index`: 0 Auto, 1 Infinite, 2 the `mpv.conf`
        /// number (REQ-PLAY-009).
        #[qinvokable]
        fn select_contrast(self: Pin<&mut Player>, index: i32);

        /// Volume slider: sets mpv's volume, clamped to 0–100
        /// (AC-PLAY-007.1).
        #[qinvokable]
        fn set_volume(self: Pin<&mut Player>, value: f64);

        /// Mute button (AC-PLAY-007.2).
        #[qinvokable]
        fn toggle_mute(self: Pin<&mut Player>);

        /// Toggles the picture-adjustments panel's state (AC-UI-002.13).
        #[qinvokable]
        fn toggle_adjustments(self: Pin<&mut Player>);

        /// A drag of one of the adjustment sliders: `name` is the option
        /// (`brightness`, `contrast` or `gamma`), `value` the raw drag value,
        /// snapped to whole numbers (and to 0 near it) when `snap`
        /// (AC-UI-002.14, REQ-PLAY-010).
        #[qinvokable]
        fn set_adjustment(self: Pin<&mut Player>, name: &QString, value: f64, snap: bool);

        /// The wheel and the keys 1 to 6 (AC-UI-003.10): step `name` by
        /// `steps` whole numbers, up raising it, with no snapping
        /// (REQ-PLAY-010).
        #[qinvokable]
        fn step_adjustment(self: Pin<&mut Player>, name: &QString, steps: i32);

        /// Writes `state.json` when a picture adjustment is pending, once the
        /// user stops adjusting (AC-PLAY-010.4).
        #[qinvokable]
        fn save_adjustments(self: Pin<&mut Player>);

        /// Play/Pause button, Space.
        #[qinvokable]
        fn toggle_pause(self: Pin<&mut Player>);

        /// Seeks to `seconds`; `exact` on release, keyframe seeks while dragging.
        #[qinvokable]
        fn seek(self: Pin<&mut Player>, seconds: f64, exact: bool);

        /// Double-click on the video, F11, Alt+Enter.
        #[qinvokable]
        fn toggle_fullscreen(self: Pin<&mut Player>);

        /// Esc.
        #[qinvokable]
        fn exit_fullscreen(self: Pin<&mut Player>);

        /// Stops mpv and removes the video window. Call while the main window
        /// still exists (onClosing): closing destroys the native window and
        /// all its children, mpv's included.
        #[qinvokable]
        fn shutdown(self: Pin<&mut Player>);

        /// A file can't be played or a recent file is missing or can't be
        /// reached: the message window's title and plain text (REQ-PLAY-008).
        #[qsignal]
        fn error_occurred(self: Pin<&mut Player>, title: QString, text: QString);
    }

    impl cxx_qt::Threading for Player {}
}

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::time::Instant;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QString, QStringList};

use crate::adjustments::{self, NAMES, SavedAdjustments};
use crate::app_dirs;
#[cfg(target_os = "linux")]
use crate::bridge::video::ffi::{
    KinotekaVideoSurface, VideoColorSpec, kinoteka_video_create, kinoteka_video_set_color, kinoteka_video_set_geometry,
    kinoteka_video_show,
};
use crate::cli::options;
#[cfg(target_os = "linux")]
use crate::color::{SurfaceColor, VideoColor, mpv_targets, surface_color};
use crate::conf;
use crate::contrast::{Contrast, ContrastDefault, ContrastPick, active_index, parse_default, pick, set_command};
use crate::drop::pick_dropped;
use crate::editor;
use crate::folder::{FileStatus, Neighbours, file_status, neighbours, open_dialog_patterns};
#[cfg(windows)]
use crate::geometry::physical_rect;
use crate::messages::{self, Message};
use crate::mpv::config::{guarded_options, mpv_options, start_mpv};
use crate::mpv::{Mpv, MpvEvent, log_level};
use crate::paths::{is_url, url_to_path};
use crate::playback::{
    LoadKind, PlaybackState, due_for_save, ended_file, loadfile_command, parse_mute, parse_volume, seek_command,
    slider_volume, volume_command,
};
use crate::state::{AppState, Saver};
use crate::tracks::{TrackKind, TrackMenu, active_choice, menu, read_tracks, restore_command, select_command};
#[cfg(windows)]
use crate::video_host::VideoHost;
use crate::web_url;

pub struct PlayerRust {
    initial_screen: i32,
    quit_after: i32,
    position: f64,
    duration: f64,
    paused: bool,
    has_file: bool,
    welcome: bool,
    seekable: bool,
    time_text: QString,
    has_previous: bool,
    has_next: bool,
    fullscreen: bool,
    recent_files: QStringList,
    audio_tracks: QStringList,
    tracks_loading: bool,
    audio_index: i32,
    subtitle_tracks: QStringList,
    subtitle_index: i32,
    contrast_index: i32,
    contrast_default: QString,
    volume: f64,
    muted: bool,
    adjust_brightness: f64,
    adjust_contrast: f64,
    adjust_gamma: f64,
    adjustments_open: bool,
    video_patterns: QStringList,
    app_version: QString,
    mpv_version: QString,
    window_title: QString,
    file_name: QString,
    /// The menus behind `audio_tracks` and `subtitle_tracks`, with mpv's ids.
    audio_menu: TrackMenu,
    subtitle_menu: TrackMenu,
    /// `target-contrast` after `mpv.conf`, read once at start (AC-PLAY-009.2).
    contrast_default_value: ContrastDefault,
    /// The current file's saved contrast, `None` when it follows the
    /// default; also kept for a URL, which isn't saved (REQ-PLAY-009).
    contrast: Option<Contrast>,
    /// `brightness`, `contrast` and `gamma` after `mpv.conf`, read once at
    /// start (AC-PLAY-010.2).
    adjust_defaults: [f64; 3],
    /// The current file's saved picture adjustments, the values in effect;
    /// also kept for a URL, which isn't saved (REQ-PLAY-010).
    adjustments: SavedAdjustments,
    /// A picture adjustment changed and isn't in `state.json` yet
    /// (AC-PLAY-010.4).
    adjustments_dirty: bool,
    state: PlaybackState,
    /// Recent files, saved positions, volume: `state.json` (plan 10).
    app_state: AppState,
    /// Writes `state.json` off the UI thread.
    saver: Saver,
    /// When `state.json` was last saved, for the save every 30 s.
    last_save: Instant,
    /// The current file: the one most recently opened, even if it failed
    /// (REQ-PLAY-002). `None` until the first file is opened.
    current_path: Option<PathBuf>,
    /// The file asked for last with `loadfile`, until it loads or fails.
    requested_path: Option<PathBuf>,
    /// Every file asked for since the last one loaded or failed, by its
    /// playlist entry, so a failure names the right file (AC-PLAY-008.1).
    requests: Vec<(i64, PathBuf)>,
    /// The file mpv has loaded, whose position mpv reports: positions are
    /// recorded for it (REQ-PLAY-004). It differs from `current_path` while a
    /// new file loads, after one fails, and for a URL (never recorded).
    playing_path: Option<PathBuf>,
    // Windows: mpv must shut down before its window goes away. Linux: the
    // video surface (and its render context) must go before mpv, because
    // mpv_terminate_destroy waits for the render context to be freed.
    mpv: Option<Mpv>,
    #[cfg(windows)]
    host: Option<VideoHost>,
    #[cfg(target_os = "linux")]
    video: Option<cxx::UniquePtr<KinotekaVideoSurface>>,
}

impl Default for PlayerRust {
    fn default() -> Self {
        let o = options();
        let app_state = AppState::load(&app_dirs::data_dir());
        Self {
            initial_screen: o.screen.map_or(-1, |s| s as i32),
            quit_after: o.quit_after.map_or(0, |s| s as i32),
            position: 0.0,
            duration: 0.0,
            paused: false,
            has_file: false,
            welcome: true,
            seekable: false,
            time_text: QString::from(&PlaybackState::default().time_text()),
            has_previous: false,
            has_next: false,
            fullscreen: false,
            recent_files: recent_list(&app_state),
            audio_tracks: QStringList::default(),
            tracks_loading: false,
            audio_index: -1,
            subtitle_tracks: QStringList::default(),
            subtitle_index: -1,
            contrast_index: 0,
            contrast_default: QString::default(),
            // mpv's defaults until it reports its own.
            volume: slider_volume(app_state.volume.unwrap_or(100.0)),
            muted: app_state.muted.unwrap_or(false),
            // mpv's defaults until it reports its own.
            adjust_brightness: 0.0,
            adjust_contrast: 0.0,
            adjust_gamma: 0.0,
            adjustments_open: false,
            video_patterns: open_dialog_patterns().iter().map(|p| QString::from(p.as_str())).collect(),
            app_version: QString::from(crate::app_version()),
            mpv_version: QString::default(),
            window_title: QString::from(&messages::window_title(None)),
            file_name: QString::default(),
            audio_menu: TrackMenu::default(),
            subtitle_menu: TrackMenu::default(),
            contrast_default_value: ContrastDefault::Auto,
            contrast: None,
            adjust_defaults: [0.0; 3],
            adjustments: SavedAdjustments::default(),
            adjustments_dirty: false,
            state: PlaybackState::default(),
            app_state,
            saver: Saver::new(app_dirs::data_dir()),
            last_save: Instant::now(),
            current_path: None,
            requested_path: None,
            requests: Vec::new(),
            playing_path: None,
            mpv: None,
            #[cfg(windows)]
            host: None,
            #[cfg(target_os = "linux")]
            video: None,
        }
    }
}

impl Drop for PlayerRust {
    fn drop(&mut self) {
        #[cfg(target_os = "linux")]
        {
            self.video = None;
        }
        if let Some(mpv) = self.mpv.take() {
            mpv.shutdown();
        }
        #[cfg(windows)]
        {
            self.host = None;
        }
    }
}

impl qobject::Player {
    unsafe fn attach_video(mut self: Pin<&mut Self>, item: *mut qobject::QQuickItem) {
        if self.mpv.is_some() {
            return;
        }
        let mut opts = mpv_options();

        #[cfg(windows)]
        let host = {
            // SAFETY: QML passes a live item.
            let parent = unsafe { qobject::kinoteka_window_id(item) };
            if parent == 0 {
                log::error!("video item has no window");
                return;
            }
            match VideoHost::new(parent) {
                Ok(h) => h,
                Err(e) => return log::error!("{e}"),
            }
        };
        #[cfg(windows)]
        let wid = host.hwnd().to_string();
        #[cfg(windows)]
        opts.push(("wid", &wid));

        // Diagnostics: KINOTEKA_MPV_LOG=<file> writes mpv's log with input tracing.
        let log_file = std::env::var("KINOTEKA_MPV_LOG").ok();
        if let Some(f) = &log_file {
            opts.push(("log-file", f));
            opts.push(("msg-level", "all=v,input=trace"));
        }
        let prepared = match conf::prepare(&app_dirs::config_dir(), &app_dirs::data_dir()) {
            Ok(p) => Some(p),
            Err(e) => {
                log::error!("can't write the filtered copy of mpv.conf: {e}; starting without it");
                None
            }
        };
        for i in prepared.iter().flat_map(|p| &p.ignored) {
            log::warn!("{}", conf::ignored_message(i));
        }
        let mpv = match start_mpv(&opts, prepared.as_ref().map(|p| p.mpv_dir.as_path())) {
            Ok(m) => m,
            Err(e) => return log::error!("{e}"),
        };
        // What a file without a saved contrast plays with (AC-PLAY-009.2).
        let target_contrast = mpv.get_property_string("target-contrast");
        log::info!("target-contrast = {}", target_contrast.as_deref().unwrap_or_default());
        let contrast_default = parse_default(target_contrast.as_deref());
        if let Some(n) = contrast_default.ratio() {
            self.as_mut().rust_mut().contrast_default = QString::from(&n.to_string());
            self.as_mut().contrast_default_changed();
        }
        self.as_mut().rust_mut().contrast_default_value = contrast_default;
        self.as_mut().publish_contrast();
        // What a file without saved picture adjustments plays with
        // (AC-PLAY-010.2); read once, nothing is sent to mpv.
        let adjust_defaults = std::array::from_fn(|i| {
            let value = mpv.get_property_string(NAMES[i]);
            log::info!("{} = {}", NAMES[i], value.as_deref().unwrap_or_default());
            adjustments::parse_default(value.as_deref())
        });
        self.as_mut().rust_mut().adjust_defaults = adjust_defaults;
        self.as_mut().publish_adjustments();
        // A saved volume or mute wins over mpv.conf; one not saved yet is
        // left to mpv.conf (AC-PLAY-007.3, 007.4). Set before the events
        // start, so the first value mpv reports is already this one.
        let restore = [
            ("volume", self.app_state.volume.map(|v| v.to_string())),
            ("mute", self.app_state.muted.map(|m| if m { "yes" } else { "no" }.to_string())),
        ];
        for (name, value) in restore {
            if let Some(value) = value
                && let Err(e) = mpv.set_property_string(name, &value)
            {
                log::error!("{e}");
            }
        }
        #[cfg(target_os = "linux")]
        // SAFETY: QML passes a live item; mpv outlives the surface (dropped first).
        let video = match unsafe { kinoteka_video_create(item.cast(), mpv.raw()) } {
            v if v.is_null() => return log::error!("video item has no window"),
            v => v,
        };
        let mpv_version = mpv.get_property_string("mpv-version").unwrap_or_default();
        log::info!("mpv-version = {mpv_version}");
        log::info!("ffmpeg-version = {}", mpv.get_property_string("ffmpeg-version").unwrap_or_default());
        self.as_mut().rust_mut().mpv_version = QString::from(&mpv_version);
        self.as_mut().mpv_version_changed();

        let qt_thread = self.qt_thread();
        mpv.start_events(&guarded_options(&opts), move |e| {
            let _ = qt_thread.queue(move |player| player.handle_event(e));
        });

        let file = options().file.clone();
        if options().fullscreen {
            self.as_mut().apply_fullscreen(true);
        }
        {
            let mut rust = self.as_mut().rust_mut();
            #[cfg(windows)]
            {
                rust.host = Some(host);
            }
            #[cfg(target_os = "linux")]
            {
                rust.video = Some(video);
            }
            rust.mpv = Some(mpv);
        }
        if let Some(f) = file {
            self.open_path(f);
        }
    }

    unsafe fn embed_window(&self, window: *mut qobject::QQuickWindow, item: *mut qobject::QQuickItem) {
        // SAFETY: QML passes live objects.
        unsafe { qobject::kinoteka_embed_window(window, item) };
    }

    #[allow(unused_mut)]
    fn set_video_rect(mut self: Pin<&mut Self>, x: f64, y: f64, w: f64, h: f64, dpr: f64) {
        #[cfg(windows)]
        if let Some(host) = &self.host {
            host.set_rect(physical_rect(x, y, w, h, dpr));
        }
        // Logical pixels: the video surface scales them by the main window's
        // device pixel ratio itself (fractional scales included), through a
        // wp_viewport on its own subsurface or Qt's scaling of its fallback
        // child window.
        #[cfg(target_os = "linux")]
        {
            let _ = dpr;
            if let Some(video) = self.as_mut().rust_mut().video.as_mut() {
                kinoteka_video_set_geometry(video.pin_mut(), x, y, w, h);
            }
        }
    }

    fn open_file_url(self: Pin<&mut Self>, url: &QString) {
        let url = url.to_string();
        match url_to_path(&url) {
            Ok(path) => self.open_path(path),
            Err(e) => {
                log::error!("{e}");
                self.show_message(messages::not_local(&url));
            }
        }
    }

    fn open_web_url(mut self: Pin<&mut Self>, text: &QString) -> QString {
        match web_url::check(&text.to_string()) {
            Ok(url) => {
                // A URL is a one-off: the file before is saved, but nothing
                // is looked up or recorded for the URL (AC-UI-008.3).
                self.as_mut().record_stop(false);
                self.as_mut().save_state();
                // Nothing is looked up or recorded for a URL: it plays with
                // no picture adjustments (AC-UI-008.3, AC-PLAY-010.3).
                self.load(PathBuf::from(url), None, None, SavedAdjustments::default());
                QString::default()
            }
            Err(e) => QString::from(e.message()),
        }
    }

    fn can_drop(&self, urls: &QStringList) -> bool {
        pick_dropped(&strings(urls)).is_some()
    }

    fn open_dropped(self: Pin<&mut Self>, urls: &QStringList) {
        let urls = strings(urls);
        log::debug!("dropped {urls:?}");
        if let Some(path) = pick_dropped(&urls) {
            self.open_path(path);
        }
    }

    fn play_previous(mut self: Pin<&mut Self>) {
        if let Some(path) = self.as_mut().update_neighbours().previous {
            self.open_path(path);
        }
    }

    fn play_next(mut self: Pin<&mut Self>) {
        if let Some(path) = self.as_mut().update_neighbours().next {
            self.open_path(path);
        }
    }

    fn open_recent(mut self: Pin<&mut Self>, index: i32) {
        let Some(path) = usize::try_from(index).ok().and_then(|i| self.app_state.recent_paths().into_iter().nth(i))
        else {
            return;
        };
        match file_status(&path) {
            FileStatus::Exists => self.open_path(path),
            FileStatus::Missing => {
                log::error!("{} no longer exists; removed it from Recent files", path.display());
                self.as_mut().rust_mut().app_state.remove(&path);
                self.as_mut().save_state();
                self.as_mut().refresh_recent();
                self.show_message(messages::recent_file_missing(&path));
            }
            // An unplugged drive: the entry stays for when it is back.
            FileStatus::Unreachable => {
                log::error!("can't reach {}; kept it in Recent files", path.display());
                self.show_message(messages::recent_file_unreachable(&path));
            }
        }
    }

    fn clear_recent(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().app_state.clear_recent();
        self.as_mut().save_state();
        self.refresh_recent();
    }

    fn edit_config(self: Pin<&mut Self>) {
        let dir = app_dirs::config_dir();
        let open = |p: &Path| qobject::kinoteka_open_file(&QString::from(p.to_string_lossy().as_ref()));
        if let Err(e) = editor::open_conf(&dir, app_dirs::editable_config_dir, editor::platform_editor(), open) {
            let path = app_dirs::editable_config_dir().join(conf::defaults::MPV_CONF);
            log::error!("can't open {}: {e}", path.display());
            self.show_message(messages::cannot_open_conf(&path));
        }
    }

    fn select_audio(self: Pin<&mut Self>, index: i32) {
        self.select_track(TrackKind::Audio, index);
    }

    fn select_subtitle(self: Pin<&mut Self>, index: i32) {
        self.select_track(TrackKind::Subtitle, index);
    }

    /// Applies the picked contrast to the current file only, and saves it for
    /// the file mpv has loaded, or removes it when it is the default
    /// (AC-PLAY-009.3 to 009.5).
    fn select_contrast(mut self: Pin<&mut Self>, index: i32) {
        let Some(picked) = pick(&self.contrast_default_value, index) else {
            return;
        };
        let contrast = match picked {
            ContrastPick::Choice(c) => Some(c),
            ContrastPick::Default => None,
        };
        self.as_mut().rust_mut().contrast = contrast;
        self.run(&set_command(&self.contrast_default_value, contrast));
        if let Some(path) = self.playing_path.clone() {
            self.as_mut().rust_mut().app_state.save_contrast(&path, contrast);
            self.as_mut().save_state();
        }
        self.publish_contrast();
    }

    fn set_volume(self: Pin<&mut Self>, value: f64) {
        self.run(&volume_command(value));
    }

    fn toggle_mute(self: Pin<&mut Self>) {
        self.run(&["cycle".into(), "mute".into()]);
    }

    fn toggle_adjustments(mut self: Pin<&mut Self>) {
        let on = !self.adjustments_open;
        self.as_mut().rust_mut().adjustments_open = on;
        self.adjustments_open_changed();
    }

    /// Applies one of the three adjustments to the current file only, and
    /// records it for the file mpv has loaded, or removes it when it equals
    /// the default (REQ-PLAY-010, AC-PLAY-010.1, 010.3).
    fn set_adjustment(self: Pin<&mut Self>, name: &QString, value: f64, snap: bool) {
        let Some(i) = adjustment_index(name) else {
            return;
        };
        let value = if snap { adjustments::snap(value) } else { adjustments::clamp(value) };
        self.apply_adjustment(i, value);
    }

    fn step_adjustment(self: Pin<&mut Self>, name: &QString, steps: i32) {
        let Some(i) = adjustment_index(name) else {
            return;
        };
        let value = adjustments::step(self.effective_adjustment(i), f64::from(steps));
        self.apply_adjustment(i, value);
    }

    /// The value in effect for `NAMES[i]`: the current file's saved value,
    /// or the default `mpv.conf` leaves it (AC-PLAY-010.2).
    fn effective_adjustment(&self, i: usize) -> f64 {
        [self.adjustments.brightness, self.adjustments.contrast, self.adjustments.gamma][i]
            .unwrap_or(self.adjust_defaults[i])
    }

    fn apply_adjustment(mut self: Pin<&mut Self>, i: usize, value: f64) {
        if value == self.effective_adjustment(i) {
            return;
        }
        // The value in effect for the current file, set exactly as
        // `select_contrast` sets the contrast.
        match i {
            0 => self.as_mut().rust_mut().adjustments.brightness = Some(value),
            1 => self.as_mut().rust_mut().adjustments.contrast = Some(value),
            _ => self.as_mut().rust_mut().adjustments.gamma = Some(value),
        }
        self.run(&adjustments::set_command(NAMES[i], value));
        // Recorded for the file mpv has loaded: a URL is never on Recent
        // files, so nothing is saved for it (AC-PLAY-010.3), and a value
        // back to its default is removed, so the file follows `mpv.conf`
        // for it again.
        if let Some(path) = self.playing_path.clone() {
            let mut saved = self.app_state.saved_adjustments(&path);
            match i {
                0 => saved.brightness = (value != self.adjust_defaults[0]).then_some(value),
                1 => saved.contrast = (value != self.adjust_defaults[1]).then_some(value),
                _ => saved.gamma = (value != self.adjust_defaults[2]).then_some(value),
            }
            self.as_mut().rust_mut().app_state.save_adjustments(&path, saved);
        }
        // No save here: the one Timer in Main.qml calls `save_adjustments`
        // once the user stops adjusting (AC-PLAY-010.4); the value in
        // memory rides every save that already happens.
        self.as_mut().rust_mut().adjustments_dirty = true;
        self.publish_adjustments();
    }

    /// Queues `state.json` when a picture adjustment is pending
    /// (AC-PLAY-010.4); the save timer calls it once the user stops.
    fn save_adjustments(mut self: Pin<&mut Self>) {
        if self.as_mut().rust_mut().adjustments_dirty {
            self.as_mut().rust_mut().adjustments_dirty = false;
            self.save_state();
        }
    }

    fn toggle_pause(mut self: Pin<&mut Self>) {
        for cmd in self.as_mut().rust_mut().state.toggle_commands() {
            self.run(&cmd);
        }
    }

    fn seek(self: Pin<&mut Self>, seconds: f64, exact: bool) {
        if self.state.seekable() {
            self.run(&seek_command(seconds, exact));
        }
    }

    fn toggle_fullscreen(self: Pin<&mut Self>) {
        let on = !self.fullscreen;
        self.apply_fullscreen(on);
    }

    fn exit_fullscreen(self: Pin<&mut Self>) {
        self.apply_fullscreen(false);
    }

    fn shutdown(mut self: Pin<&mut Self>) {
        if log::log_enabled!(log::Level::Debug)
            && let Some(mpv) = &self.mpv
        {
            for p in [
                "display-sync-active",
                "display-fps",
                "estimated-display-fps",
                "video-sync",
                "interpolation",
                "frame-drop-count",
                "decoder-frame-drop-count",
                "vo-delayed-frame-count",
                "mistimed-frame-count",
                "vsync-jitter",
            ] {
                log::debug!("{p} = {}", mpv.get_property_string(p).unwrap_or_default());
            }
        }
        // A volume or mute change may still be queued to this thread: take
        // both from mpv itself, so what is saved is what mpv has now.
        if let Some(mpv) = &self.mpv {
            let volume = mpv.get_property_string("volume").as_deref().and_then(parse_volume);
            let muted = mpv.get_property_string("mute").as_deref().and_then(parse_mute);
            let mut rust = self.as_mut().rust_mut();
            if volume.is_some() {
                rust.app_state.volume = volume;
            }
            if muted.is_some() {
                rust.app_state.muted = muted;
            }
        }
        // Also with no file open: the volume and mute are saved here too
        // (AC-PLAY-007.3).
        self.as_mut().file_stopped(false);
        let mut rust = self.as_mut().rust_mut();
        // The last state reaches the disk before Kinoteka exits.
        rust.saver.finish();
        #[cfg(target_os = "linux")]
        {
            rust.video = None;
        }
        if let Some(mpv) = rust.mpv.take() {
            mpv.shutdown();
        }
        #[cfg(windows)]
        {
            rust.host = None;
        }
    }

    fn apply_fullscreen(mut self: Pin<&mut Self>, on: bool) {
        if self.fullscreen == on {
            return;
        }
        self.as_mut().rust_mut().fullscreen = on;
        self.fullscreen_changed();
    }

    /// Linux: tags the video surface with the file's colour space and sets
    /// mpv's output targets to match (what `target-colorspace-hint` does in
    /// standalone mpv).
    #[cfg(target_os = "linux")]
    fn apply_video_color(mut self: Pin<&mut Self>) {
        let Some(mpv) = &self.mpv else { return };
        let mut color = surface_color(&VideoColor::from_mpv(|k| mpv.get_property_string(k)));
        // Tag first: if the compositor rejects the tag, the surface is left
        // untagged and mpv must output what that means (SDR), or the two
        // would disagree and colours would be badly wrong.
        let spec = VideoColorSpec::from(&color);
        let tagged = match self.as_mut().rust_mut().video.as_mut() {
            Some(video) => kinoteka_video_set_color(video.pin_mut(), &spec),
            None => false,
        };
        if tagged {
            log::info!("colour tag {color:?}: accepted by the compositor");
        } else {
            log::info!("colour tag {color:?}: rejected by the compositor; falling back to SDR output");
            color = SurfaceColor::untagged();
        }
        if let Some(mpv) = &self.mpv {
            for (name, value) in mpv_targets(&color) {
                if let Err(e) = mpv.set_property_string(name, &value) {
                    log::error!("{e}");
                }
            }
        }
    }

    /// The one route for opening a file (file dialog, command line,
    /// Previous/Next, auto-advance): it becomes the current file and starts
    /// playing, whatever the pause state of the file before (REQ-PLAY-002).
    /// The unpause is sent when the file has loaded (`handle_event`): sent
    /// now, it would reach the old file, which would play for a moment.
    ///
    /// The path is only made absolute: removing `..` as text would be wrong
    /// after a symbolic link on Linux (Windows removes it as the OS does).
    ///
    /// The file playing is stopped first, so its position is saved; the new
    /// one goes to the top of Recent files and starts at its saved position
    /// (REQ-PLAY-004, REQ-PLAY-005). Reopening the file that is playing
    /// restarts it where it is.
    fn open_path(mut self: Pin<&mut Self>, path: PathBuf) {
        // A document-portal path becomes the real one, so the folder list,
        // Recent files and the saved position use it (AC-PKG-005.3).
        #[cfg(target_os = "linux")]
        let path = crate::bridge::portal::host_path(path);
        let path = std::path::absolute(&path).unwrap_or(path);
        self.as_mut().record_stop(false);
        let start = self.app_state.resume_position(&path);
        let contrast = self.app_state.saved_contrast(&path);
        let adjustments = self.app_state.saved_adjustments(&path);
        self.as_mut().rust_mut().app_state.opened(&path);
        self.as_mut().save_state();
        self.as_mut().refresh_recent();
        self.load(path, start, contrast, adjustments);
    }

    /// Asks mpv to play `path` (a local file or a URL) from `start` with
    /// `contrast` and the picture adjustments, and makes it the current
    /// file. A command mpv rejects at
    /// once is reported as a file that can't be played.
    fn load(
        mut self: Pin<&mut Self>,
        path: PathBuf,
        start: Option<f64>,
        contrast: Option<Contrast>,
        adjustments: SavedAdjustments,
    ) {
        let cmd = loadfile_command(path.as_os_str(), start, contrast, &adjustments);
        log::debug!("command {cmd:?}");
        let args: Vec<&OsStr> = cmd.iter().map(|a| a.as_os_str()).collect();
        let sent = self.mpv.as_ref().map(|mpv| mpv.command_os_int(&args, "playlist_entry_id"));
        self.as_mut().set_current_path(path.clone());
        match sent {
            Some(Ok(entry)) => {
                if entry.is_none() {
                    log::warn!("mpv didn't say which playlist entry {} is", path.display());
                }
                let mut rust = self.as_mut().rust_mut();
                if let Some(entry) = entry {
                    rust.requests.push((entry, path.clone()));
                }
                rust.requested_path = Some(path);
                rust.state.start_loading(entry);
                // The loadfile option applies it (AC-PLAY-009.6); the saved
                // picture adjustments ride the same options (AC-PLAY-010.1).
                rust.contrast = contrast;
                rust.adjustments = adjustments;
                self.as_mut().publish_contrast();
                self.as_mut().publish_adjustments();
                // The old file's tracks are gone: a pick now must not reach
                // the new file with the old file's id (AC-PLAY-006.6). Its
                // own tracks follow as mpv reports them.
                self.as_mut().refresh_tracks(false);
                self.as_mut().set_tracks_loading(true);
            }
            // No events will follow: it failed as a file does (AC-PLAY-002.2).
            // The file before goes on playing, and its positions stay its own.
            Some(Err(e)) => {
                log::error!("can't play {}: {e}", path.display());
                self.as_mut().update_neighbours();
                self.show_message(messages::cannot_play(&path, &e.to_string()));
            }
            None => {}
        }
    }

    /// Records that the current file stopped where mpv last reported it, and
    /// saves `state.json` (REQ-PLAY-004). `at_end`: it played to the end.
    fn file_stopped(mut self: Pin<&mut Self>, at_end: bool) {
        self.as_mut().record_stop(at_end);
        self.save_state();
    }

    /// Records the position and the tracks of the file mpv has loaded in
    /// Recent files, without saving (REQ-PLAY-004, AC-PLAY-006.7).
    fn record_stop(self: Pin<&mut Self>, at_end: bool) {
        let mut rust = self.rust_mut();
        let rust = &mut *rust;
        let s = &rust.state;
        let (Some(path), true) = (&rust.playing_path, s.has_file) else {
            return;
        };
        if let Some(position) = s.position {
            rust.app_state.stopped(path, position, s.duration, at_end || s.eof);
        }
        rust.app_state.save_tracks(path, active_choice(&rust.audio_menu), active_choice(&rust.subtitle_menu));
    }

    /// Switches the file that has just loaded to its saved tracks, where it
    /// still has them (AC-PLAY-006.8, 006.9). The menus follow when mpv
    /// reports the change.
    fn restore_tracks(&self) {
        let Some(path) = &self.playing_path else {
            return;
        };
        let (audio, subtitle) = self.app_state.saved_tracks(path);
        let commands = [
            restore_command(TrackKind::Audio, &self.audio_menu, audio),
            restore_command(TrackKind::Subtitle, &self.subtitle_menu, subtitle),
        ];
        for cmd in commands.into_iter().flatten() {
            log::debug!("restoring a saved track: {cmd:?}");
            self.run(&cmd);
        }
    }

    /// Queues `state.json` to be written; playback goes on if it can't be
    /// (AC-PLAY-004.6).
    fn save_state(mut self: Pin<&mut Self>) {
        self.saver.save(&self.app_state);
        self.as_mut().rust_mut().last_save = Instant::now();
    }

    /// Makes `path` the current file, and the window title and the file
    /// name follow it (AC-UI-006.1, AC-UI-002.12).
    fn set_current_path(mut self: Pin<&mut Self>, path: PathBuf) {
        let title = QString::from(&messages::window_title(Some(&path)));
        let name = QString::from(&messages::file_name(Some(&path)));
        self.as_mut().rust_mut().current_path = Some(path);
        if title != self.window_title {
            self.as_mut().rust_mut().window_title = title;
            self.as_mut().window_title_changed();
        }
        if name != self.file_name {
            self.as_mut().rust_mut().file_name = name;
            self.as_mut().file_name_changed();
        }
    }

    /// A file mpv opened itself (dropped on its window, a playlist entry)
    /// becomes the current file too (REQ-PLAY-002). A local file also goes on
    /// Recent files and starts at its saved position (REQ-PLAY-004,
    /// REQ-PLAY-005); a URL doesn't.
    fn mpv_opened(mut self: Pin<&mut Self>, path: String) {
        let url = is_url(&path);
        let path = PathBuf::from(path);
        self.as_mut().set_current_path(path.clone());
        // It loaded without Kinoteka's loadfile options: its saved contrast
        // applies from now (AC-PLAY-009.6). mpv has already put back the
        // previous file's per-file value.
        let contrast = if url { None } else { self.app_state.saved_contrast(&path) };
        self.as_mut().rust_mut().contrast = contrast;
        if contrast.is_some() {
            self.run(&set_command(&self.contrast_default_value, contrast));
        }
        self.as_mut().publish_contrast();
        // Its saved picture adjustments apply from now too (AC-PLAY-010.1);
        // mpv has already put back the previous file's per-file values. A
        // URL gets none, as its contrast.
        let adjustments = if url { SavedAdjustments::default() } else { self.app_state.saved_adjustments(&path) };
        self.as_mut().rust_mut().adjustments = adjustments;
        for (i, name) in NAMES.iter().enumerate() {
            if let Some(value) = [adjustments.brightness, adjustments.contrast, adjustments.gamma][i] {
                self.run(&adjustments::set_command(name, value));
            }
        }
        self.as_mut().publish_adjustments();
        if url {
            return;
        }
        if let Some(start) = self.app_state.resume_position(&path) {
            self.run(&seek_command(start, true));
        }
        self.as_mut().rust_mut().app_state.opened(&path);
        self.as_mut().rust_mut().playing_path = Some(path);
        self.as_mut().save_state();
        self.refresh_recent();
    }

    /// Switches to entry `index` of `kind`'s menu, or to none for -1
    /// (AC-PLAY-006.3). The menu follows when mpv reports the change.
    fn select_track(&self, kind: TrackKind, index: i32) {
        let menu = match kind {
            TrackKind::Audio => &self.audio_menu,
            TrackKind::Subtitle => &self.subtitle_menu,
        };
        let id = match usize::try_from(index) {
            Ok(i) => match menu.ids.get(i) {
                Some(id) => Some(*id),
                None => return,
            },
            Err(_) if index == -1 => None,
            Err(_) => return,
        };
        self.run(&select_command(kind, id));
    }

    /// Reads the current file's tracks from mpv and publishes both menus.
    /// `loaded`: false when the file ended, so both are empty
    /// (AC-PLAY-006.5).
    fn refresh_tracks(mut self: Pin<&mut Self>, loaded: bool) {
        let tracks = match (&self.mpv, loaded) {
            (Some(mpv), true) => read_tracks(|name| mpv.get_property_string(name)),
            _ => Vec::new(),
        };
        let audio = menu(&tracks, TrackKind::Audio);
        let subtitle = menu(&tracks, TrackKind::Subtitle);
        if audio != self.audio_menu || subtitle != self.subtitle_menu {
            log::debug!("audio tracks {:?}, active {}", audio.labels, audio.active);
            log::debug!("subtitle tracks {:?}, active {}", subtitle.labels, subtitle.active);
        }
        let list = |m: &TrackMenu| m.labels.iter().map(|l| QString::from(l.as_str())).collect::<QStringList>();
        if audio.labels != self.audio_menu.labels {
            self.as_mut().rust_mut().audio_tracks = list(&audio);
            self.as_mut().audio_tracks_changed();
        }
        if audio.active != self.audio_index {
            self.as_mut().rust_mut().audio_index = audio.active;
            self.as_mut().audio_index_changed();
        }
        if subtitle.labels != self.subtitle_menu.labels {
            self.as_mut().rust_mut().subtitle_tracks = list(&subtitle);
            self.as_mut().subtitle_tracks_changed();
        }
        if subtitle.active != self.subtitle_index {
            self.as_mut().rust_mut().subtitle_index = subtitle.active;
            self.as_mut().subtitle_index_changed();
        }
        let mut rust = self.as_mut().rust_mut();
        rust.audio_menu = audio;
        rust.subtitle_menu = subtitle;
    }

    /// Publishes the Contrast entry marked for the current file.
    fn publish_contrast(mut self: Pin<&mut Self>) {
        let index = active_index(&self.contrast_default_value, self.contrast);
        if index != self.contrast_index {
            self.as_mut().rust_mut().contrast_index = index;
            self.contrast_index_changed();
        }
    }

    /// Publishes the three picture adjustments in effect for the current
    /// file: the values in memory, not a re-read of what is saved, so a
    /// URL's drag does not jump back to the default while mpv keeps the
    /// new value.
    fn publish_adjustments(mut self: Pin<&mut Self>) {
        let values = [self.effective_adjustment(0), self.effective_adjustment(1), self.effective_adjustment(2)];
        if values[0] != self.adjust_brightness {
            self.as_mut().rust_mut().adjust_brightness = values[0];
            self.as_mut().adjust_brightness_changed();
        }
        if values[1] != self.adjust_contrast {
            self.as_mut().rust_mut().adjust_contrast = values[1];
            self.as_mut().adjust_contrast_changed();
        }
        if values[2] != self.adjust_gamma {
            self.as_mut().rust_mut().adjust_gamma = values[2];
            self.as_mut().adjust_gamma_changed();
        }
    }

    /// Shows a message window (REQ-PLAY-008); the caller logs it.
    fn show_message(self: Pin<&mut Self>, message: Message) {
        self.error_occurred(QString::from(&message.title), QString::from(&message.text));
    }

    fn refresh_recent(mut self: Pin<&mut Self>) {
        let list = recent_list(&self.app_state);
        if list != self.recent_files {
            self.as_mut().rust_mut().recent_files = list;
            self.recent_files_changed();
        }
    }

    /// Reads the current file's folder again and publishes whether Previous
    /// and Next have a file to go to (AC-PLAY-002.3).
    fn update_neighbours(mut self: Pin<&mut Self>) -> Neighbours {
        let n = self.current_path.as_deref().map(neighbours).unwrap_or_default();
        self.as_mut().set_has_previous(n.previous.is_some());
        self.as_mut().set_has_next(n.next.is_some());
        n
    }

    fn run(&self, cmd: &[String]) {
        log::debug!("command {cmd:?}");
        if let Some(mpv) = &self.mpv {
            let args: Vec<&str> = cmd.iter().map(String::as_str).collect();
            if let Err(e) = mpv.command(&args) {
                log::error!("{e}");
            }
        }
    }

    fn handle_event(mut self: Pin<&mut Self>, e: MpvEvent) {
        if let MpvEvent::Log { level, prefix, text } = &e {
            return log::log!(log_level(level), "mpv [{prefix}] {text}");
        }
        log::debug!("event {e:?}");
        if let MpvEvent::EndFile { error: Some(err), entry } = &e {
            let path = ended_file(*entry, &self.requests, self.playing_path.as_deref(), self.current_path.as_deref())
                .map(Path::to_path_buf)
                .unwrap_or_default();
            log::error!("can't play {}: {err}", path.display());
            self.as_mut().show_message(messages::cannot_play(&path, err));
        }
        if e == MpvEvent::VideoReconfig
            && let Some(mpv) = &self.mpv
        {
            log::info!("hwdec-current = {}", mpv.get_property_string("hwdec-current").unwrap_or_default());
        }
        #[cfg(target_os = "linux")]
        if e == MpvEvent::VideoReconfig {
            self.as_mut().apply_video_color();
        }
        // AppState follows what mpv has; the saves a file stop, the 30 s save
        // and shutdown already do write it (REQ-PLAY-007).
        match e {
            MpvEvent::Volume(v) => {
                self.as_mut().rust_mut().app_state.volume = Some(v);
                let v = slider_volume(v);
                if v != self.volume {
                    self.as_mut().rust_mut().volume = v;
                    self.as_mut().volume_changed();
                }
                return;
            }
            MpvEvent::Mute(m) => {
                self.as_mut().rust_mut().app_state.muted = Some(m);
                if m != self.muted {
                    self.as_mut().rust_mut().muted = m;
                    self.as_mut().muted_changed();
                }
                return;
            }
            _ => {}
        }
        // No key bindings send messages any more: Qt handles input (D-3.1).
        if let MpvEvent::ClientMessage(_) = &e {
            return;
        }
        // mpv ended the file itself (a file dropped on its window, a playlist
        // entry): it stopped where it was (REQ-PLAY-004).
        // A file Kinoteka replaced was recorded in `open_path`.
        if matches!(e, MpvEvent::EndFile { .. }) {
            if !self.state.is_loading() {
                self.as_mut().file_stopped(false);
            }
            self.as_mut().rust_mut().playing_path = None;
        }
        if e == MpvEvent::FileLoaded {
            match self.state.load_kind() {
                LoadKind::Requested => {
                    let mut rust = self.as_mut().rust_mut();
                    rust.playing_path = rust.requested_path.take();
                }
                // mpv is about to replace it with the file asked for last:
                // nothing is recorded for it.
                LoadKind::Superseded => log::debug!("a file asked for before the last one loaded; waiting"),
                LoadKind::Own => {
                    if let Some(path) = self.mpv.as_ref().and_then(|mpv| mpv.get_property_string("path")) {
                        self.as_mut().mpv_opened(path);
                    }
                }
            }
        }
        let ended = self.as_mut().rust_mut().state.apply(&e);
        // The tracks follow mpv; a file that ended has none (AC-PLAY-006.5).
        // mpv may report them before or after the file has loaded.
        match e {
            // While a file Kinoteka asked for loads, mpv may still list the
            // old file's tracks; the new ones are read once it has loaded.
            MpvEvent::TracksChanged | MpvEvent::FileLoaded if !self.state.is_loading() => {
                self.as_mut().refresh_tracks(true)
            }
            MpvEvent::EndFile { .. } => self.as_mut().refresh_tracks(false),
            _ => {}
        }
        // A file that has loaded starts with its saved tracks; the menus were
        // just read, so they are this file's (AC-PLAY-006.8).
        if e == MpvEvent::FileLoaded && !self.state.is_loading() {
            self.restore_tracks();
        }
        if !self.state.is_loading() {
            let mut rust = self.as_mut().rust_mut();
            rust.requested_path = None;
            rust.requests.clear();
        }
        // While a file plays, its position is saved every 30 s (AC-PLAY-004.2).
        if matches!(e, MpvEvent::TimePos(Some(_)))
            && self.state.has_file
            && !self.state.paused
            && due_for_save(self.last_save, Instant::now())
        {
            self.as_mut().file_stopped(false);
        }
        // The file asked for starts playing (REQ-PLAY-002).
        for cmd in self.as_mut().rust_mut().state.take_load_commands() {
            self.run(&cmd);
        }
        let s = self.state.clone();
        self.as_mut().set_position(s.position.unwrap_or(0.0));
        self.as_mut().set_duration(s.duration.unwrap_or(0.0));
        self.as_mut().set_paused(s.paused);
        self.as_mut().set_has_file(s.has_file);
        if self.welcome && s.played {
            self.as_mut().end_welcome();
        }
        self.as_mut().set_tracks_loading(s.is_loading());
        self.as_mut().set_seekable(s.seekable());
        self.as_mut().set_time_text(QString::from(&s.time_text()));
        // A failed file stays the current file and keeps its neighbours
        // (AC-PLAY-002.2, AC-PLAY-003.3).
        if matches!(e, MpvEvent::FileLoaded | MpvEvent::EndFile { error: Some(_), .. }) {
            self.as_mut().update_neighbours();
        }
        // The end of a file is a stop: it is finished (AC-PLAY-004.3).
        if ended {
            self.as_mut().file_stopped(true);
        }
        // Auto-advance (REQ-PLAY-003); after the last file, stay on its last frame.
        if ended && let Some(next) = self.as_mut().update_neighbours().next {
            self.open_path(next);
        }
    }
}

impl qobject::Player {
    /// The first file has loaded: the welcome screen goes for good
    /// (REQ-UI-009).
    fn end_welcome(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().welcome = false;
        self.as_mut().welcome_changed();
        self.as_mut().show_video();
    }

    /// Shows the native video window, hidden since it was created.
    #[allow(unused_mut)]
    fn show_video(mut self: Pin<&mut Self>) {
        #[cfg(windows)]
        if let Some(host) = &self.host {
            host.show();
        }
        #[cfg(target_os = "linux")]
        if let Some(video) = self.as_mut().rust_mut().video.as_mut() {
            kinoteka_video_show(video.pin_mut());
        }
    }
}

/// Recent files as QML gets them: full paths, newest first.
fn strings(list: &QStringList) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

/// The place of the adjustment `name` in [`NAMES`]; an unknown name is none,
/// and its change does nothing.
fn adjustment_index(name: &QString) -> Option<usize> {
    let name = name.to_string();
    NAMES.iter().position(|n| *n == name)
}

fn recent_list(state: &AppState) -> QStringList {
    state.recent_paths().iter().map(|p| QString::from(&*p.to_string_lossy())).collect()
}
