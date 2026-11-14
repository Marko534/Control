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

use adw::subclass::prelude::*;
use adw::prelude::*;
use gtk::{gio, glib};

mod imp {
    use super::*;

    #[derive(Debug, Default, gtk::CompositeTemplate)]
    #[template(resource = "/me/markoilioski/Control/window.ui")]
    pub struct ControlWindow {
        #[template_child]
        pub face_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        pub dpad_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        pub triggers_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        pub menu_group: TemplateChild<adw::PreferencesGroup>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ControlWindow {
        const NAME: &'static str = "ControlWindow";
        type Type = super::ControlWindow;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for ControlWindow {
        fn constructed(&self) {
            self.parent_constructed();

            // let label = self.label.clone();
            // let mut mapper = match crate::mapper::Mapper::new(&crate::settings::load_text()) {
            //     Ok(m) => m,
            //     Err(e) => {
            //         label.set_label(&format!("uinput unavailable: {e}"));
            //         return;
            //     }
            // };

            // crate::input::start(move |ev| {
            //     if matches!(ev, crate::input::InputEvent::Button { .. }) {
            //         label.set_label(&format!("{ev:?}"));
            //     }
            //     mapper.handle(ev);
            // });
        }
    }
    impl WidgetImpl for ControlWindow {}
    impl WindowImpl for ControlWindow {}
    impl ApplicationWindowImpl for ControlWindow {}
    impl AdwApplicationWindowImpl for ControlWindow {}
}

glib::wrapper! {
    pub struct ControlWindow(ObjectSubclass<imp::ControlWindow>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap,
                    gtk::Accessible,  gtk::Buildable, gtk::ConstraintTarget,
                    gtk::Native, gtk::Root, gtk::ShortcutManager;
}

use std::rc::Rc;

use crate::application::ControlApplication;

// (button name, lives under [triggers] instead of [buttons])
const FACE: &[(&str, bool)] = &[
    ("South", false),
    ("East", false),
    ("West", false),
    ("North", false),
];
const DPAD: &[(&str, bool)] = &[
    ("DPadUp", false),
    ("DPadDown", false),
    ("DPadLeft", false),
    ("DPadRight", false),
];
const TRIGGERS: &[(&str, bool)] = &[
    ("LeftTrigger", true),
    ("LeftTrigger2", true),
    ("RightTrigger", true),
    ("RightTrigger2", true),
];
const MENU: &[(&str, bool)] = &[("Select", false), ("Start", false), ("Mode", false)];

fn key_names() -> Vec<String> {
    let mut v = vec!["None".to_string(), "SPRINT".to_string()];
    for code in 1..=0x2ffu32 {
        if let Some(k) = evdev_rs::enums::int_to_ev_key(code) {
            v.push(format!("{k:?}"));
        }
    }
    v
}

impl ControlWindow {
    pub fn new(app: &ControlApplication) -> Self {
        let win: Self = glib::Object::builder().property("application", app).build();
        win.populate(app);
        win
    }

    fn populate(&self, app: &ControlApplication) {
        let imp = self.imp();
        let names = Rc::new(key_names());
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let model = gtk::StringList::new(&refs);

        let groups: [(&adw::PreferencesGroup, &[(&str, bool)]); 4] = [
            (&imp.face_group, FACE),
            (&imp.dpad_group, DPAD),
            (&imp.triggers_group, TRIGGERS),
            (&imp.menu_group, MENU),
        ];

        for (group, items) in groups {
            for (name, trigger) in items {
                group.add(&make_row(app, &model, &names, name, *trigger));
            }
        }
    }
}

fn make_row(
    app: &ControlApplication,
    model: &gtk::StringList,
    names: &Rc<Vec<String>>,
    name: &str,
    trigger: bool,
) -> adw::ComboRow {
    let row = adw::ComboRow::new();
    row.set_title(name);
    row.set_model(Some(model));
    row.set_enable_search(true);
    row.set_expression(Some(&gtk::PropertyExpression::new(
        gtk::StringObject::static_type(),
        None::<gtk::Expression>,
        "string",
    )));

    // current value from the config
    let keys = app.binding(name, trigger);
    let first = keys.first().map(String::as_str).unwrap_or("None");
    row.set_selected(names.iter().position(|n| n == first).unwrap_or(0) as u32);
    if keys.len() > 1 {
        row.set_subtitle(&keys.join(" + ")); // chord: shown in full
    }

    // connect after setting the initial value, or it would fire immediately
    let weak = app.downgrade();
    let names = names.clone();
    let name = name.to_owned();
    row.connect_selected_notify(move |r| {
        let Some(app) = weak.upgrade() else { return };
        let Some(key) = names.get(r.selected() as usize) else {
            return;
        };
        let keys = if key == "None" {
            Vec::new()
        } else {
            vec![key.clone()]
        };
        r.set_subtitle("");
        app.set_binding(&name, trigger, keys);
    });

    row
}

