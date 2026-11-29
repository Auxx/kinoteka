//! The `Player` QML element: mirrors mpv state into QML and forwards commands.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("window_id.h");
        type QQuickItem;
        unsafe fn kinoteka_window_id(item: *mut QQuickItem) -> u64;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i32, initial_screen, READ, CONSTANT)]
        #[qproperty(bool, fs_controls_osc, READ, CONSTANT)]
        type Player = super::PlayerRust;

        /// Creates the video child window inside `item`'s window and starts mpv.
        #[qinvokable]
        unsafe fn attach_video(self: Pin<&mut Player>, item: *mut QQuickItem);

        /// Places the video window, in logical coordinates of the main window.
        #[qinvokable]
        fn set_video_rect(self: Pin<&mut Player>, x: f64, y: f64, w: f64, h: f64, dpr: f64);

        /// Opens a `file:` URL from the file dialog.
        #[qinvokable]
        fn open_url(self: Pin<&mut Player>, url: &QString);
    }

    impl cxx_qt::Threading for Player {}
}

use std::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

use crate::cli::{FsControls, options};
use crate::geometry::physical_rect;
use crate::mpv::config::{mpv_keybindings, mpv_options};
use crate::mpv::{Mpv, MpvEvent};
use crate::paths::url_to_path;
use crate::video_host::VideoHost;

pub struct PlayerRust {
    initial_screen: i32,
    fs_controls_osc: bool,
    // Field order matters: mpv must shut down before its window goes away.
    mpv: Option<Mpv>,
    host: Option<VideoHost>,
}

impl Default for PlayerRust {
    fn default() -> Self {
        let o = options();
        Self {
            initial_screen: o.screen.map_or(-1, |s| s as i32),
            fs_controls_osc: o.fs_controls == FsControls::Osc,
            mpv: None,
            host: None,
        }
    }
}

impl Drop for PlayerRust {
    fn drop(&mut self) {
        if let Some(mpv) = self.mpv.take() {
            mpv.shutdown();
        }
        self.host = None;
    }
}

impl qobject::Player {
    unsafe fn attach_video(mut self: Pin<&mut Self>, item: *mut qobject::QQuickItem) {
        if self.mpv.is_some() {
            return;
        }
        // SAFETY: QML passes a live item.
        let parent = unsafe { qobject::kinoteka_window_id(item) };
        if parent == 0 {
            eprintln!("kinoteka: video item has no window");
            return;
        }
        let host = match VideoHost::new(parent) {
            Ok(h) => h,
            Err(e) => return eprintln!("kinoteka: {e}"),
        };

        let wid = host.hwnd().to_string();
        let mut opts = mpv_options(options().fs_controls);
        opts.push(("wid", &wid));
        let mpv = match Mpv::new(&opts) {
            Ok(m) => m,
            Err(e) => return eprintln!("kinoteka: {e}"),
        };
        for (key, cmd) in mpv_keybindings() {
            if let Err(e) = mpv.command(&["keybind", key, cmd]) {
                eprintln!("kinoteka: {e}");
            }
        }
        for p in ["mpv-version", "ffmpeg-version"] {
            eprintln!("kinoteka: {p} = {}", mpv.get_property_string(p).unwrap_or_default());
        }

        let qt_thread = self.qt_thread();
        mpv.start_events(move |e| {
            let _ = qt_thread.queue(move |player| player.handle_event(e));
        });

        let file = options().file.clone();
        {
            let mut rust = self.as_mut().rust_mut();
            rust.host = Some(host);
            rust.mpv = Some(mpv);
        }
        if let Some(f) = file {
            self.load(&f);
        }
    }

    fn set_video_rect(self: Pin<&mut Self>, x: f64, y: f64, w: f64, h: f64, dpr: f64) {
        if let Some(host) = &self.host {
            host.set_rect(physical_rect(x, y, w, h, dpr));
        }
    }

    fn open_url(self: Pin<&mut Self>, url: &QString) {
        match url_to_path(&url.to_string()) {
            Ok(path) => self.load(&path),
            Err(e) => eprintln!("kinoteka: {e}"),
        }
    }

    fn load(&self, path: &str) {
        if let Some(mpv) = &self.mpv {
            if let Err(e) = mpv.command(&["loadfile", path, "replace"]) {
                eprintln!("kinoteka: {e}");
            }
        }
    }

    fn handle_event(self: Pin<&mut Self>, e: MpvEvent) {
        eprintln!("kinoteka: event {e:?}");
    }
}
