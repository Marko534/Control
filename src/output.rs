use std::io;

use evdev_rs::enums::{EV_KEY, EV_REL, EV_SYN, EventCode, int_to_ev_key};
use evdev_rs::{DeviceWrapper, InputEvent, TimeVal, UInputDevice, UninitDevice};

/// Shared helpers: write one event, and flush with SYN_REPORT.
fn emit(dev: &UInputDevice, code: EventCode, value: i32) -> io::Result<()> {
    dev.write_event(&InputEvent::new(&TimeVal::new(0, 0), &code, value))
}

fn sync(dev: &UInputDevice) -> io::Result<()> {
    emit(dev, EventCode::EV_SYN(EV_SYN::SYN_REPORT), 0)
}

fn tap(dev: &UInputDevice, key: EV_KEY) -> io::Result<()> {
    emit(dev, EventCode::EV_KEY(key), 1)?; // press
    sync(dev)?;
    emit(dev, EventCode::EV_KEY(key), 0)?; // release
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

    pub fn click(&self, button: EV_KEY) -> io::Result<()> {
        tap(&self.dev, button)
    }
}

pub struct VirtualKeyboard {
    dev: UInputDevice,
}

impl VirtualKeyboard {
    pub fn new() -> io::Result<Self> {
        let u = UninitDevice::new().ok_or_else(|| io::Error::other("UninitDevice::new failed"))?;
        u.set_name("Control virtual keyboard");

        // Enable only the keys you need. Add more as you map buttons to them.
        for code in 1..=0x2ffu32 {
            if let Some(key) = int_to_ev_key(code) {
                u.enable(EventCode::EV_KEY(key))?;
            }
        }
        Ok(Self {
            dev: UInputDevice::create_from_device(&u)?,
        })
    }

    pub fn tap(&self, key: EV_KEY) -> io::Result<()> {
        tap(&self.dev, key)
    }

    pub fn press(&self, key: EV_KEY) -> io::Result<()> {
        emit(&self.dev, EventCode::EV_KEY(key), 1)?;
        sync(&self.dev)
    }

    pub fn release(&self, key: EV_KEY) -> io::Result<()> {
        emit(&self.dev, EventCode::EV_KEY(key), 0)?;
        sync(&self.dev)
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
        setup_mouse().click(EV_KEY::BTN_RIGHT).unwrap();
    }

    #[test]
    #[ignore]
    fn double_click() {
        let mouse = setup_mouse();
        mouse.click(EV_KEY::BTN_LEFT).unwrap();
        sleep(Duration::from_millis(50)); // double-click window
        mouse.click(EV_KEY::BTN_LEFT).unwrap();
    }
    #[test]
    #[ignore]
    fn keyboard_types_super() {
        let kb = setup_keyboard();
        kb.tap(EV_KEY::KEY_LEFTMETA).unwrap();
    }

    #[test]
    #[ignore]
    fn keyboard_types_play() {
        let kb = setup_keyboard();
        kb.tap(EV_KEY::KEY_PLAY).unwrap();
    }

    #[test]
    #[ignore]
    fn keyboard_types_mute() {
        let kb = setup_keyboard();
        kb.tap(EV_KEY::KEY_MUTE).unwrap();
    }

    #[test]
    #[ignore]
    fn keyboard_types_term() {
        let kb = setup_keyboard();
        kb.press(EV_KEY::KEY_LEFTMETA).unwrap();
        kb.press(EV_KEY::KEY_ENTER).unwrap();

        kb.release(EV_KEY::KEY_LEFTMETA).unwrap();
        kb.release(EV_KEY::KEY_ENTER).unwrap();
    }
}

