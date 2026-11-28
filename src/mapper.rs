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

#[derive(Clone, Copy)]
enum Action {
    Key(EV_KEY),
    MouseButton(EV_KEY),
    Sprint,
    Toggle,
}

fn parse_action(name: &str) -> Option<Action> {
    if name == "SPRINT" {
        return Some(Action::Sprint);
    }
    if name == "TOGGLE" {
        return Some(Action::Toggle);
    }
    let key: EV_KEY = name.parse().ok()?;
    Some(if name.starts_with("BTN_") {
        Action::MouseButton(key)
    } else {
        Action::Key(key)
    })
}

fn actions(names: &[String]) -> Vec<Action> {
    names
        .iter()
        .filter(|n| !n.is_empty())
        .filter_map(|n| {
            let action = parse_action(n);
            if action.is_none() {
                eprintln!("config: unknown key {n:?}");
            }
            action
        })
        .collect()
}

fn send(kb: &VirtualKeyboard, mouse: &VirtualMouse, list: &[Action], down: bool) {
    let one = |a: &Action| {
        let _ = match *a {
            Action::Key(k) if down => kb.press(k),
            Action::Key(k) => kb.release(k),
            Action::MouseButton(b) if down => mouse.press(b),
            Action::MouseButton(b) => mouse.release(b),
            Action::Sprint => Ok(()),
            Action::Toggle => Ok(()),
        };
    };
    if down {
        list.iter().for_each(one);
    } else {
        list.iter().rev().for_each(one);
    }
}

#[derive(Clone, Copy)]
enum MouseAxis {
    X,
    Y,
    ScrollV,
    ScrollH,
}

enum AxisBehavior {
    Disabled,
    MoveMouse(MouseAxis),
    PressKeys {
        negative: Vec<Action>,
        positive: Vec<Action>,
    },
}

fn axis_behavior(binding: &Option<AxisBinding>) -> AxisBehavior {
    match binding {
        None => AxisBehavior::Disabled,
        Some(AxisBinding::Rel(v)) => match v.first().map(String::as_str) {
            Some("REL_X") => AxisBehavior::MoveMouse(MouseAxis::X),
            Some("REL_Y") => AxisBehavior::MoveMouse(MouseAxis::Y),
            Some("REL_WHEEL") => AxisBehavior::MoveMouse(MouseAxis::ScrollV),
            Some("REL_HWHEEL") => AxisBehavior::MoveMouse(MouseAxis::ScrollH),
            other => {
                eprintln!("config: {other:?} is not REL_X, REL_Y, REL_WHEEL or REL_HWHEEL");
                AxisBehavior::Disabled
            }
        },
        Some(AxisBinding::Keys(v)) if v.len() == 2 => AxisBehavior::PressKeys {
            negative: actions(&v[0]),
            positive: actions(&v[1]),
        },
        Some(AxisBinding::Keys(_)) => {
            eprintln!("config: a key axis needs exactly two entries [negative, positive]");
            AxisBehavior::Disabled
        }
    }
}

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

    fn mouse_pixels(&mut self, deadzone: f32, speed: f32, dt: f32) -> i32 {
        let magnitude = ((self.value.abs() - deadzone) / (1.0 - deadzone)).clamp(0.0, 1.0);
        if magnitude == 0.0 {
            self.remainder = 0.0;
            return 0;
        }
        self.remainder += self.value.signum() * magnitude * speed * dt;
        let whole = self.remainder.trunc();
        self.remainder -= whole;
        whole as i32
    }

    fn next_direction(&self, threshold: f32) -> i8 {
        let release = threshold * 0.7;
        match self.direction {
            1 if self.value > release => 1,
            -1 if self.value < -release => -1,
            _ if self.value > threshold => 1,
            _ if self.value < -threshold => -1,
            _ => 0,
        }
    }
}

struct Stick {
    x: Axis,
    y: Axis,
    deadzone: f32,
    speed: f32,
    threshold: f32,
}

impl Stick {
    fn from_config(c: &StickConfig) -> Self {
        Self {
            x: Axis::new(axis_behavior(&c.x)),
            y: Axis::new(axis_behavior(&c.y)),
            deadzone: c.deadzone,
            speed: c.speed,
            threshold: c.threshold,
        }
    }

    fn reset(&mut self) {
        self.x.reset();
        self.y.reset();
    }
}

fn parse_button(name: &str) -> Option<Button> {
    Some(match name {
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
        _ => return None,
    })
}

struct Bindings {
    buttons: HashMap<Button, Vec<Action>>,
    thresholds: HashMap<Button, f32>,
    left: Stick,
    right: Stick,
    sprint_mult: f32,
    combo: Vec<Button>,
}

impl Bindings {
    fn from_settings(s: &Settings) -> Self {
        let buttons = [
            (Button::South, &s.face.south),
            (Button::East, &s.face.east),
            (Button::West, &s.face.west),
            (Button::North, &s.face.north),
            (Button::LeftTrigger, &s.bumpers.left),
            (Button::RightTrigger, &s.bumpers.right),
            (Button::LeftTrigger2, &s.triggers.left),
            (Button::RightTrigger2, &s.triggers.right),
            (Button::DPadUp, &s.dpad.up),
            (Button::DPadDown, &s.dpad.down),
            (Button::DPadLeft, &s.dpad.left),
            (Button::DPadRight, &s.dpad.right),
            (Button::Select, &s.menu.select),
            (Button::Start, &s.menu.start),
            (Button::Mode, &s.menu.mode),
            (Button::LeftThumb, &s.thumbs.left),
            (Button::RightThumb, &s.thumbs.right),
        ]
        .into_iter()
        .map(|(button, keys)| (button, actions(keys)))
        .filter(|(_, list)| !list.is_empty())
        .collect();

        // NEW: Populate the thresholds map
        let mut thresholds = HashMap::new();
        thresholds.insert(Button::LeftTrigger2, s.triggers.left_threshold);
        thresholds.insert(Button::RightTrigger2, s.triggers.right_threshold);

        let combo = s
            .settings
            .disable
            .iter()
            .filter_map(|name| {
                let button = parse_button(name);
                if button.is_none() {
                    eprintln!("config: unknown button {name:?} in disable");
                }
                button
            })
            .collect();

        Self {
            buttons,
            thresholds,
            left: Stick::from_config(&s.sticks.left),
            right: Stick::from_config(&s.sticks.right),
            sprint_mult: s.settings.sprint,
            combo,
        }
    }
}

pub struct Mapper {
    kb: VirtualKeyboard,
    mouse: VirtualMouse,
    bindings: Bindings,

    // live state
    enabled: bool,
    pads: usize,
    last: Instant,
    down: HashMap<Button, bool>,
    sprint: bool,
    combo_held: HashSet<Button>,
    combo_active: bool,
}

impl Mapper {
    pub fn new(settings: &Settings) -> io::Result<Self> {
        Ok(Self {
            kb: VirtualKeyboard::new()?,
            mouse: VirtualMouse::new()?,
            bindings: Bindings::from_settings(settings),
            enabled: true,
            pads: 0,
            last: Instant::now(),
            down: HashMap::new(),
            sprint: false,
            combo_held: HashSet::new(),
            combo_active: false,
        })
    }

    pub fn reload(&mut self, settings: &Settings) {
        self.release_all();
        self.bindings = Bindings::from_settings(settings);
        self.combo_held.clear();
        self.combo_active = false;
        self.last = Instant::now();
    }

    pub fn status(&self) -> (bool, bool) {
        (self.pads > 0, self.enabled)
    }

    pub fn set_enabled(&mut self, on: bool) {
        if on == self.enabled {
            return;
        }
        self.enabled = on;
        if !on {
            self.release_all();
        }
        self.reset_sticks();
    }

    pub fn handle(&mut self, ev: InputEvent) -> Option<bool> {
        if let InputEvent::Pads(n) = ev {
            self.on_pads(n);
            return None;
        }

        if let InputEvent::Button { button, value } = ev {
            if self.combo_pressed(button, value) {
                let on = !self.enabled;
                self.set_enabled(on);
                return Some(on);
            }

            if let Some(list) = self.bindings.buttons.get(&button) {
                if list.iter().any(|a| matches!(a, Action::Toggle)) {
                    let threshold = self
                        .bindings
                        .thresholds
                        .get(&button)
                        .copied()
                        .unwrap_or(0.5);
                    let pressed = value > threshold;
                    let was_pressed = self.down.insert(button, pressed).unwrap_or(false);

                    if pressed && !was_pressed {
                        let on = !self.enabled;
                        self.set_enabled(on);
                        self.down.insert(button, true); // Restore state after set_enabled clears it
                        return Some(on);
                    }
                    return None;
                }
            }
        }

        if !self.enabled {
            return None;
        }

        match ev {
            InputEvent::Button { button, value } => self.on_button(button, value),
            InputEvent::Axis { axis, value } => self.on_axis(axis, value),
            InputEvent::Tick => self.tick(),
            InputEvent::Pads(_) => {}
        }
        None
    }
    fn on_pads(&mut self, count: usize) {
        self.pads = count;
        if count == 0 {
            // an unplugged pad never sends "released" or "stick centered"
            self.release_all();
            self.reset_sticks();
        }
    }

    fn combo_pressed(&mut self, button: Button, value: f32) -> bool {
        if !self.bindings.combo.contains(&button) {
            return false;
        }
        if value > 0.5 {
            self.combo_held.insert(button);
        } else {
            self.combo_held.remove(&button);
        }
        let all_held = !self.bindings.combo.is_empty()
            && self
                .bindings
                .combo
                .iter()
                .all(|b| self.combo_held.contains(b));
        let just_completed = all_held && !self.combo_active;
        self.combo_active = all_held;
        just_completed
    }

    fn on_button(&mut self, button: Button, value: f32) {
        let Some(list) = self.bindings.buttons.get(&button) else {
            return;
        };

        let threshold = self
            .bindings
            .thresholds
            .get(&button)
            .copied()
            .unwrap_or(0.5);
        let pressed = value > threshold;
        let was_pressed = self.down.insert(button, pressed).unwrap_or(false);

        if pressed == was_pressed {
            return;
        }

        if list.iter().any(|a| matches!(a, Action::Sprint)) {
            self.sprint = pressed;
        }
        send(&self.kb, &self.mouse, list, pressed);
    }

    fn on_axis(&mut self, axis: GilrsAxis, value: f32) {
        match axis {
            GilrsAxis::LeftStickX => self.bindings.left.x.value = value,
            GilrsAxis::LeftStickY => self.bindings.left.y.value = value,
            GilrsAxis::RightStickX => self.bindings.right.x.value = value,
            GilrsAxis::RightStickY => self.bindings.right.y.value = value,
            _ => {}
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32().min(0.05);
        self.last = now;
        let boost = if self.sprint {
            self.bindings.sprint_mult
        } else {
            1.0
        };

        let (mut dx, mut dy) = (0i32, 0i32);
        let (mut scroll_h, mut scroll_v) = (0i32, 0i32);

        for stick in [&mut self.bindings.left, &mut self.bindings.right] {
            let (deadzone, speed, threshold) =
                (stick.deadzone, stick.speed * boost, stick.threshold);

            for axis in [&mut stick.x, &mut stick.y] {
                match &axis.behavior {
                    AxisBehavior::Disabled => {}

                    AxisBehavior::MoveMouse(which) => {
                        let which = *which;
                        let amount = axis.mouse_pixels(deadzone, speed, dt);
                        match which {
                            MouseAxis::X => dx += amount,
                            MouseAxis::Y => dy -= amount,
                            MouseAxis::ScrollV => scroll_v += amount,
                            MouseAxis::ScrollH => scroll_h += amount,
                        }
                    }

                    AxisBehavior::PressKeys { negative, positive } => {
                        let new_dir = axis.next_direction(threshold);

                        // Only act if the direction state changed
                        if new_dir != axis.direction {
                            // 1. Release the old direction
                            if axis.direction > 0 {
                                send(&self.kb, &self.mouse, positive, false);
                            } else if axis.direction < 0 {
                                send(&self.kb, &self.mouse, negative, false);
                            }

                            // 2. Press the new direction
                            if new_dir > 0 {
                                send(&self.kb, &self.mouse, positive, true);
                            } else if new_dir < 0 {
                                send(&self.kb, &self.mouse, negative, true);
                            }

                            // 3. Save the new state
                            axis.direction = new_dir;
                        }
                    }
                }
            }
        }

        if dx != 0 || dy != 0 {
            let _ = self.mouse.move_by(dx, dy);
        }

        // TODO: maybe wrong
        if scroll_h != 0 || scroll_v != 0 {
            let _ = self.mouse.scroll(scroll_h, scroll_v);
        }
    }

    fn reset_sticks(&mut self) {
        self.bindings.left.reset();
        self.bindings.right.reset();
    }

    fn release_all(&mut self) {
        for (button, list) in &self.bindings.buttons {
            if self.down.get(button).copied().unwrap_or(false) {
                send(&self.kb, &self.mouse, list, false);
            }
        }
        self.down.clear();
        self.sprint = false;

        for stick in [&mut self.bindings.left, &mut self.bindings.right] {
            for axis in [&mut stick.x, &mut stick.y] {
                // Release any keys held by the stick axes!
                if let AxisBehavior::PressKeys { negative, positive } = &axis.behavior {
                    if axis.direction > 0 {
                        send(&self.kb, &self.mouse, positive, false);
                    } else if axis.direction < 0 {
                        send(&self.kb, &self.mouse, negative, false);
                    }
                }
                axis.direction = 0;
            }
        }
    }
}

