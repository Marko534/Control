use std::io;

use evdev_rs::enums::{EventCode, EV_KEY, EV_REL, EV_SYN};
use evdev_rs::{DeviceWrapper, InputEvent, TimeVal, UInputDevice, UninitDevice};

pub struct VirtualInput {
    dev: UInputDevice,
}

impl VirtualInput {
    pub fn new() -> io::Result<Self> {
        let u = UninitDevice::new().ok_or_else(|| io::Error::other("UninitDevice::new failed"))?;
        u.set_name("Control virtual input");

        // Relative axes: mouse movement
        u.enable(EventCode::EV_REL(EV_REL::REL_X))?;
        u.enable(EventCode::EV_REL(EV_REL::REL_Y))?;
        // Buttons/keys. A mouse button is needed so the system treats this as a pointer
        u.enable(EventCode::EV_KEY(EV_KEY::BTN_LEFT))?;
        u.enable(EventCode::EV_KEY(EV_KEY::KEY_A))?;

        Ok(Self { dev: UInputDevice::create_from_device(&u)? })
    }

    fn emit(&self, code: EventCode, value: i32) -> io::Result<()> {
        self.dev.write_event(&InputEvent::new(&TimeVal::new(0, 0), &code, value))
    }

    fn sync(&self) -> io::Result<()> {
        self.emit(EventCode::EV_SYN(EV_SYN::SYN_REPORT), 0)
    }

    /// Positive dx = right, positive dy = down
    pub fn move_mouse(&self, dx: i32, dy: i32) -> io::Result<()> {
        if dx != 0 { self.emit(EventCode::EV_REL(EV_REL::REL_X), dx)?; }
        if dy != 0 { self.emit(EventCode::EV_REL(EV_REL::REL_Y), dy)?; }
        self.sync()
    }

    pub fn key_tap(&self, key: EV_KEY) -> io::Result<()> {
        self.emit(EventCode::EV_KEY(key), 1)?; // press
        self.sync()?;
        self.emit(EventCode::EV_KEY(key), 0)?; // release
        self.sync()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{thread::sleep, time::Duration};

    // Needs access to /dev/uinput, so it's ignored by default.
    // Run with: cargo test -- --ignored --nocapture
    #[test]
    // #[ignore]
    fn mouse_moves_right() {
        let input = VirtualInput::new().expect("can't create uinput device (permissions?)");
        sleep(Duration::from_millis(500)); // let the desktop notice the new device

        for _ in 0..500 {
            input.move_mouse(10, 0).unwrap(); // 10 units to the right
            sleep(Duration::from_millis(10));
        }
    }
}
