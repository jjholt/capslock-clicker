use std::collections::HashSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use evdev::{EventSummary, KeyCode};

use crate::device::build_virtual_mouse;
use crate::emit::emit_click;
use crate::{Modifier, MouseButton};

#[derive(Debug, thiserror::Error)]
pub enum ClickerError {
    #[error("No keyboard device found matching name containing '{0}'")]
    KeyboardNotFound(String),

    #[error("evdev I/O error: {0}")]
    Evdev(#[from] std::io::Error),
}

pub struct ClickerThread {
    pub keyboard: evdev::Device,
    pub interval: Duration,
    pub button: MouseButton,
    pub modifiers: Vec<Modifier>,
}

impl ClickerThread {
    pub fn run(self) -> Result<(), ClickerError> {
        let mut keyboard = self.keyboard;
        let mut vdev = build_virtual_mouse(self.button)?;

        let mut held: HashSet<Modifier> = HashSet::new();

        let all_modifier_codes = [
            Modifier::Ctrl,
            Modifier::Shift,
            Modifier::Alt,
            Modifier::Super,
        ];

        let clicking = Arc::new(AtomicBool::new(false));

        {
            let clicking = Arc::clone(&clicking);
            let button = self.button;
            let modifiers = self.modifiers.clone();
            let interval = self.interval;

            thread::spawn(move || {
                loop {
                    if clicking.load(Ordering::Relaxed) {
                        if let Err(e) = emit_click(&mut vdev, button, &modifiers) {
                            eprintln!("[clicker] emit error: {e}");
                        }
                        thread::sleep(interval);
                    } else {
                        thread::sleep(Duration::from_millis(5));
                    }
                }
            });
        }

        println!(
            "[clicker] Watching button={:?} | modifiers={:?} | interval={:?}",
            self.button, self.modifiers, self.interval
        );

        loop {
            for event in keyboard.fetch_events()? {
                match event.destructure() {
                    EventSummary::Key(_, code, value) => {
                        if code != KeyCode::KEY_CAPSLOCK {
                            if let Some(modifier) = code.to_modifier() {
                                match value {
                                    1 => {
                                        held.insert(modifier);
                                    }
                                    0 => {
                                        held.remove(&modifier);
                                    }
                                    _ => {}
                                }
                            }
                        }

                        let all_modifiers_held = self.modifiers.iter().all(|m| held.contains(m));

                        let no_extra_modifiers = all_modifier_codes
                            .iter()
                            .filter(|m| !self.modifiers.contains(m))
                            .all(|m| !held.contains(m));

                        let exact_match = all_modifiers_held && no_extra_modifiers;

                        match (code == KeyCode::KEY_CAPSLOCK, value) {
                            (true, 1) if exact_match => {
                                #[cfg(debug_assertions)]
                                let desc = self
                                    .modifiers
                                    .iter()
                                    .map(|m| match m {
                                        Modifier::Ctrl => "Ctrl",
                                        Modifier::Shift => "Shift",
                                        Modifier::Alt => "Alt",
                                        Modifier::Super => "Super",
                                    })
                                    .collect::<Vec<_>>()
                                    .join("+");
                                #[cfg(debug_assertions)]
                                println!("[clicker] Start clicking ({}+CapsLock)", desc);
                                clicking.store(true, Ordering::Relaxed);
                            }
                            (true, 0) => {
                                #[cfg(debug_assertions)]
                                println!("[clicker] Stop clicking (CapsLock released)");
                                clicking.store(false, Ordering::Relaxed);
                            }
                            (false, 0) if clicking.load(Ordering::Relaxed) => {
                                if !all_modifiers_held {
                                    #[cfg(debug_assertions)]
                                    println!("[clicker] Stop clicking (modifier released)");
                                    clicking.store(false, Ordering::Relaxed);
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

trait ToModifier {
    fn to_modifier(self) -> Option<Modifier>;
}

impl ToModifier for KeyCode {
    fn to_modifier(self) -> Option<Modifier> {
        match self {
            KeyCode::KEY_LEFTCTRL | KeyCode::KEY_RIGHTCTRL => Some(Modifier::Ctrl),
            KeyCode::KEY_LEFTSHIFT | KeyCode::KEY_RIGHTSHIFT => Some(Modifier::Shift),
            KeyCode::KEY_LEFTALT | KeyCode::KEY_RIGHTALT => Some(Modifier::Alt),
            KeyCode::KEY_LEFTMETA | KeyCode::KEY_RIGHTMETA => Some(Modifier::Super),
            _ => None,
        }
    }
}
