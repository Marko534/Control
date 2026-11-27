use std::io;

use evdev_rs::enums::{EV_KEY, EV_REL, EV_SYN, EventCode, int_to_ev_key};
use evdev_rs::{DeviceWrapper, InputEvent, TimeVal, UInputDevice, UninitDevice};

use std::cell::Cell;

//Write one event.
fn emit(dev: &UInputDevice, code: EventCode, value: i32) -> io::Result<()> {
    dev.write_event(&InputEvent::new(&TimeVal::new(0, 0), &code, value))
}

//Flush pending events with SYN_REPORT.
fn sync(dev: &UInputDevice) -> io::Result<()> {
    emit(dev, EventCode::EV_SYN(EV_SYN::SYN_REPORT), 0)
}

// Press (down = true) or release (down = false) a key or button.
fn set_key(dev: &UInputDevice, key: EV_KEY, down: bool) -> io::Result<()> {
    emit(dev, EventCode::EV_KEY(key), down as i32)?;
    sync(dev)
}

pub struct VirtualMouse {
    dev: UInputDevice,
}

impl VirtualMouse {
    pub fn new() -> io::Result<Self> {
        let u = UninitDevice::new().ok_or_else(|| io::Error::other("UninitDevice::new failed"))?;
        u.set_name("Control virtual mouse");

        // Buttons: a mouse button is needed so the system treats this as a pointer
        u.enable(EventCode::EV_KEY(EV_KEY::BTN_LEFT))?;
        u.enable(EventCode::EV_KEY(EV_KEY::BTN_RIGHT))?;
        u.enable(EventCode::EV_KEY(EV_KEY::BTN_MIDDLE))?;

        // Relative axes: movement
        u.enable(EventCode::EV_REL(EV_REL::REL_X))?;
        u.enable(EventCode::EV_REL(EV_REL::REL_Y))?;
        u.enable(EventCode::EV_REL(EV_REL::REL_WHEEL))?;
        u.enable(EventCode::EV_REL(EV_REL::REL_HWHEEL))?;

        Ok(Self {
            dev: UInputDevice::create_from_device(&u)?,
        })
    }

    /// Positive dx = right, positive dy = down
    pub fn move_by(&self, dx: i32, dy: i32) -> io::Result<()> {
        if dx != 0 {
            emit(&self.dev, EventCode::EV_REL(EV_REL::REL_X), dx)?;
        }
        if dy != 0 {
            emit(&self.dev, EventCode::EV_REL(EV_REL::REL_Y), dy)?;
        }
        sync(&self.dev)
    }

    pub fn press(&self, button: EV_KEY) -> io::Result<()> {
        set_key(&self.dev, button, true)
    }

    pub fn release(&self, button: EV_KEY) -> io::Result<()> {
        set_key(&self.dev, button, false)
    }

    pub fn scroll(&self, horizontal: i32, vertical: i32) -> io::Result<()> {
        if vertical != 0 {
            emit(&self.dev, EventCode::EV_REL(EV_REL::REL_WHEEL), vertical)?;
        }
        if horizontal != 0 {
            emit(&self.dev, EventCode::EV_REL(EV_REL::REL_HWHEEL), horizontal)?;
        }
        sync(&self.dev)
    }
}

pub struct VirtualKeyboard {
    dev: UInputDevice,
}

impl VirtualKeyboard {
    pub fn new() -> io::Result<Self> {
        let u = UninitDevice::new().ok_or_else(|| io::Error::other("UninitDevice::new failed"))?;
        u.set_name("Control virtual keyboard");

        // Enable all keys so mappings can be changed at runtime.
        // Skip the BTN_* range (0x100..0x160) so this isn't seen as a mouse/gamepad.
        for code in 1..=0x2ffu32 {
            if (0x100..0x160).contains(&code) {
                continue;
            }
            if let Some(key) = int_to_ev_key(code) {
                u.enable(EventCode::EV_KEY(key))?;
            }
        }

        Ok(Self {
            dev: UInputDevice::create_from_device(&u)?,
        })
    }

    pub fn press(&self, key: EV_KEY) -> io::Result<()> {
        set_key(&self.dev, key, true)
    }

    pub fn release(&self, key: EV_KEY) -> io::Result<()> {
        set_key(&self.dev, key, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{thread::sleep, time::Duration};

    fn setup_mouse() -> VirtualMouse {
        let m = VirtualMouse::new().expect("can't create uinput device (permissions?)");
        sleep(Duration::from_millis(500)); // let the desktop notice the new device
        m
    }

    fn setup_keyboard() -> VirtualKeyboard {
        let k = VirtualKeyboard::new().expect("can't create uinput device (permissions?)");
        sleep(Duration::from_millis(500));
        k
    }

    fn hold() {
        sleep(Duration::from_millis(50));
    }

    // These touch the real desktop, so they stay ignored by default.
    // Run with: cargo test -- --ignored --nocapture
    #[test]
    #[ignore]
    fn mouse_moves_right() {
        let mouse = setup_mouse();
        for _ in 0..5 {
            mouse.move_by(10, 0).unwrap();
            sleep(Duration::from_millis(10));
        }
    }

    #[test]
    #[ignore]
    fn right_click() {
        let m = setup_mouse();
        m.press(EV_KEY::BTN_RIGHT).unwrap();
        hold();
        m.release(EV_KEY::BTN_RIGHT).unwrap();
    }

    #[test]
    #[ignore]
    fn double_click() {
        let m = setup_mouse();
        for _ in 0..2 {
            m.press(EV_KEY::BTN_LEFT).unwrap();
            hold();
            m.release(EV_KEY::BTN_LEFT).unwrap();
            sleep(Duration::from_millis(50));
        }
    }

    #[test]
    #[ignore]
    fn keyboard_types_super() {
        let kb = setup_keyboard();
        kb.press(EV_KEY::KEY_LEFTMETA).unwrap();
        hold();
        kb.release(EV_KEY::KEY_LEFTMETA).unwrap();
    }

    #[test]
    #[ignore]
    fn keyboard_types_play() {
        let kb = setup_keyboard();
        kb.press(EV_KEY::KEY_PLAY).unwrap();
        hold();
        kb.release(EV_KEY::KEY_PLAY).unwrap();
    }

    #[test]
    #[ignore]
    fn keyboard_types_mute() {
        let kb = setup_keyboard();
        kb.press(EV_KEY::KEY_MUTE).unwrap();
        hold();
        kb.release(EV_KEY::KEY_MUTE).unwrap();
    }

    #[test]
    #[ignore]
    fn keyboard_types_term() {
        let kb = setup_keyboard();
        kb.press(EV_KEY::KEY_LEFTMETA).unwrap();
        kb.press(EV_KEY::KEY_ENTER).unwrap();
        hold();
        kb.release(EV_KEY::KEY_ENTER).unwrap();
        kb.release(EV_KEY::KEY_LEFTMETA).unwrap();
    }
}

