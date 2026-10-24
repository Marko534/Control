use std::time::Duration;

use gilrs::{Event, EventType, Gilrs};
use gtk::glib;

pub fn start<F: Fn(String) + 'static>(on_event: F) {
    let mut gilrs = match Gilrs::new() {
        Ok(g) => g,
        Err(e) => {
            eprintln!("Failed to init gilrs: {e}");
            on_event(format!("gilrs init failed: {e}"));
            return;
        }
    };

    for (id, gamepad) in gilrs.gamepads() {
        let msg = format!("Found gamepad {id}: {}", gamepad.name());
        println!("{msg}");
        on_event(msg);
    }

    glib::timeout_add_local(Duration::from_millis(10), move || {
        // Drain every pending event on each tick
        while let Some(Event { id, event, .. }) = gilrs.next_event() {
            let msg = match event {
                EventType::ButtonPressed(btn, _) => format!("{id}: {btn:?} pressed"),
                EventType::ButtonReleased(btn, _) => format!("{id}: {btn:?} released"),
                EventType::AxisChanged(axis, value, _) => {
                    format!("{id}: {axis:?} = {value:.2}")
                }
                EventType::Connected => format!("{id}: connected"),
                EventType::Disconnected => format!("{id}: disconnected"),
                other => format!("{id}: {other:?}"),
            };
            println!("{msg}");
            on_event(msg);
        }
        glib::ControlFlow::Continue
    });
}

