//! A plain Win32 child window that mpv renders into (via `wid`).

use std::sync::Once;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{BLACK_BRUSH, GetStockObject, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, HTTRANSPARENT, HWND_TOP, RegisterClassW, SW_SHOWNA, SWP_NOACTIVATE,
    SetWindowPos, ShowWindow, WINDOW_EX_STYLE, WM_NCHITTEST, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
};
use windows::core::{PCWSTR, w};

const CLASS: PCWSTR = w!("KinotekaVideoHost");

/// The host is transparent to the mouse: input over the video goes to the Qt
/// window underneath (same thread), so Qt handles it as on Linux (D-3.1).
/// mpv's own window inside stays disabled, as libmpv leaves it, so it never
/// takes the mouse or the keyboard focus (no mpv window dragging either).
unsafe extern "system" fn wnd_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_NCHITTEST {
        return LRESULT(HTTRANSPARENT as isize);
    }
    unsafe { DefWindowProcW(h, m, w, l) }
}

pub struct VideoHost {
    hwnd: HWND,
}

impl VideoHost {
    /// Creates a black child window of `parent_hwnd`, hidden until
    /// [`VideoHost::show`]: the welcome screen is under it until the first
    /// file loads (REQ-UI-009).
    pub fn new(parent_hwnd: u64) -> Result<VideoHost, String> {
        static REGISTER: Once = Once::new();
        // SAFETY: plain Win32 calls with valid arguments.
        unsafe {
            let instance = GetModuleHandleW(None).map_err(|e| e.to_string())?;
            REGISTER.call_once(|| {
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(wnd_proc),
                    hInstance: instance.into(),
                    lpszClassName: CLASS,
                    hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
                    ..Default::default()
                };
                RegisterClassW(&wc);
            });
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                CLASS,
                w!(""),
                WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN,
                0,
                0,
                1,
                1,
                Some(HWND(parent_hwnd as *mut _)),
                None,
                Some(instance.into()),
                None,
            )
            .map_err(|e| format!("CreateWindowExW: {e}"))?;
            Ok(VideoHost { hwnd })
        }
    }

    pub fn hwnd(&self) -> u64 {
        self.hwnd.0 as u64
    }

    /// Shows the window, without activating it. `set_rect` keeps a hidden
    /// window hidden, so it appears where the video area is.
    pub fn show(&self) {
        // SAFETY: our own window handle.
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_SHOWNA);
        }
    }

    /// Moves/resizes the window, in physical pixels relative to the parent.
    pub fn set_rect(&self, (x, y, w, h): (i32, i32, i32, i32)) {
        // SAFETY: our own window handle.
        unsafe {
            let _ = SetWindowPos(self.hwnd, Some(HWND_TOP), x, y, w, h, SWP_NOACTIVATE);
        }
    }
}

impl Drop for VideoHost {
    fn drop(&mut self) {
        // SAFETY: our own window handle, destroyed once.
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, GetWindowLongW, IsWindowVisible, SendMessageW, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
    };

    fn top_window() -> HWND {
        // SAFETY: a plain Win32 call; the caller destroys the window.
        unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!(""),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                100,
                100,
                None,
                None,
                None,
                None,
            )
            .unwrap()
        }
    }

    /// The video host is hidden until the first file loads (AC-UI-009.1).
    #[test]
    fn ac_ui_009_1_host_starts_hidden() {
        let top = top_window();
        let host = VideoHost::new(top.0 as u64).unwrap();
        let hwnd = HWND(host.hwnd() as *mut _);
        // SAFETY: plain Win32 calls on windows this test owns.
        unsafe {
            assert_eq!(GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_VISIBLE.0, 0);
            assert!(!IsWindowVisible(hwnd).as_bool());
            host.show();
            // The parent is never shown, so the style bit, not IsWindowVisible.
            assert_ne!(GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_VISIBLE.0, 0);
            drop(host);
            let _ = DestroyWindow(top);
        }
    }

    /// Mouse input over the video reaches the Qt window under the host:
    /// the host is transparent to hit testing (D-3.1).
    #[test]
    fn ac_ui_003_2_mouse_falls_through_to_qt() {
        // SAFETY: plain Win32 calls on windows this test owns.
        unsafe {
            let top = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!(""),
                WS_OVERLAPPEDWINDOW,
                0,
                0,
                100,
                100,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            let host = VideoHost::new(top.0 as u64).unwrap();

            let hit = SendMessageW(HWND(host.hwnd() as *mut _), WM_NCHITTEST, None, None);

            assert_eq!(hit.0, HTTRANSPARENT as isize);
            drop(host);
            let _ = DestroyWindow(top);
        }
    }
}
