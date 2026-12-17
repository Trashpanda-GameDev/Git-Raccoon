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
///
/// On Windows it also draws through DirectX 12 rather than Vulkan when both
/// are there: Vulkan on the integrated card, with the screen on the other
/// one, can show frames half drawn, flickering all over. DirectX 12
/// is how Windows itself shows windows. `WGPU_BACKEND` still decides when
/// it's set.
pub fn options() -> eframe::egui_wgpu::WgpuConfiguration {
    let mut options = eframe::egui_wgpu::WgpuConfiguration::default();
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_setup {
        if std::env::var_os("WGPU_POWER_PREF").is_none() {
            setup.power_preference = wgpu::PowerPreference::LowPower;
        }
        if cfg!(windows) && std::env::var_os("WGPU_BACKEND").is_none() {
            let low = setup.power_preference == wgpu::PowerPreference::LowPower;
            setup.native_adapter_selector = Some(std::sync::Arc::new(move |adapters, surface| {
                let found: Vec<_> = adapters
                    .iter()
                    .map(|a| {
                        let info = a.get_info();
                        let fits = surface.is_none_or(|s| a.is_surface_supported(s));
                        (info.backend, info.device_type, fits)
                    })
                    .collect();
                pick(&found, low, true)
                    .map(|i| adapters[i].clone())
                    .ok_or_else(|| "no graphics adapter can draw to the window".to_string())
            }));
        }
    }
    options
}

/// Which adapter to draw with, of (backend, kind, can draw to the window):
/// one that can, on the kind of card asked for, then (on Windows) through
/// DirectX 12 before Vulkan, before OpenGL.
fn pick(
    adapters: &[(wgpu::Backend, wgpu::DeviceType, bool)],
    low_power: bool,
    windows: bool,
) -> Option<usize> {
    use wgpu::{Backend, DeviceType};
    let kind = |t: DeviceType| match (t, low_power) {
        (DeviceType::IntegratedGpu, true) | (DeviceType::DiscreteGpu, false) => 0,
        (DeviceType::IntegratedGpu | DeviceType::DiscreteGpu, _) => 1,
        (DeviceType::VirtualGpu | DeviceType::Other, _) => 2,
        (DeviceType::Cpu, _) => 3,
    };
    let backend = |b: Backend| match b {
        Backend::Dx12 if windows => 0,
        Backend::Vulkan | Backend::Metal => 1,
        Backend::Gl => 3,
        _ => 2,
    };
    adapters
        .iter()
        .enumerate()
        .filter(|(_, (_, _, fits))| *fits)
        .min_by_key(|(_, (b, t, _))| (kind(*t), backend(*b)))
        .map(|(i, _)| i)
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
    fn draws_through_directx_12_on_windows() {
        use wgpu::{Backend::*, DeviceType::*};
        // A laptop: Vulkan listed first, on both cards.
        let laptop = [
            (Vulkan, DiscreteGpu, true),
            (Vulkan, IntegratedGpu, true),
            (Dx12, DiscreteGpu, true),
            (Dx12, IntegratedGpu, true),
            (Gl, IntegratedGpu, true),
        ];
        assert_eq!(pick(&laptop, true, true), Some(3), "DirectX 12, integrated");
        assert_eq!(pick(&laptop, false, true), Some(2), "DirectX 12, discrete");
        // Without DirectX 12 on the card asked for: still that card.
        assert_eq!(pick(&laptop[..3], true, true), Some(1));
        // Only one that can draw to the window.
        let one = [(Dx12, IntegratedGpu, false), (Vulkan, DiscreteGpu, true)];
        assert_eq!(pick(&one, true, true), Some(1));
        assert_eq!(pick(&[(Dx12, IntegratedGpu, false)], true, true), None);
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
