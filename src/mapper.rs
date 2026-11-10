use std::{collections::HashMap, io, time::Instant};

use evdev_rs::enums::EV_KEY;
use gilrs::{Axis, Button};

use crate::input::InputEvent;
use crate::output::{VirtualKeyboard, VirtualMouse};
use crate::settings::{AxisBinding, Settings, StickConfig};

#[derive(Clone, Copy)]
enum Target {
    Key(EV_KEY),
    Mouse(EV_KEY),
    Sprint,
}

#[derive(Clone, Copy)]
enum RelAxis {
    X,
    Y,
}

enum AxisAction {
    None,
    Move(RelAxis),
    Keys {
        neg: Vec<Target>,
        pos: Vec<Target>,
        once: bool,
    },
}

struct Stick {
    x: AxisAction,
    y: AxisAction,
    deadzone: f32,
    speed: f32,
    threshold: f32,
}

#[derive(Default)]
struct AxisState {
    value: f32,
    dir: i8,
    rem: f32,
}

struct StickRuntime {
    cfg: Stick,
    x: AxisState,
    y: AxisState,
}

struct Tables {
    buttons: HashMap<Button, Vec<Target>>,
    sticks: [StickRuntime; 2],
    sprint_mult: f32,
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
    if s == "SPRINT" {
        return Some(Target::Sprint);
    }
    let key: EV_KEY = s.parse().ok()?;
    Some(if s.starts_with("BTN_") {
        Target::Mouse(key)
    } else {
        Target::Key(key)
    })
}

fn targets(names: &[String]) -> Vec<Target> {
    names
        .iter()
        .filter(|s| !s.is_empty())
        .filter_map(|s| {
            let t = parse_target(s);
            if t.is_none() {
                eprintln!("config: unknown key {s:?}");
            }
            t
        })
        .collect()
}

fn resolve_axis(analog: bool, once: bool, binding: &Option<AxisBinding>) -> AxisAction {
    match (analog, binding) {
        (_, None) => AxisAction::None,
        (true, Some(AxisBinding::Rel(v))) => match v.first().map(String::as_str) {
            Some("REL_X") => AxisAction::Move(RelAxis::X),
            Some("REL_Y") => AxisAction::Move(RelAxis::Y),
            other => {
                eprintln!("config: {other:?} is not REL_X or REL_Y");
                AxisAction::None
            }
        },
        (false, Some(AxisBinding::Keys(v))) if v.len() == 2 => AxisAction::Keys {
            neg: targets(&v[0]),
            pos: targets(&v[1]),
            once,
        },
        _ => {
            eprintln!("config: stick axis does not match its analog setting");
            AxisAction::None
        }
    }
}

fn resolve_stick(c: &StickConfig) -> StickRuntime {
    StickRuntime {
        cfg: Stick {
            x: resolve_axis(c.analog, c.once_x, &c.x),
            y: resolve_axis(c.analog, c.once_y, &c.y),
            deadzone: c.deadzone,
            speed: c.speed,
            threshold: c.threshold,
        },
        x: AxisState::default(),
        y: AxisState::default(),
    }
}

fn build(settings: &Settings) -> Tables {
    let mut buttons = HashMap::new();
    for (name, binding) in settings.buttons.iter().chain(settings.triggers.iter()) {
        let Some(button) = parse_button(name) else {
            eprintln!("config: unknown button {name:?}");
            continue;
        };
        let list = targets(binding);
        if !list.is_empty() {
            buttons.insert(button, list);
        }
    }

    Tables {
        buttons,
        sticks: [
            resolve_stick(&settings.sticks.left),
            resolve_stick(&settings.sticks.right),
        ],
        sprint_mult: settings.settings.sprint,
    }
}

fn send(kb: &VirtualKeyboard, mouse: &VirtualMouse, list: &[Target], down: bool) {
    let one = |t: &Target| {
        let _ = match *t {
            Target::Key(k) if down => kb.press(k),
            Target::Key(k) => kb.release(k),
            Target::Mouse(b) if down => mouse.press(b),
            Target::Mouse(b) => mouse.release(b),
            Target::Sprint => Ok(()),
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
    buttons: HashMap<Button, Vec<Target>>,
    down: HashMap<Button, bool>,
    sticks: [StickRuntime; 2],
    sprint: bool,
    sprint_mult: f32,
    last: Instant,
    enabled: bool,
}

impl Mapper {
    pub fn new(settings: &Settings) -> io::Result<Self> {
        let t = build(settings);

        Ok(Self {
            kb: VirtualKeyboard::new()?,
            mouse: VirtualMouse::new()?,
            buttons: t.buttons,
            down: HashMap::new(),
            sticks: t.sticks,
            sprint: false,
            sprint_mult: t.sprint_mult,
            last: Instant::now(),
            enabled: true,
        })
    }
<<<<<<< Updated upstream
<<<<<<< HEAD
<<<<<<< Updated upstream

    pub fn handle(&mut self, ev: InputEvent) {
=======

    pub fn reload(&mut self, settings: &Settings) {
        self.release_all();
        let t = build(settings);
        self.buttons = t.buttons;
        self.sticks = t.sticks;
        self.sprint_mult = t.sprint_mult;
        self.last = Instant::now();
    }

    pub fn set_enabled(&mut self, on: bool) {
        if on == self.enabled {
            return;
        }
        self.enabled = on;
        if !on {
            self.release_all();
        }
        for s in &mut self.sticks {
            s.x.value = 0.0;
            s.y.value = 0.0;
            s.x.rem = 0.0;
            s.y.rem = 0.0;
        }
    }

    fn release_all(&mut self) {
        for (button, list) in &self.buttons {
            if self.down.get(button).copied().unwrap_or(false) {
                send(&self.kb, &self.mouse, list, false);
            }
        }
        self.down.clear();
        self.sprint = false;

        for s in &mut self.sticks {
            for (action, st) in [(&s.cfg.x, &mut s.x), (&s.cfg.y, &mut s.y)] {
                if let AxisAction::Keys { neg, pos, once } = action {
                    if st.dir != 0 && !*once {
                        send(
                            &self.kb,
                            &self.mouse,
                            if st.dir > 0 { pos } else { neg },
                            false,
                        );
                    }
                }
                st.dir = 0;
            }
        }
    }

    pub fn handle(&mut self, ev: InputEvent) {
        if !self.enabled {
            return;
        }
>>>>>>> Stashed changes
        match ev {
=======
    
    
    pub fn set_enabled(&mut self, on: bool) {
    if on == self.enabled {
        return;
    }
    self.enabled = on;
    if !on {
=======

    pub fn reload(&mut self, settings: &Settings) {
>>>>>>> Stashed changes
        self.release_all();
        let t = build(settings);
        self.buttons = t.buttons;
        self.sticks = t.sticks;
        self.sprint_mult = t.sprint_mult;
        self.last = Instant::now();
    }

    pub fn set_enabled(&mut self, on: bool) {
        if on == self.enabled {
            return;
        }
        self.enabled = on;
        if !on {
            self.release_all();
        }
        for s in &mut self.sticks {
            s.x.value = 0.0;
            s.y.value = 0.0;
            s.x.rem = 0.0;
            s.y.rem = 0.0;
        }
    }

    fn release_all(&mut self) {
        for (button, list) in &self.buttons {
            if self.down.get(button).copied().unwrap_or(false) {
                send(&self.kb, &self.mouse, list, false);
            }
        }
        self.down.clear();
        self.sprint = false;

        for s in &mut self.sticks {
            for (action, st) in [(&s.cfg.x, &mut s.x), (&s.cfg.y, &mut s.y)] {
                if let AxisAction::Keys { neg, pos, once } = action {
                    if st.dir != 0 && !*once {
                        send(
                            &self.kb,
                            &self.mouse,
                            if st.dir > 0 { pos } else { neg },
                            false,
                        );
                    }
                }
                st.dir = 0;
            }
        }
    }

    pub fn handle(&mut self, ev: InputEvent) {
<<<<<<< Updated upstream
       
       if !self.enabled {
    return;
}
       match ev {
>>>>>>> 6605128 (Added an enable and disaable button draft)
=======
        if !self.enabled {
            return;
        }
        match ev {
>>>>>>> Stashed changes
            InputEvent::Button { button, value } => self.handle_button(button, value),
            InputEvent::Axis { axis, value } => match axis {
                Axis::LeftStickX => self.sticks[0].x.value = value,
                Axis::LeftStickY => self.sticks[0].y.value = value,
                Axis::RightStickX => self.sticks[1].x.value = value,
                Axis::RightStickY => self.sticks[1].y.value = value,
                _ => {}
            },
            InputEvent::Tick => self.tick(),
        }
    }

    fn handle_button(&mut self, button: Button, value: f32) {
        let Some(list) = self.buttons.get(&button) else {
            return;
        };
        let now = value > 0.5;
        let was = self.down.insert(button, now).unwrap_or(false);
        if now != was {
            if list.iter().any(|t| matches!(t, Target::Sprint)) {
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

        for s in &mut self.sticks {
            for (action, st) in [(&s.cfg.x, &mut s.x), (&s.cfg.y, &mut s.y)] {
                match action {
                    AxisAction::None => {}
                    AxisAction::Move(axis) => {
                        let mag = ((st.value.abs() - s.cfg.deadzone) / (1.0 - s.cfg.deadzone))
                            .clamp(0.0, 1.0);
                        if mag == 0.0 {
                            st.rem = 0.0;
                            continue;
                        }
                        st.rem += st.value.signum() * mag * s.cfg.speed * boost * dt;
                        let whole = st.rem.trunc();
                        st.rem -= whole;
                        match axis {
                            RelAxis::X => dx += whole as i32,
                            RelAxis::Y => dy -= whole as i32,
                        }
                    }
                    AxisAction::Keys { neg, pos, once } => {
                        let th = s.cfg.threshold;
                        let release = th * 0.7;
                        let new = match st.dir {
                            1 if st.value > release => 1,
                            -1 if st.value < -release => -1,
                            _ if st.value > th => 1,
                            _ if st.value < -th => -1,
                            _ => 0,
                        };
                        if new != st.dir {
                            if st.dir != 0 && !*once {
                                let old = if st.dir > 0 { pos } else { neg };
                                send(&self.kb, &self.mouse, old, false);
                            }
                            if new != 0 {
                                let next = if new > 0 { pos } else { neg };
                                send(&self.kb, &self.mouse, next, true);
                                if *once {
                                    send(&self.kb, &self.mouse, next, false);
                                }
                            }
                            st.dir = new;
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

