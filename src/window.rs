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

use crate::application::ControlApplication;
use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gio, glib};
use std::rc::Rc;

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
        pub trigger_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        pub bumper_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        pub menu_group: TemplateChild<adw::PreferencesGroup>,
        #[template_child]
        pub enable_toggle: TemplateChild<gtk::ToggleButton>,
        #[template_child]
        pub enable_content: TemplateChild<adw::ButtonContent>,
        #[template_child]
        pub autostart_row: TemplateChild<adw::SwitchRow>,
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

fn key_names() -> Vec<String> {
    let mut v = vec!["None".to_string(), "SPRINT".to_string()];
    for code in 1..=0x2ffu32 {
        if let Some(k) = evdev_rs::enums::int_to_ev_key(code) {
            v.push(format!("{k:?}"));
        }
    }
    v
}

const FACE: &[&str] = &["South", "East", "West", "North"];
const DPAD: &[&str] = &["DPadUp", "DPadDown", "DPadLeft", "DPadRight"];
const BUMPERS: &[&str] = &["LeftTrigger", "RightTrigger"];
const TRIGGERS: &[&str] = &["LeftTrigger2", "RightTrigger2"];
const MENU: &[&str] = &["Select", "Start", "Mode"];

impl ControlWindow {
    pub fn new(app: &ControlApplication) -> Self {
        let win: Self = glib::Object::builder().property("application", app).build();
        win.populate(app);

        let (connected, enabled) = app.status();
        win.update_status(connected, enabled);

        let row = &win.imp().autostart_row;
        row.set_active(app.imp().settings.borrow().settings.autostart);
        let weak = app.downgrade();
        row.connect_active_notify(move |r| {
            if let Some(app) = weak.upgrade() {
                app.set_autostart(r.is_active());
            }
        });

        let weak = app.downgrade();
        win.imp().enable_toggle.connect_toggled(move |b| {
            if let Some(app) = weak.upgrade() {
                app.set_controller_enabled(b.is_active());
            }
        });
        win
    }

    pub fn update_status(&self, connected: bool, enabled: bool) {
        let imp = self.imp();
        let (css, label, icon) = match (connected, enabled) {
            (false, _) => ("error", "Disconnect", "menu-disconnect-symbolic"),
            (true, false) => ("warning", "Disabled", "menu-disabled-symbolic"),
            (true, true) => ("success", "Enabled", "menu-enabled-symbolic"),
        };

        for c in ["error", "warning", "success"] {
            imp.enable_toggle.remove_css_class(c);
        }
        imp.enable_toggle.add_css_class(css);
        imp.enable_content.set_label(label);
        imp.enable_content.set_icon_name(icon);

        if imp.enable_toggle.is_active() != enabled {
            imp.enable_toggle.set_active(enabled);
        }
    }

    fn populate(&self, app: &ControlApplication) {
        let imp = self.imp();
        let names = Rc::new(key_names());
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let model = gtk::StringList::new(&refs);

        let groups: [(&adw::PreferencesGroup, &str, &[&str]); 5] = [
            (&imp.face_group, "face", FACE),
            (&imp.dpad_group, "dpad", DPAD),
            (&imp.bumper_group, "bumpers", BUMPERS),
            (&imp.trigger_group, "triggers", TRIGGERS),
            (&imp.menu_group, "menu", MENU),
        ];

        for (widget, group, buttons) in groups {
            for name in buttons {
                widget.add(&make_row(app, &model, &names, group, name));
            }
        }
    }
}

fn make_row(
    app: &ControlApplication,
    model: &gtk::StringList,
    names: &Rc<Vec<String>>,
    group: &str,
    name: &str,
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

    let keys = app.binding(group, name);
    let first = keys.first().map(String::as_str).unwrap_or("None");
    row.set_selected(names.iter().position(|n| n == first).unwrap_or(0) as u32);
    if keys.len() > 1 {
        row.set_subtitle(&keys.join(" + "));
    }

    let weak = app.downgrade();
    let names = names.clone();
    let group = group.to_owned();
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
        app.set_binding(&group, &name, keys);
    });

    row
}

