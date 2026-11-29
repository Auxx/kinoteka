//! A plain Win32 child window that mpv renders into (via `wid`).

use std::sync::Once;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{BLACK_BRUSH, GetStockObject, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, EnumChildWindows, HWND_TOP, RegisterClassW, SWP_NOACTIVATE,
    SetWindowPos, WINDOW_EX_STYLE, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_VISIBLE,
};
use windows::core::{BOOL, PCWSTR, w};

const CLASS: PCWSTR = w!("KinotekaVideoHost");

unsafe extern "system" fn wnd_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, m, w, l) }
}

pub struct VideoHost {
    hwnd: HWND,
}

impl VideoHost {
    /// Creates a black child window of `parent_hwnd`.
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
                WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | WS_CLIPCHILDREN,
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

    /// Moves/resizes the window, in physical pixels relative to the parent.
    pub fn set_rect(&self, (x, y, w, h): (i32, i32, i32, i32)) {
        // SAFETY: our own window handle.
        unsafe {
            let _ = SetWindowPos(self.hwnd, Some(HWND_TOP), x, y, w, h, SWP_NOACTIVATE);
        }
    }
}

impl VideoHost {
    /// Re-enables the windows inside the host. libmpv disables its embedded
    /// window (`EnableWindow(w32->window, 0)` when it has a parent), which
    /// sends all mouse input to the host instead. Enabled, mpv handles the
    /// mouse itself: double-click bindings, cursor auto-hide and the OSC.
    pub fn enable_children(&self) {
        unsafe extern "system" fn enable(h: HWND, _: LPARAM) -> BOOL {
            // SAFETY: a valid child window handle passed in by EnumChildWindows.
            unsafe {
                let _ = EnableWindow(h, true);
            }
            true.into()
        }
        // SAFETY: our own window handle and a callback that only enables windows.
        unsafe {
            let _ = EnumChildWindows(Some(self.hwnd), Some(enable), LPARAM(0));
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
    use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
    use windows::Win32::UI::WindowsAndMessaging::{WS_DISABLED, WS_OVERLAPPEDWINDOW};

    #[test]
    fn enable_children_re_enables_mpv_window() {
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
            // What libmpv does to its embedded window: a child that is disabled.
            let mpv = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                w!(""),
                WS_CHILD | WS_VISIBLE | WS_DISABLED,
                0,
                0,
                10,
                10,
                Some(HWND(host.hwnd() as *mut _)),
                None,
                None,
                None,
            )
            .unwrap();
            assert!(!IsWindowEnabled(mpv).as_bool());

            host.enable_children();

            assert!(IsWindowEnabled(mpv).as_bool());
            let _ = EnableWindow(mpv, false);
            drop(host);
            let _ = DestroyWindow(top);
        }
    }
}
