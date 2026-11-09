use std::{collections::HashMap, io};

use evdev_rs::enums::EV_KEY;
use gilrs::Button;
use serde::Deserialize;

use crate::input::InputEvent;
use crate::output::{VirtualKeyboard, VirtualMouse};

#[derive(Clone, Copy)]
enum Target {
    Key(EV_KEY),
    Mouse(EV_KEY),
}

#[derive(Deserialize, Default)]
struct Config {
    #[serde(default)]
    buttons: HashMap<String, Vec<String>>,
    #[serde(default)]
    triggers: HashMap<String, Vec<String>>,
    // #[serde(default)]
    // sticks.left: HashMap<String, Vec<String>>,
    // #[serde(default)]
    // sticks.right: HashMap<String, Vec<String>>,
}

fn parse_button(s: &str) -> Option<Button> {
    Some(match s {
        "South" => Button::South,
        "East" => Button::East,
        "North" => Button::North,
        "West" => Button::West,
        "C" => Button::C,
        "Z" => Button::Z,
        "LeftTrigger" => Button::LeftTrigger,
        "LeftTrigger2" => Button::LeftTrigger2,
        "RightTrigger" => Button::RightTrigger,
        "RightTrigger2" => Button::RightTrigger2,
        "Select" => Button::Select,
        "Start" => Button::Start,
        "Mode" => Button::Mode,
        "LeftThumb" => Button::LeftThumb,
        "RightThumb" => Button::RightThumb,
        "DPadUp" => Button::DPadUp,
        "DPadDown" => Button::DPadDown,
        "DPadLeft" => Button::DPadLeft,
        "DPadRight" => Button::DPadRight,
        "Unknown" => Button::Unknown,
        _ => return None,
    })
}

fn parse_target(s: &str) -> Option<Target> {
    let key: EV_KEY = s.parse().ok()?;
    Some(if s.starts_with("BTN_") {
        Target::Mouse(key)
    } else {
        Target::Key(key)
    })
}

pub struct Mapper {
    kb: VirtualKeyboard,
    mouse: VirtualMouse,
    buttons: HashMap<Button, Vec<Target>>,
    down: HashMap<Button, bool>,
}

impl Mapper {
    pub fn new(config_text: &str) -> io::Result<Self> {
        let config: Config = toml::from_str(config_text).unwrap_or_else(|e| {
            eprintln!("config: parse error: {e}");
            Config::default()
        });

        let mut buttons = HashMap::new();
        for (name, binding) in config.buttons.iter().chain(config.triggers.iter()) {
            let Some(button) = parse_button(name) else {
                eprintln!("config: unknown button {name:?}");
                continue;
            };
            let targets: Vec<Target> = binding
                .iter()
                .filter(|s| !s.is_empty())
                .filter_map(|s| {
                    let t = parse_target(s);
                    if t.is_none() {
                        eprintln!("config: {name}: unknown key {s:?}");
                    }
                    t
                })
                .collect();
            if !targets.is_empty() {
                buttons.insert(button, targets);
            }
        }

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
        let Some(targets) = self.buttons.get(&button) else {
            return;
        };

        let now = value > 0.5;
        let was = self.down.insert(button, now).unwrap_or(false);
        if now == was {
            return;
        }

        let send = |t: &Target| {
            let _ = match *t {
                Target::Key(k) if now => self.kb.press(k),
                Target::Key(k) => self.kb.release(k),
                Target::Mouse(b) if now => self.mouse.press(b),
                Target::Mouse(b) => self.mouse.release(b),
            };
        };

        if now {
            targets.iter().for_each(send);
        } else {
            targets.iter().rev().for_each(send);
        }
    }
}

