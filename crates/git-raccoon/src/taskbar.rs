//! Windows: the taskbar button on the screen the window is on. With
//! "Show my taskbar apps on the taskbar where the window is open", Windows
//! could file Git Raccoon's button under the screen the window was on
//! before a move (so always the other one). Once the window has settled on
//! a screen, at start and after each move to another, it takes its button
//! off the taskbar and puts it back, and Windows files it afresh.

use eframe::egui;

/// Where the button was last filed.
#[derive(Default)]
pub struct Taskbar {
    /// The screen it was filed under (Windows' handle for it).
    filed: Option<usize>,
    /// Frames drawn: the window shows after its first.
    frames: u32,
}

impl Taskbar {
    /// Call once a frame.
    #[cfg(windows)]
    pub fn follow(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        self.frames = self.frames.saturating_add(1);
        if self.frames < 3 {
            ctx.request_repaint();
            return;
        }
        let Some(hwnd) = win::hwnd(frame) else {
            return;
        };
        let screen = win::screen(hwnd);
        if self.filed == Some(screen) {
            return;
        }
        // Still being dragged: once it's let go.
        if win::dragging() {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
            return;
        }
        win::refile(hwnd);
        self.filed = Some(screen);
    }

    #[cfg(not(windows))]
    pub fn follow(&mut self, _ctx: &egui::Context, _frame: &eframe::Frame) {
        let _ = (self.filed, self.frames);
    }
}

#[cfg(windows)]
mod win {
    #![expect(
        unsafe_code,
        reason = "Win32 calls on this app's own window, and the taskbar's COM interface"
    )]

    use core::ffi::c_void;

    use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
    use windows_sys::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    };
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    use windows_sys::core::{GUID, HRESULT};

    const CLSID_TASKBAR_LIST: GUID = GUID::from_u128(0x56fdf344_fd6d_11d0_958a_006097c9a090);
    const IID_ITASKBAR_LIST: GUID = GUID::from_u128(0x56fdf342_fd6d_11d0_958a_006097c9a090);

    /// `ITaskbarList`'s methods, in their order (after `IUnknown`'s).
    #[repr(C)]
    struct Methods {
        _query_interface: usize,
        _add_ref: usize,
        release: unsafe extern "system" fn(*mut TaskbarList) -> u32,
        hr_init: unsafe extern "system" fn(*mut TaskbarList) -> HRESULT,
        add_tab: unsafe extern "system" fn(*mut TaskbarList, HWND) -> HRESULT,
        delete_tab: unsafe extern "system" fn(*mut TaskbarList, HWND) -> HRESULT,
    }

    #[repr(C)]
    struct TaskbarList {
        methods: *const Methods,
    }

    pub fn hwnd(frame: &eframe::Frame) -> Option<HWND> {
        let handle = frame.window_handle().ok()?;
        match handle.as_raw() {
            RawWindowHandle::Win32(w) => Some(w.hwnd.get() as HWND),
            _ => None,
        }
    }

    /// The screen the window is (mostly) on.
    pub fn screen(hwnd: HWND) -> usize {
        // SAFETY: `hwnd` is this app's live window.
        unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) as usize }
    }

    /// The left mouse button is down (the window may be being dragged).
    pub fn dragging() -> bool {
        // SAFETY: reads the key's state; no pointers.
        let state = unsafe { GetAsyncKeyState(i32::from(VK_LBUTTON)) };
        state < 0
    }

    /// Takes the window's button off the taskbar and puts it back.
    pub fn refile(hwnd: HWND) {
        let mut list: *mut TaskbarList = core::ptr::null_mut();
        // SAFETY: the standard COM calls, on the UI thread: the apartment
        // is set up (again: winit may have already), then the taskbar's
        // object made, used and released. Every pointer is checked first.
        unsafe {
            CoInitializeEx(core::ptr::null(), COINIT_APARTMENTTHREADED as u32);
            let made = CoCreateInstance(
                &CLSID_TASKBAR_LIST,
                core::ptr::null_mut(),
                CLSCTX_INPROC_SERVER,
                &IID_ITASKBAR_LIST,
                (&raw mut list).cast::<*mut c_void>(),
            );
            if made < 0 || list.is_null() {
                return;
            }
            let m = &*(*list).methods;
            if (m.hr_init)(list) >= 0 {
                (m.delete_tab)(list, hwnd);
                (m.add_tab)(list, hwnd);
            }
            (m.release)(list);
        }
    }
}
