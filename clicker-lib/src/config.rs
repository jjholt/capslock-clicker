#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

impl MouseButton {
    pub(crate) fn key_code(self) -> evdev::KeyCode {
        match self {
            MouseButton::Left => evdev::KeyCode::BTN_LEFT,
            MouseButton::Right => evdev::KeyCode::BTN_RIGHT,
            MouseButton::Middle => evdev::KeyCode::BTN_MIDDLE,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Modifier {
    Ctrl,
    Shift,
    Alt,
    Super,
}

impl Modifier {
    pub(crate) fn key_codes(self) -> (evdev::KeyCode, evdev::KeyCode) {
        match self {
            Modifier::Ctrl => (evdev::KeyCode::KEY_LEFTCTRL, evdev::KeyCode::KEY_RIGHTCTRL),
            Modifier::Shift => (
                evdev::KeyCode::KEY_LEFTSHIFT,
                evdev::KeyCode::KEY_RIGHTSHIFT,
            ),
            Modifier::Alt => (evdev::KeyCode::KEY_LEFTALT, evdev::KeyCode::KEY_RIGHTALT),
            Modifier::Super => (evdev::KeyCode::KEY_LEFTMETA, evdev::KeyCode::KEY_RIGHTMETA),
        }
    }

    pub(crate) fn all() -> &'static [Modifier] {
        &[Self::Ctrl, Self::Shift, Self::Alt, Self::Super]
    }
}
