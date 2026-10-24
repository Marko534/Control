use std::time::Duration;

use gilrs::{Event, EventType, Gilrs};
use gtk::glib;

pub fn start() {
    let mut gilrs = match Gilrs::new() {
        Ok(g) => g,
        Err(e) => {
            eprintln!("Failed to init gilrs: {e}");
            return;
        }
    };

    for (id, gamepad) in gilrs.gamepads() {
        println!("Found gamepad {id}: {}", gamepad.name());
    }

    glib::timeout_add_local(Duration::from_millis(10), move || {
        // Drain every pending event on each tick
        while let Some(Event { id, event, .. }) = gilrs.next_event() {
            match event {
                EventType::ButtonPressed(btn, _) => println!("{id}: {btn:?} pressed"),
                EventType::ButtonReleased(btn, _) => println!("{id}: {btn:?} released"),
                EventType::AxisChanged(axis, value, _) => {
                    println!("{id}: {axis:?} = {value:.2}")
                }
                EventType::Connected => println!("{id}: connected"),
                EventType::Disconnected => println!("{id}: disconnected"),
                other => println!("{id}: {other:?}"),
            }
        }
        glib::ControlFlow::Continue
    });
}
