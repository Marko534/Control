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

use gilrs::{Axis, Button};
use gilrs::{Event, EventType, Gilrs};
use gtk::glib;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadKind {
    Xbox,
    PlayStation,
    Nintendo,
    Generic,
}

pub fn classify(pad: &gilrs::Gamepad) -> PadKind {
    // 1. vendor id is the most reliable signal
    match pad.vendor_id() {
        Some(0x045e) => return PadKind::Xbox,        // Microsoft
        Some(0x054c) => return PadKind::PlayStation, // Sony
        Some(0x057e) => return PadKind::Nintendo,    // Nintendo
        _ => {}
    }

    // 2. fall back to the name, for clones that report another vendor
    let name = pad.name().to_lowercase();
    if name.contains("xbox") || name.contains("x-box") || name.contains("xinput") {
        PadKind::Xbox
    } else if name.contains("playstation")
        || name.contains("dualsense")
        || name.contains("dualshock")
        || name.contains("ps5")
        || name.contains("ps4")
    {
        PadKind::PlayStation
    } else if name.contains("nintendo")
        || name.contains("switch")
        || name.contains("pro controller")
        || name.contains("joy-con")
    {
        PadKind::Nintendo
    } else {
        PadKind::Generic
    }
}

// #[derive(Debug, Clone, Copy)]
#[derive(Debug)]
pub enum InputEvent {
    Button { button: Button, value: f32 },
    Axis { axis: Axis, value: f32 },
    Tick,
    Pads(usize),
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

    let mut last_count: Option<usize> = None;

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

        let count = gilrs.gamepads().filter(|(_, g)| g.is_connected()).count();
        if last_count != Some(count) {
            last_count = Some(count);
            on_event(InputEvent::Pads(count));
        }
        on_event(InputEvent::Tick);
        glib::ControlFlow::Continue
    });
}

fn describe(gilrs: &Gilrs, id: gilrs::GamepadId) {
    let pad = gilrs.gamepad(id);
    println!(
        "gamepad {id}: {} (vendor {:04x?}, product {:04x?}, mapping: {:?}, type: {:?})",
        pad.name(),
        pad.vendor_id(),
        pad.product_id(),
        pad.mapping_source(),
        classify(&pad),
    );
}

