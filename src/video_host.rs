//! A plain Win32 child window that mpv renders into (via `wid`).

use std::sync::Once;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{BLACK_BRUSH, GetStockObject, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, HWND_TOP, RegisterClassW, SWP_NOACTIVATE,
    SetWindowPos, WINDOW_EX_STYLE, WNDCLASSW, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS,
    WS_VISIBLE,
};
use windows::core::{PCWSTR, w};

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

impl Drop for VideoHost {
    fn drop(&mut self) {
        // SAFETY: our own window handle, destroyed once.
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
