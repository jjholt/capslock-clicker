mod config;
mod device;
mod emit;
mod runner;

const KEYBOARD_DEFAULT: &str = "Kinesis";
const INTERVAL_DEFAULT: u64 = 100;

// Re-export the public API
pub use config::{Modifier, MouseButton};
pub use runner::{ClickerError, ClickerThread};

use crate::device::{find_keyboard, open_keyboard};

use std::thread::{self, JoinHandle};
use std::time::Duration;

pub struct Clicker {
    pub keyboard_name: String,
    pub interval: Duration,
    pub button: MouseButton,
    pub modifier_sets: Vec<Vec<Modifier>>,
}

impl Clicker {
    pub fn new(button: MouseButton) -> Self {
        let mut keyboard_name = KEYBOARD_DEFAULT.to_string();
        let mut interval_ms = INTERVAL_DEFAULT;

        let mut args = std::env::args().skip(1).peekable();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-k" | "--keyboard" => {
                    if let Some(v) = args.next() {
                        keyboard_name = v;
                    }
                }
                "-i" | "--interval" => {
                    if let Some(v) = args.next() {
                        interval_ms = v.parse().unwrap_or(INTERVAL_DEFAULT);
                    }
                }
                other if other.starts_with("--keyboard=") => {
                    keyboard_name = other.trim_start_matches("--keyboard=").to_string();
                }
                other if other.starts_with("--interval=") => {
                    interval_ms = other
                        .trim_start_matches("--interval=")
                        .parse()
                        .unwrap_or(INTERVAL_DEFAULT);
                }
                _ => {}
            }
        }

        Self {
            keyboard_name,
            interval: Duration::from_millis(interval_ms),
            button,
            modifier_sets: vec![],
        }
    }

    pub fn modifiers(mut self, sets: impl IntoIterator<Item = Vec<Modifier>>) -> Self {
        self.modifier_sets = sets.into_iter().collect();
        self
    }

    pub fn run(self) -> Result<(), crate::runner::ClickerError> {
        let keyboard_path = find_keyboard(&self.keyboard_name)?;

        let mut handles: Vec<JoinHandle<()>> = vec![];

        for modifiers in self.modifier_sets {
            let interval = self.interval;
            let button = self.button;
            let keyboard = open_keyboard(&keyboard_path)?;

            handles.push(thread::spawn(move || {
                let clicker = ClickerThread {
                    keyboard,
                    interval,
                    button,
                    modifiers,
                };
                if let Err(e) = clicker.run() {
                    eprintln!("[clicker] Error: {e}");
                }
            }));
        }

        for h in handles {
            h.join().ok();
        }
        Ok(())
    }
}
