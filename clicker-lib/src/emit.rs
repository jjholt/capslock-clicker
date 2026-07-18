use std::thread;
use std::time::Duration;

use evdev::uinput::VirtualDevice;
use evdev::{EventType, InputEvent};

use crate::config::{Modifier, MouseButton};
use crate::runner::ClickerError;

/// Emits a modifier-aware mouse button press and release on the virtual device.
/// Timing is handled by the caller — this just does a clean press/release
/// with a minimal 20ms gap for the OS to register it.
pub(crate) fn emit_click(
    vdev: &mut VirtualDevice,
    button: MouseButton,
    modifiers: &[Modifier],
) -> Result<(), ClickerError> {
    let btn_code = button.key_code();

    // Press modifiers then button
    let mut press_events: Vec<InputEvent> = modifiers
        .iter()
        .flat_map(|m| {
            let (left, _right) = m.key_codes();
            [InputEvent::new(EventType::KEY.0, left.0, 1)]
        })
        .collect();

    press_events.push(InputEvent::new(EventType::KEY.0, btn_code.0, 1));
    press_events.push(InputEvent::new(EventType::SYNCHRONIZATION.0, 0, 0));
    vdev.emit(&press_events)?;

    thread::sleep(Duration::from_millis(20));

    // Release button then modifiers
    let mut release_events: Vec<InputEvent> =
        vec![InputEvent::new(EventType::KEY.0, btn_code.0, 0)];

    for m in modifiers.iter().rev() {
        let (left, _right) = m.key_codes();
        release_events.push(InputEvent::new(EventType::KEY.0, left.0, 0));
    }

    release_events.push(InputEvent::new(EventType::SYNCHRONIZATION.0, 0, 0));
    vdev.emit(&release_events)?;

    Ok(())
}
