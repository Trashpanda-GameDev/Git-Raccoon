//! Windows: how the app is scaled on each screen.
//!
//! winit has Windows scale each window for the screen it's on with
//! "per-monitor awareness, version 2". On some setups (seen on Windows 11
//! 26H2, build 26300, with two screens scaled differently, 200% and 100%,
//! and taskbar buttons shown on the taskbar where the window is open), that
//! leaves the taskbar button a
//! screen behind: on the screen the window just left, as it's dragged and
//! after. A plain Win32 window does the same with version 2 alone. Version 1 doesn't, and still scales sharply for
//! each screen (winit scales the title bar itself under it), so the app
//! chooses it before winit can: a process's scaling is set only once.

/// Chooses per-monitor scaling, version 1. Call first, before any window.
#[cfg(windows)]
pub fn per_monitor_v1() {
    use windows_sys::Win32::UI::HiDpi::{
        DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE, SetProcessDpiAwarenessContext,
    };
    #[expect(
        unsafe_code,
        reason = "a Win32 call with a constant, before any window"
    )]
    // SAFETY: takes a predefined context; fails harmlessly if already set.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE);
    }
}

#[cfg(not(windows))]
pub fn per_monitor_v1() {}
