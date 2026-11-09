use std::{collections::HashMap, io};

use evdev_rs::enums::{EV_KEY, EV_REL};

use gilrs::{Axis, Button};

use crate::input::InputEvent;
use crate::output::{VirtualKeyboard, VirtualMouse};

#[derive(Clone, Copy)]
enum Target {
    Key(EV_KEY),   // goes to the virtual keyboard
    Mouse(EV_KEY), // BTN_* goes to the virtual mouse
}

pub struct Mapper {
    kb: VirtualKeyboard,
    mouse: VirtualMouse,
    buttons: HashMap<Button, Target>,
    down: HashMap<Button, bool>, // previous state, so we only act on changes
}

impl Mapper {
    pub fn new() -> io::Result<Self> {
        // Hardcoded for now. This table is what the config file will fill later.
        let buttons = HashMap::from([
            (Button::South, Target::Mouse(EV_KEY::BTN_LEFT)),
            (Button::West, Target::Mouse(EV_KEY::BTN_RIGHT)),
            (Button::East, Target::Key(EV_KEY::KEY_ESC)),
            (Button::DPadUp, Target::Key(EV_KEY::KEY_UP)),
            (Button::DPadDown, Target::Key(EV_KEY::KEY_DOWN)),
        ]);

        Ok(Self {
            kb: VirtualKeyboard::new()?,
            mouse: VirtualMouse::new()?,
            buttons,
            down: HashMap::new(),
        })
    }

    pub fn handle(&mut self, ev: InputEvent) {
        let InputEvent::Button { button, value } = ev else {
            return;
        };
        let Some(target) = self.buttons.get(&button).copied() else {
            return;
        };

        let now = value > 0.5;
        let was = self.down.insert(button, now).unwrap_or(false);
        if now == was {
            return; // no change, nothing to send
        }

        let _ = match target {
            Target::Key(k) if now => self.kb.press(k),
            Target::Key(k) => self.kb.release(k),
            Target::Mouse(b) if now => self.mouse.press(b),
            Target::Mouse(b) => self.mouse.release(b),
        };
    }
}

