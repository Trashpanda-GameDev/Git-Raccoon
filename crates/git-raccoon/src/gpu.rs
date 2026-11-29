//! The graphics card going away under the app: Windows resetting its
//! driver, waking from sleep, Remote Desktop, a laptop switching graphics
//! cards. egui can't draw again in the same process once that happens, so
//! Git Raccoon saves and starts itself again, rather than crashing (#108).

use std::sync::atomic::{AtomicBool, Ordering};

use eframe::wgpu;

/// The graphics device was lost.
static LOST: AtomicBool = AtomicBool::new(false);

/// Set in the new process: when it was last started again, and how many
/// times in a row (`"<unix seconds> <count>"`).
const RESTARTED: &str = "GIT_RACCOON_GPU_RESTARTED";

/// Started again this many times within a short while: then it's not a
/// passing reset, and the crash is reported as usual.
const MOST_IN_A_ROW: u32 = 3;
const IN_A_ROW: u64 = 10 * 60;

/// How the app draws: the integrated graphics card, when there's a choice.
/// A Git client needs no more, it saves battery, and a laptop's discrete
/// card powering up and down is a common way to lose the device.
/// `WGPU_POWER_PREF` still decides when it's set.
pub fn options() -> eframe::egui_wgpu::WgpuConfiguration {
    let mut options = eframe::egui_wgpu::WgpuConfiguration::default();
    if std::env::var_os("WGPU_POWER_PREF").is_none()
        && let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_setup
    {
        setup.power_preference = wgpu::PowerPreference::LowPower;
    }
    options
}

/// Notices when the graphics device is lost.
pub fn watch(cc: &eframe::CreationContext<'_>) {
    if let Some(state) = &cc.wgpu_render_state {
        state.device.set_device_lost_callback(|reason, _| {
            if reason != wgpu::DeviceLostReason::Destroyed {
                LOST.store(true, Ordering::SeqCst);
            }
        });
    }
}

/// Whether the graphics device has been lost.
pub fn lost() -> bool {
    LOST.load(Ordering::SeqCst)
}

/// Whether a panic's message is egui failing to draw for want of the device.
pub fn is_loss(message: &str) -> bool {
    [
        "Failed to create staging buffer",
        "Parent device is lost",
        "device is lost",
        "Device lost",
        "DeviceLost",
    ]
    .iter()
    .any(|m| message.contains(m))
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// How many times in a row it's been started again (recently).
fn restarts(value: Option<&str>, now: u64) -> u32 {
    let Some((at, count)) = value.and_then(|v| v.split_once(' ')) else {
        return 0;
    };
    match (at.parse::<u64>(), count.parse::<u32>()) {
        (Ok(at), Ok(count)) if now.saturating_sub(at) < IN_A_ROW => count,
        _ => 0,
    }
}

/// Starts another Git Raccoon (with the same arguments), unless it's been
/// started again too often lately. Whether it did.
pub fn start_again() -> bool {
    let now = now();
    let count = restarts(std::env::var(RESTARTED).ok().as_deref(), now);
    if count >= MOST_IN_A_ROW {
        return false;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    std::process::Command::new(exe)
        .args(std::env::args_os().skip(1))
        .env(RESTARTED, format!("{now} {}", count + 1))
        .spawn()
        .is_ok()
}

/// This process was started again after the device was lost (just now).
pub fn restarted() -> bool {
    restarts(std::env::var(RESTARTED).ok().as_deref(), now()) > 0
}

/// Before anything else in a process started again: a moment for the old
/// one to finish leaving (it still holds the agent server's address).
pub fn settle() {
    if restarted() {
        std::thread::sleep(std::time::Duration::from_millis(600));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_lost_device_by_its_message() {
        assert!(is_loss(
            "Failed to create staging buffer for index data. Index count: 69531. Required index buffer size: 278124. Actual size 462528 and capacity: 462528 (bytes)"
        ));
        assert!(is_loss("Validation Error: Parent device is lost"));
        assert!(!is_loss(
            "index out of bounds: the len is 3 but the index is 7"
        ));
    }

    #[test]
    fn stops_starting_again_when_it_keeps_happening() {
        assert_eq!(restarts(None, 1000), 0);
        assert_eq!(restarts(Some("900 1"), 1000), 1);
        assert_eq!(restarts(Some("900 3"), 1000), 3, "three in a row: no more");
        // Long ago: it's a fresh start.
        assert_eq!(restarts(Some("100 3"), 100 + IN_A_ROW + 1), 0);
        assert_eq!(restarts(Some("nonsense"), 1000), 0);
    }
}
