use std::{
    collections::{HashMap, HashSet},
    io,
    time::Instant,
};

use evdev_rs::enums::EV_KEY;
use gilrs::{Axis as GilrsAxis, Button};

use crate::input::InputEvent;
use crate::output::{VirtualKeyboard, VirtualMouse};
use crate::settings::{AxisBinding, Settings, StickConfig};

// 1. Renamed Target -> Action
#[derive(Clone, Copy)]
enum Action {
    Key(EV_KEY),
    MouseButton(EV_KEY),
    Sprint,
}

// 2. Renamed RelAxis -> MouseAxis
#[derive(Clone, Copy)]
enum MouseAxis {
    X,
    Y,
}

// 3. Renamed AxisAction -> AxisBehavior
enum AxisBehavior {
    Disabled,
    MoveMouse(MouseAxis),
    PressKeys {
        negative: Vec<Action>,
        positive: Vec<Action>,
        trigger_once: bool,
    },
}

// 4. Merged AxisState into Axis. It holds the behavior and the current state.
struct Axis {
    behavior: AxisBehavior,
    value: f32,
    direction: i8,
    remainder: f32,
}

impl Axis {
    fn new(behavior: AxisBehavior) -> Self {
        Self {
            behavior,
            value: 0.0,
            direction: 0,
            remainder: 0.0,
        }
    }

    fn reset(&mut self) {
        self.value = 0.0;
        self.direction = 0;
        self.remainder = 0.0;
    }
}

// 5. Stick just holds two axes and shared settings. StickRuntime is gone.
struct Stick {
    x: Axis,
    y: Axis,
    deadzone: f32,
    speed: f32,
}

impl Stick {
    fn reset(&mut self) {
        self.x.reset();
        self.y.reset();
    }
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

fn parse_action(s: &str) -> Option<Action> {
    if s == "SPRINT" {
        return Some(Action::Sprint);
    }
    let key: EV_KEY = s.parse().ok()?;
    Some(if s.starts_with("BTN_") {
        Action::MouseButton(key)
    } else {
        Action::Key(key)
    })
}

fn actions(names: &[String]) -> Vec<Action> {
    names
        .iter()
        .filter(|s| !s.is_empty())
        .filter_map(|s| {
            let a = parse_action(s);
            if a.is_none() {
                eprintln!("config: unknown key {s:?}");
            }
            a
        })
        .collect()
}

fn resolve_axis(analog: bool, once: bool, binding: &Option<AxisBinding>) -> AxisBehavior {
    match (analog, binding) {
        (_, None) => AxisBehavior::Disabled,
        (true, Some(AxisBinding::Rel(v))) => match v.first().map(String::as_str) {
            Some("REL_X") => AxisBehavior::MoveMouse(MouseAxis::X),
            Some("REL_Y") => AxisBehavior::MoveMouse(MouseAxis::Y),
            other => {
                eprintln!("config: {other:?} is not REL_X or REL_Y");
                AxisBehavior::Disabled
            }
        },
        (false, Some(AxisBinding::Keys(v))) if v.len() == 2 => AxisBehavior::PressKeys {
            negative: actions(&v[0]),
            positive: actions(&v[1]),
            trigger_once: once,
        },
        _ => {
            eprintln!("config: stick axis does not match its analog setting");
            AxisBehavior::Disabled
        }
    }
}

fn resolve_stick(c: &StickConfig) -> Stick {
    Stick {
        x: Axis::new(resolve_axis(c.analog, c.once_x, &c.x)),
        y: Axis::new(resolve_axis(c.analog, c.once_y, &c.y)),
        deadzone: c.deadzone,
        speed: c.speed,
    }
}

type RuntimeConfig = (
    HashMap<Button, Vec<Action>>,
    Stick,       // Left
    Stick,       // Right
    f32,         // Sprint Mult
    Vec<Button>, // Combo
);

fn build(settings: &Settings) -> RuntimeConfig {
    let mut buttons = HashMap::new();

    let mut add_binding = |name: &str, list: &[String]| {
        let Some(button) = parse_button(name) else {
            eprintln!("config: unknown button {name:?}");
            return;
        };
        let mapped_actions = actions(list);
        if !mapped_actions.is_empty() {
            buttons.insert(button, mapped_actions);
        }
    };

    add_binding("South", &settings.face.south);
    add_binding("East", &settings.face.east);
    add_binding("West", &settings.face.west);
    add_binding("North", &settings.face.north);

    add_binding("DPadUp", &settings.dpad.up);
    add_binding("DPadDown", &settings.dpad.down);
    add_binding("DPadLeft", &settings.dpad.left);
    add_binding("DPadRight", &settings.dpad.right);

    add_binding("LeftTrigger", &settings.bumpers.left);
    add_binding("RightTrigger", &settings.bumpers.right);
    add_binding("LeftTrigger2", &settings.triggers.left);
    add_binding("RightTrigger2", &settings.triggers.right);

    add_binding("Select", &settings.menu.select);
    add_binding("Start", &settings.menu.start);
    add_binding("Mode", &settings.menu.mode);
    add_binding("LeftThumb", &settings.thumbs.left);
    add_binding("RightThumb", &settings.thumbs.right);

    let combo: Vec<Button> = settings
        .settings
        .disable
        .iter()
        .filter_map(|n| {
            let b = parse_button(n);
            if b.is_none() {
                eprintln!("config: unknown button {n:?} in disable");
            }
            b
        })
        .collect();

    (
        buttons,
        resolve_stick(&settings.sticks.left),
        resolve_stick(&settings.sticks.right),
        settings.settings.sprint,
        combo,
    )
}

fn send(kb: &VirtualKeyboard, mouse: &VirtualMouse, list: &[Action], down: bool) {
    let one = |a: &Action| {
        let _ = match *a {
            Action::Key(k) if down => kb.press(k),
            Action::Key(k) => kb.release(k),
            Action::MouseButton(b) if down => mouse.press(b),
            Action::MouseButton(b) => mouse.release(b),
            Action::Sprint => Ok(()),
        };
    };
    if down {
        list.iter().for_each(one);
    } else {
        list.iter().rev().for_each(one);
    }
}

pub struct Mapper {
    kb: VirtualKeyboard,
    mouse: VirtualMouse,
    buttons: HashMap<Button, Vec<Action>>,
    down: HashMap<Button, bool>,
    left_stick: Stick,
    right_stick: Stick,
    sprint: bool,
    sprint_mult: f32,
    last: Instant,
    enabled: bool,
    combo: Vec<Button>,
    combo_held: HashSet<Button>,
    combo_active: bool,
    pads: usize,
}

impl Mapper {
    pub fn new(settings: &Settings) -> io::Result<Self> {
        let (buttons, left_stick, right_stick, sprint_mult, combo) = build(settings);

        Ok(Self {
            kb: VirtualKeyboard::new()?,
            mouse: VirtualMouse::new()?,
            buttons,
            down: HashMap::new(),
            left_stick,
            right_stick,
            sprint: false,
            sprint_mult,
            last: Instant::now(),
            enabled: true,
            combo,
            combo_held: HashSet::new(),
            combo_active: false,
            pads: 0,
        })
    }

    pub fn reload(&mut self, settings: &Settings) {
        self.release_all();
        let (buttons, left_stick, right_stick, sprint_mult, combo) = build(settings);

        self.buttons = buttons;
        self.left_stick = left_stick;
        self.right_stick = right_stick;
        self.sprint_mult = sprint_mult;
        self.last = Instant::now();
        self.combo = combo;
        self.combo_held.clear();
        self.combo_active = false;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn has_pad(&self) -> bool {
        self.pads > 0
    }

    fn track_combo(&mut self, button: Button, value: f32) -> bool {
        if !self.combo.contains(&button) {
            return false;
        }
        if value > 0.5 {
            self.combo_held.insert(button);
        } else {
            self.combo_held.remove(&button);
        }
        let all = !self.combo.is_empty() && self.combo.iter().all(|b| self.combo_held.contains(b));
        let fire = all && !self.combo_active;
        self.combo_active = all;
        fire
    }

    pub fn handle(&mut self, ev: InputEvent) -> Option<bool> {
        if let InputEvent::Pads(n) = ev {
            self.pads = n;
            if n == 0 {
                self.release_all();
                self.left_stick.reset();
                self.right_stick.reset();
            }
            return None;
        }

        if let InputEvent::Button { button, value } = ev {
            if self.track_combo(button, value) {
                let on = !self.enabled;
                self.set_enabled(on);
                return Some(on);
            }
        }
        if !self.enabled {
            return None;
        }
        match ev {
            InputEvent::Button { button, value } => self.handle_button(button, value),
            InputEvent::Axis { axis, value } => match axis {
                GilrsAxis::LeftStickX => self.left_stick.x.value = value,
                GilrsAxis::LeftStickY => self.left_stick.y.value = value,
                GilrsAxis::RightStickX => self.right_stick.x.value = value,
                GilrsAxis::RightStickY => self.right_stick.y.value = value,
                _ => {}
            },
            InputEvent::Tick => self.tick(),
            InputEvent::Pads(_) => {}
        }
        None
    }

    pub fn set_enabled(&mut self, on: bool) {
        if on == self.enabled {
            return;
        }
        self.enabled = on;
        if !on {
            self.release_all();
        }
        self.left_stick.reset();
        self.right_stick.reset();
    }

    fn release_all(&mut self) {
        for (button, list) in &self.buttons {
            if self.down.get(button).copied().unwrap_or(false) {
                send(&self.kb, &self.mouse, list, false);
            }
        }
        self.down.clear();
        self.sprint = false;

        for stick in [&mut self.left_stick, &mut self.right_stick] {
            for axis in [&mut stick.x, &mut stick.y] {
                if let AxisBehavior::PressKeys {
                    negative,
                    positive,
                    trigger_once,
                } = &axis.behavior
                {
                    if axis.direction != 0 && !*trigger_once {
                        send(
                            &self.kb,
                            &self.mouse,
                            if axis.direction > 0 {
                                positive
                            } else {
                                negative
                            },
                            false,
                        );
                    }
                }
                axis.direction = 0;
            }
        }
    }

    fn handle_button(&mut self, button: Button, value: f32) {
        let Some(list) = self.buttons.get(&button) else {
            return;
        };
        let now = value > 0.5;
        let was = self.down.insert(button, now).unwrap_or(false);
        if now != was {
            if list.iter().any(|a| matches!(a, Action::Sprint)) {
                self.sprint = now;
            }
            send(&self.kb, &self.mouse, list, now);
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32().min(0.05);
        let boost = if self.sprint { self.sprint_mult } else { 1.0 };
        self.last = now;

        let (mut dx, mut dy) = (0i32, 0i32);

        // Much easier to read now
        for stick in [&mut self.left_stick, &mut self.right_stick] {
            for axis in [&mut stick.x, &mut stick.y] {
                match &axis.behavior {
                    AxisBehavior::Disabled => {}
                    AxisBehavior::MoveMouse(mouse_axis) => {
                        let mag = ((axis.value.abs() - stick.deadzone) / (1.0 - stick.deadzone))
                            .clamp(0.0, 1.0);
                        if mag == 0.0 {
                            axis.remainder = 0.0;
                            continue;
                        }
                        axis.remainder += axis.value.signum() * mag * stick.speed * boost * dt;
                        let whole = axis.remainder.trunc();
                        axis.remainder -= whole;

                        match mouse_axis {
                            MouseAxis::X => dx += whole as i32,
                            MouseAxis::Y => dy -= whole as i32,
                        }
                    }
                    AxisBehavior::PressKeys {
                        negative,
                        positive,
                        trigger_once,
                    } => {
                        let th = stick.deadzone;
                        let release = th * 0.7;
                        let new_dir = match axis.direction {
                            1 if axis.value > release => 1,
                            -1 if axis.value < -release => -1,
                            _ if axis.value > th => 1,
                            _ if axis.value < -th => -1,
                            _ => 0,
                        };
                        if new_dir != axis.direction {
                            if axis.direction != 0 && !*trigger_once {
                                let old = if axis.direction > 0 {
                                    positive
                                } else {
                                    negative
                                };
                                send(&self.kb, &self.mouse, old, false);
                            }
                            if new_dir != 0 {
                                let next = if new_dir > 0 { positive } else { negative };
                                send(&self.kb, &self.mouse, next, true);
                                if *trigger_once {
                                    send(&self.kb, &self.mouse, next, false);
                                }
                            }
                            axis.direction = new_dir;
                        }
                    }
                }
            }
        }

        if dx != 0 || dy != 0 {
            let _ = self.mouse.move_by(dx, dy);
        }
    }
}

