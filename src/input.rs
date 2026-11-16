/* window.rs
 *
 * Copyright 2026 Marko Ilioski
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use std::time::Duration;

use gilrs::{Event, EventType, Gilrs};
use gtk::glib;

use gilrs::{Axis, Button};

// #[derive(Debug, Clone, Copy)]
#[derive(Debug)]
pub enum InputEvent {
    Button { button: Button, value: f32 },
    Axis { axis: Axis, value: f32 },
    Tick,
}

pub fn start<F: FnMut(InputEvent) + 'static>(mut on_event: F) {
    let mut gilrs = match Gilrs::new() {
        Ok(g) => g,
        Err(e) => {
            eprintln!("Failed to init gilrs: {e}");
            return;
        }
    };

    for (id, _) in gilrs.gamepads() {
        describe(&gilrs, id);
    }

    glib::timeout_add_local(Duration::from_millis(4), move || {
        // Drain every pending event on each tick

        while let Some(Event { id, event, .. }) = gilrs.next_event() {
            println!("{id}: {event:?}");

            match event {
                EventType::Connected => describe(&gilrs, id),
                EventType::Disconnected => println!("gamepad {id} disconnected"),
                EventType::ButtonChanged(button, value, _) => {
                    on_event(InputEvent::Button { button, value })
                }
                EventType::AxisChanged(axis, value, _) => {
                    on_event(InputEvent::Axis { axis, value })
                }
                _ => {}
            }
        }
        on_event(InputEvent::Tick);
        glib::ControlFlow::Continue
    });
}

fn describe(gilrs: &Gilrs, id: gilrs::GamepadId) {
    let pad = gilrs.gamepad(id);
    println!(
        "gamepad {id}: {} (vendor {:04x?}, product {:04x?}, mapping: {:?}, rumble: {})",
        pad.name(),
        pad.vendor_id(),
        pad.product_id(),
        pad.mapping_source(),
        pad.is_ff_supported(),
    );
}

