use std::path::{Path, PathBuf};

use evdev::uinput::VirtualDevice;
use evdev::{AttributeSet, Device, KeyCode};

use crate::config::MouseButton;
use crate::runner::ClickerError;

/// Finds the first evdev device whose name contains `needle`
/// (case-insensitive), preferring interfaces that support alpha keys,
/// modifiers, and CapsLock — i.e. a real keyboard interface.
pub(crate) fn find_keyboard(needle: &str) -> Result<PathBuf, ClickerError> {
    let needle_lower = needle.to_lowercase();

    let mut candidates: Vec<(std::path::PathBuf, Device)> = evdev::enumerate()
        .filter(|(_, device)| {
            let name = device.name().unwrap_or("").to_lowercase();
            name.contains(&needle_lower)
        })
        .collect();

    if candidates.is_empty() {
        return Err(ClickerError::KeyboardNotFound(needle.to_string()));
    }

    // Score by how keyboard-like the supported key set is.
    // A real keyboard interface will have alpha keys, modifiers, and CapsLock.
    candidates.sort_by_key(|(_, device)| {
        let keys = match device.supported_keys() {
            Some(k) => k,
            None => return 2,
        };

        let has_alpha = keys.contains(KeyCode::KEY_A) && keys.contains(KeyCode::KEY_Z);
        let has_modifiers =
            keys.contains(KeyCode::KEY_LEFTCTRL) && keys.contains(KeyCode::KEY_LEFTSHIFT);
        let has_capslock = keys.contains(KeyCode::KEY_CAPSLOCK);

        if has_alpha && has_modifiers && has_capslock {
            0
        } else {
            1
        }
    });

    let (path, device) = candidates.remove(0);
    eprintln!("[clicker] Using device {}: {}", path.display(), device.name().unwrap_or("<unknown>"));
    Ok(path)
}

pub fn open_keyboard(path: &Path) -> Result<Device, ClickerError>{
   Ok(Device::open(path)?) 
}

/// Builds a minimal virtual mouse that can emit the requested button
/// plus all modifier keys.
pub(crate) fn build_virtual_mouse(button: MouseButton) -> Result<VirtualDevice, ClickerError> {
    let mut keys = AttributeSet::<KeyCode>::new();
    keys.insert(button.key_code());

    for modifier in [
        KeyCode::KEY_LEFTCTRL,
        KeyCode::KEY_RIGHTCTRL,
        KeyCode::KEY_LEFTSHIFT,
        KeyCode::KEY_RIGHTSHIFT,
        KeyCode::KEY_LEFTALT,
        KeyCode::KEY_RIGHTALT,
        KeyCode::KEY_LEFTMETA,
        KeyCode::KEY_RIGHTMETA,
    ] {
        keys.insert(modifier);
    }

    let device = VirtualDevice::builder()?
        .name("macro-clicker-virtual-mouse")
        .with_keys(&keys)?
        .build()?;

    Ok(device)
}
