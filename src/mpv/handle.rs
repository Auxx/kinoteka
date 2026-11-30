//! Safe wrapper around an mpv client handle, plus an event thread.

use std::ffi::{CStr, CString, OsStr, c_char};
use std::sync::Mutex;
use std::thread::JoinHandle;

use super::ffi::*;

/// Events the app cares about, decoded from mpv's event queue.
#[derive(Debug, Clone, PartialEq)]
pub enum MpvEvent {
    TimePos(Option<f64>),
    Duration(Option<f64>),
    Pause(bool),
    EofReached(bool),
    /// mpv starts opening the playlist entry `entry`; a `FileLoaded` that
    /// follows is that entry's.
    StartFile {
        entry: i64,
    },
    FileLoaded,
    /// The playlist entry `entry` ended: replaced, stopped, or failed with
    /// `error`.
    EndFile {
        error: Option<String>,
        entry: i64,
    },
    ClientMessage(Vec<String>),
    /// The video output was (re)configured; mpv's window exists now.
    VideoReconfig,
    /// `track-list`, `aid` or `sid` changed: the tracks or the active one
    /// (REQ-PLAY-006). Read them with `track-list/...`.
    TracksChanged,
    /// mpv's `volume`, which can go above 100 up to `volume-max`
    /// (REQ-PLAY-007).
    Volume(f64),
    /// mpv's `mute`.
    Mute(bool),
    /// A message from mpv's own log at warning level or above, such as a bad
    /// line in `mpv.conf` (AC-CONF-003.2). `level` is mpv's name for it.
    Log {
        level: String,
        prefix: String,
        text: String,
    },
    Shutdown,
}

/// The `log` level for one of mpv's log levels (`fatal`, `error`, `warn`,
/// ...).
pub fn log_level(mpv_level: &str) -> log::Level {
    match mpv_level {
        "fatal" | "error" => log::Level::Error,
        "warn" => log::Level::Warn,
        "info" => log::Level::Info,
        _ => log::Level::Debug,
    }
}

/// The level of mpv's own log messages passed on as [`MpvEvent::Log`].
const LOG_LEVEL: &str = "warn";

struct RawHandle(*mut mpv_handle);
// SAFETY: the mpv client API is thread-safe for a single handle.
unsafe impl Send for RawHandle {}
unsafe impl Sync for RawHandle {}

pub struct Mpv {
    ctx: RawHandle,
    events: Mutex<Option<JoinHandle<()>>>,
}

fn cstr(s: &str) -> CString {
    CString::new(s).expect("mpv strings must not contain NUL")
}

/// An argument for mpv. Linux: the bytes as they are, so a file name that
/// isn't UTF-8 still opens. Windows: UTF-8, which is what mpv takes there;
/// only a name that isn't valid UTF-16 (allowed, but nothing makes them)
/// can't be passed.
fn os_cstr(s: &OsStr) -> CString {
    #[cfg(unix)]
    let bytes = std::os::unix::ffi::OsStrExt::as_bytes(s).to_vec();
    #[cfg(windows)]
    let bytes = s.to_string_lossy().into_owned().into_bytes();
    CString::new(bytes).expect("mpv strings must not contain NUL")
}

fn err_str(code: i32) -> String {
    // SAFETY: mpv_error_string returns a static string for any code.
    unsafe { CStr::from_ptr(mpv_error_string(code)) }.to_string_lossy().into_owned()
}

fn check(code: i32, what: &str) -> Result<(), String> {
    if code < 0 { Err(format!("{what}: {}", err_str(code))) } else { Ok(()) }
}

impl Mpv {
    /// Creates a handle, sets `options` before initialisation, initialises it.
    /// mpv's messages at warning level and above, from initialisation on,
    /// arrive as [`MpvEvent::Log`] once [`Mpv::start_events`] runs.
    pub fn new(options: &[(&str, &str)]) -> Result<Mpv, String> {
        // SAFETY: plain constructor; null means failure.
        let ctx = unsafe { mpv_create() };
        if ctx.is_null() {
            return Err("mpv_create failed".into());
        }
        let mpv = Mpv { ctx: RawHandle(ctx), events: Mutex::new(None) };
        for (k, v) in options {
            // SAFETY: valid handle and NUL-terminated strings.
            let rc = unsafe { mpv_set_option_string(ctx, cstr(k).as_ptr(), cstr(v).as_ptr()) };
            check(rc, &format!("option {k}={v}"))?;
        }
        // SAFETY: valid handle and NUL-terminated string.
        check(unsafe { mpv_request_log_messages(ctx, cstr(LOG_LEVEL).as_ptr()) }, "mpv_request_log_messages")?;
        // SAFETY: valid, not yet initialised handle.
        check(unsafe { mpv_initialize(ctx) }, "mpv_initialize")?;
        Ok(mpv)
    }

    /// The raw `mpv_handle*`, for the C++ render context (Linux).
    pub fn raw(&self) -> usize {
        self.ctx.0 as usize
    }

    pub fn command(&self, args: &[&str]) -> Result<(), String> {
        let args: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
        self.command_os(&args)
    }

    /// Like [`Mpv::command`], for arguments that are file paths, which need
    /// not be text: on Linux mpv gets the name's bytes as they are.
    pub fn command_os(&self, args: &[&OsStr]) -> Result<(), String> {
        let owned: Vec<CString> = args.iter().map(|a| os_cstr(a)).collect();
        let mut ptrs: Vec<*const c_char> = owned.iter().map(|c| c.as_ptr()).collect();
        ptrs.push(std::ptr::null());
        // SAFETY: NULL-terminated array of valid strings that outlive the call.
        check(unsafe { mpv_command(self.ctx.0, ptrs.as_mut_ptr()) }, &format!("command {args:?}"))
    }

    /// Like [`Mpv::command_os`], and returns the integer field `key` of the
    /// map the command returns (`playlist_entry_id` for `loadfile`), or
    /// `None` when the result has no such field.
    pub fn command_os_int(&self, args: &[&OsStr], key: &str) -> Result<Option<i64>, String> {
        let owned: Vec<CString> = args.iter().map(|a| os_cstr(a)).collect();
        let mut ptrs: Vec<*const c_char> = owned.iter().map(|c| c.as_ptr()).collect();
        ptrs.push(std::ptr::null());
        let mut node = std::mem::MaybeUninit::<mpv_node>::zeroed();
        // SAFETY: NULL-terminated array of valid strings that outlive the
        // call; `node` is written by mpv (MPV_FORMAT_NONE on error).
        let rc = unsafe { mpv_command_ret(self.ctx.0, ptrs.as_mut_ptr(), node.as_mut_ptr()) };
        check(rc, &format!("command {args:?}"))?;
        // SAFETY: mpv filled the node on success.
        let mut node = unsafe { node.assume_init() };
        // SAFETY: a node mpv returned, read before it is freed.
        let value = unsafe { map_int(&node, key) };
        // SAFETY: the node's contents were allocated by mpv.
        unsafe { mpv_free_node_contents(&mut node) };
        Ok(value)
    }

    pub fn set_property_string(&self, name: &str, value: &str) -> Result<(), String> {
        // SAFETY: valid handle and strings.
        let rc = unsafe { mpv_set_property_string(self.ctx.0, cstr(name).as_ptr(), cstr(value).as_ptr()) };
        check(rc, &format!("set {name}={value}"))
    }

    pub fn get_property_string(&self, name: &str) -> Option<String> {
        // SAFETY: valid handle; result must be freed with mpv_free.
        unsafe {
            let p = mpv_get_property_string(self.ctx.0, cstr(name).as_ptr());
            if p.is_null() {
                return None;
            }
            let s = CStr::from_ptr(p).to_string_lossy().into_owned();
            mpv_free(p.cast());
            Some(s)
        }
    }

    /// Observes the playback properties and starts a thread that decodes
    /// events and passes them to `on_event` until mpv shuts down.
    ///
    /// Each property in `guarded` keeps the value it has now: when something
    /// inside mpv changes it (a profile applied through `profile-cond`), the
    /// thread sets it back and logs a warning (AC-CONF-004.6).
    pub fn start_events(&self, guarded: &[&str], mut on_event: impl FnMut(MpvEvent) + Send + 'static) {
        for (id, name, fmt) in [
            (1, "time-pos", MPV_FORMAT_DOUBLE),
            (2, "duration", MPV_FORMAT_DOUBLE),
            (3, "pause", MPV_FORMAT_FLAG),
            (4, "eof-reached", MPV_FORMAT_FLAG),
            // Change notifications only: the tracks are read on demand.
            (5, "track-list", MPV_FORMAT_NONE),
            (6, "aid", MPV_FORMAT_NONE),
            (7, "sid", MPV_FORMAT_NONE),
            (8, "volume", MPV_FORMAT_DOUBLE),
            (9, "mute", MPV_FORMAT_FLAG),
        ] {
            // SAFETY: valid handle and name.
            unsafe { mpv_observe_property(self.ctx.0, id, cstr(name).as_ptr(), fmt) };
        }
        let mut kept = Vec::new();
        for name in guarded {
            let Some(value) = self.get_property_string(name) else {
                log::warn!("can't read {name}; it isn't kept");
                continue;
            };
            let id = GUARD_ID + kept.len() as u64;
            // SAFETY: valid handle and name.
            unsafe { mpv_observe_property(self.ctx.0, id, cstr(name).as_ptr(), MPV_FORMAT_STRING) };
            kept.push((cstr(name), value));
        }
        let ctx = RawHandle(self.ctx.0);
        let thread = std::thread::spawn(move || {
            let ctx = ctx;
            loop {
                // SAFETY: the handle stays alive until this thread is joined.
                let ev = unsafe { &*mpv_wait_event(ctx.0, -1.0) };
                // SAFETY: `ev` was just returned by mpv_wait_event on `ctx`.
                if unsafe { keep_guarded(ctx.0, ev, &kept) } {
                    continue;
                }
                if let Some(e) = unsafe { decode(ev) } {
                    let done = e == MpvEvent::Shutdown;
                    on_event(e);
                    if done {
                        break;
                    }
                }
            }
        });
        *self.events.lock().unwrap() = Some(thread);
    }

    /// Stops playback, waits for the event thread and destroys the handle.
    pub fn shutdown(self) {
        let thread = self.events.lock().unwrap().take();
        if let Some(t) = thread {
            let _ = self.command(&["quit"]);
            // SAFETY: valid handle; wakes the event thread if it is waiting.
            unsafe { mpv_wakeup(self.ctx.0) };
            let _ = t.join();
        }
        // Drop runs mpv_terminate_destroy.
    }
}

impl Drop for Mpv {
    fn drop(&mut self) {
        // SAFETY: no thread uses the handle any more (joined in `shutdown`,
        // or never started).
        unsafe { mpv_terminate_destroy(self.ctx.0) };
    }
}

/// The first `reply_userdata` of guarded properties; lower ones are the
/// playback properties.
const GUARD_ID: u64 = 100;

/// If `ev` is a change of a guarded property in `kept` (name, value) away from
/// its value, sets it back. Returns true when `ev` was a guarded property's.
///
/// # Safety
/// `ctx` must be a live handle and `ev` come from `mpv_wait_event` on it.
unsafe fn keep_guarded(ctx: *mut mpv_handle, ev: &mpv_event, kept: &[(CString, String)]) -> bool {
    if ev.event_id != MPV_EVENT_PROPERTY_CHANGE || ev.reply_userdata < GUARD_ID {
        return false;
    }
    let Some((name, value)) = kept.get((ev.reply_userdata - GUARD_ID) as usize) else { return false };
    unsafe {
        let p = &*(ev.data as *const mpv_event_property);
        if p.format != MPV_FORMAT_STRING {
            return true;
        }
        let now = CStr::from_ptr(*(p.data as *const *const c_char)).to_string_lossy();
        if now != *value {
            let name_str = name.to_string_lossy();
            log::warn!("{name_str} was changed to {now} by a profile; Kinoteka sets it back to {value}");
            let rc = mpv_set_property_string(ctx, name.as_ptr(), cstr(value).as_ptr());
            if let Err(e) = check(rc, &format!("set {name_str}={value}")) {
                log::warn!("{e}");
            }
        }
    }
    true
}

/// The integer field `key` of the map `node`, if it is one and has it.
///
/// # Safety
/// `node` must be a node mpv returned, not yet freed.
unsafe fn map_int(node: &mpv_node, key: &str) -> Option<i64> {
    if node.format != MPV_FORMAT_NODE_MAP {
        return None;
    }
    unsafe {
        let list = &*node.u.list;
        (0..usize::try_from(list.num).unwrap_or(0)).find_map(|i| {
            let k = CStr::from_ptr(*list.keys.add(i));
            let v = &*list.values.add(i);
            // Read the union only when it holds an int64.
            if k.to_bytes() == key.as_bytes() && v.format == MPV_FORMAT_INT64 { Some(v.u.int64) } else { None }
        })
    }
}

/// Decodes one raw event. Returns `None` for events the app ignores.
///
/// # Safety
/// `ev` must come from `mpv_wait_event` and be used before the next call.
unsafe fn decode(ev: &mpv_event) -> Option<MpvEvent> {
    unsafe {
        match ev.event_id {
            MPV_EVENT_SHUTDOWN => Some(MpvEvent::Shutdown),
            MPV_EVENT_START_FILE => {
                let sf = &*(ev.data as *const mpv_event_start_file);
                Some(MpvEvent::StartFile { entry: sf.playlist_entry_id })
            }
            MPV_EVENT_FILE_LOADED => Some(MpvEvent::FileLoaded),
            MPV_EVENT_VIDEO_RECONFIG => Some(MpvEvent::VideoReconfig),
            MPV_EVENT_LOG_MESSAGE => {
                let m = &*(ev.data as *const mpv_event_log_message);
                let s = |p: *const c_char| CStr::from_ptr(p).to_string_lossy().into_owned();
                Some(MpvEvent::Log { level: s(m.level), prefix: s(m.prefix), text: s(m.text).trim_end().to_owned() })
            }
            MPV_EVENT_END_FILE => {
                let ef = &*(ev.data as *const mpv_event_end_file);
                let error = (ef.reason == MPV_END_FILE_REASON_ERROR).then(|| err_str(ef.error));
                Some(MpvEvent::EndFile { error, entry: ef.playlist_entry_id })
            }
            MPV_EVENT_CLIENT_MESSAGE => {
                let m = &*(ev.data as *const mpv_event_client_message);
                let args = (0..m.num_args as usize)
                    .map(|i| CStr::from_ptr(*m.args.add(i)).to_string_lossy().into_owned())
                    .collect();
                Some(MpvEvent::ClientMessage(args))
            }
            MPV_EVENT_PROPERTY_CHANGE => {
                let p = &*(ev.data as *const mpv_event_property);
                let name = CStr::from_ptr(p.name).to_bytes();
                let double = || (p.format == MPV_FORMAT_DOUBLE).then(|| *(p.data as *const f64));
                let flag = || p.format == MPV_FORMAT_FLAG && *(p.data as *const i32) != 0;
                match name {
                    b"time-pos" => Some(MpvEvent::TimePos(double())),
                    b"duration" => Some(MpvEvent::Duration(double())),
                    b"pause" => Some(MpvEvent::Pause(flag())),
                    b"eof-reached" => Some(MpvEvent::EofReached(flag())),
                    b"track-list" | b"aid" | b"sid" => Some(MpvEvent::TracksChanged),
                    b"volume" => double().map(MpvEvent::Volume),
                    // No value (the property unavailable) is not "unmuted".
                    b"mute" => (p.format == MPV_FORMAT_FLAG).then(flag).map(MpvEvent::Mute),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_levels() {
        assert_eq!(log_level("fatal"), log::Level::Error);
        assert_eq!(log_level("error"), log::Level::Error);
        assert_eq!(log_level("warn"), log::Level::Warn);
        assert_eq!(log_level("info"), log::Level::Info);
        assert_eq!(log_level("v"), log::Level::Debug);
    }

    /// Decodes a property change of `name` in `format` with `data`.
    fn property_change(name: &str, format: mpv_format, data: *mut std::ffi::c_void) -> Option<MpvEvent> {
        let name = cstr(name);
        let mut prop = mpv_event_property { name: name.as_ptr(), format, data };
        let ev = mpv_event {
            event_id: MPV_EVENT_PROPERTY_CHANGE,
            error: 0,
            reply_userdata: 0,
            data: (&mut prop as *mut mpv_event_property).cast(),
        };
        // SAFETY: `ev` and what it points to live until the call returns.
        unsafe { decode(&ev) }
    }

    #[test]
    fn mute_is_decoded() {
        let mut on: i32 = 1;
        let mut off: i32 = 0;
        assert_eq!(property_change("mute", MPV_FORMAT_FLAG, (&mut on as *mut i32).cast()), Some(MpvEvent::Mute(true)));
        assert_eq!(
            property_change("mute", MPV_FORMAT_FLAG, (&mut off as *mut i32).cast()),
            Some(MpvEvent::Mute(false))
        );
    }

    /// A change with no value (the property unavailable) is not "unmuted"
    /// (AC-PLAY-007.3).
    #[test]
    fn mute_without_a_value_is_dropped() {
        assert_eq!(property_change("mute", MPV_FORMAT_NONE, std::ptr::null_mut()), None);
    }

    #[test]
    fn volume_without_a_value_is_dropped() {
        let mut v: f64 = 40.0;
        assert_eq!(
            property_change("volume", MPV_FORMAT_DOUBLE, (&mut v as *mut f64).cast()),
            Some(MpvEvent::Volume(40.0))
        );
        assert_eq!(property_change("volume", MPV_FORMAT_NONE, std::ptr::null_mut()), None);
    }

    #[test]
    fn os_cstr_keeps_text() {
        assert_eq!(os_cstr(OsStr::new(r"C:\Films\é.mkv")).to_bytes(), r"C:\Films\é.mkv".as_bytes());
    }

    /// Linux file names are bytes; mpv opens them as they are.
    #[cfg(unix)]
    #[test]
    fn os_cstr_keeps_non_utf8_bytes() {
        use std::os::unix::ffi::OsStrExt;
        let name = OsStr::from_bytes(b"/films/ep\xe92.mkv");
        assert_eq!(os_cstr(name).to_bytes(), b"/films/ep\xe92.mkv");
    }
}
