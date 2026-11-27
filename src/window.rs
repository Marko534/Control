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
use std::cell::RefCell;
use std::rc::Rc;

mod imp {
    use super::*;

    #[derive(Default, gtk::CompositeTemplate)]
    #[template(resource = "/me/markoilioski/Control/window.ui")]
    pub struct ControlWindow {
        // Replaced PreferencesGroups with the specific WrapBoxes
        #[template_child]
        pub wrap_face_south: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_face_east: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_face_west: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_face_north: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_bumper_left: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_bumper_right: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_menu_select: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_menu_start: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_menu_mode: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_dpad_up: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_dpad_down: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_dpad_left: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_dpad_right: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_trigger_left: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub wrap_trigger_right: TemplateChild<adw::WrapBox>,
        #[template_child]
        pub enable_toggle: TemplateChild<gtk::ToggleButton>,
        #[template_child]
        pub enable_content: TemplateChild<adw::ButtonContent>,
        #[template_child]
        pub autostart_row: TemplateChild<adw::SwitchRow>,

        pub(super) bindings: RefCell<Vec<Rc<super::BindingRow>>>,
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

        let mut add_row = |group: &str, name: &str, holder: &adw::WrapBox| {
            let b = BindingRow::new(app, &model, &names, group, name, holder);
            imp.bindings.borrow_mut().push(b);
        };

        add_row("face", "South", &imp.wrap_face_south);
        add_row("face", "East", &imp.wrap_face_east);
        add_row("face", "West", &imp.wrap_face_west);
        add_row("face", "North", &imp.wrap_face_north);

        add_row("bumpers", "LeftTrigger", &imp.wrap_bumper_left);
        add_row("bumpers", "RightTrigger", &imp.wrap_bumper_right);

        add_row("triggers", "LeftTrigger2", &imp.wrap_trigger_left);
        add_row("triggers", "RightTrigger2", &imp.wrap_trigger_right);

        add_row("dpad", "DPadUp", &imp.wrap_dpad_up);
        add_row("dpad", "DPadDown", &imp.wrap_dpad_down);
        add_row("dpad", "DPadLeft", &imp.wrap_dpad_left);
        add_row("dpad", "DPadRight", &imp.wrap_dpad_right);

        add_row("menu", "Select", &imp.wrap_menu_select);
        add_row("menu", "Start", &imp.wrap_menu_start);
        add_row("menu", "Mode", &imp.wrap_menu_mode);
    }
}

struct BindingRow {
    app: glib::WeakRef<ControlApplication>,
    // Removed `row: adw::ActionRow` since the UI handles it now
    holder: adw::WrapBox,
    model: gtk::StringList,
    names: Rc<Vec<String>>,
    group: String,
    name: String,
    drops: RefCell<Vec<gtk::DropDown>>,
}

impl BindingRow {
    fn new(
        app: &ControlApplication,
        model: &gtk::StringList,
        names: &Rc<Vec<String>>,
        group: &str,
        name: &str,
        holder: &adw::WrapBox,
    ) -> Rc<Self> {
        let this = Rc::new(Self {
            app: app.downgrade(),
            holder: holder.clone(), // Clone the UI element
            model: model.clone(),
            names: names.clone(),
            group: group.to_owned(),
            name: name.to_owned(),
            drops: RefCell::new(Vec::new()),
        });

        for key in app.binding(group, name) {
            let pos = names.iter().position(|n| *n == key).unwrap_or(0) as u32;
            this.add_drop(pos);
        }
        this.add_drop(0); // trailing "None"
        this
    }

    fn add_drop(self: &Rc<Self>, selected: u32) {
        let dd = gtk::DropDown::new(Some(self.model.clone()), gtk::Expression::NONE);
        dd.set_expression(Some(&gtk::PropertyExpression::new(
            gtk::StringObject::static_type(),
            None::<gtk::Expression>,
            "string",
        )));
        dd.set_enable_search(true);
        dd.set_selected(selected);

        let weak = Rc::downgrade(self);
        dd.connect_selected_notify(move |d| {
            if let Some(this) = weak.upgrade() {
                this.changed(d);
            }
        });

        self.holder.append(&dd);
        self.drops.borrow_mut().push(dd);
    }

    fn changed(self: &Rc<Self>, dd: &gtk::DropDown) {
        let is_none = dd.selected() == 0;
        let (idx, last) = {
            let d = self.drops.borrow();
            (d.iter().position(|x| x == dd), d.len().saturating_sub(1))
        };
        let Some(idx) = idx else { return };

        if is_none && idx != last {
            let dd = dd.clone();
            let this = self.clone();
            glib::idle_add_local_once(move || {
                this.holder.remove(&dd);
                this.drops.borrow_mut().retain(|x| x != &dd);
                this.save();
            });
            return;
        }
        if !is_none && idx == last {
            self.add_drop(0);
        }
        self.save();
    }

    fn keys(&self) -> Vec<String> {
        self.drops
            .borrow()
            .iter()
            .filter_map(|d| {
                let i = d.selected() as usize;
                (i != 0).then(|| self.names[i].clone())
            })
            .collect()
    }

    fn save(&self) {
        if let Some(app) = self.app.upgrade() {
            app.set_binding(&self.group, &self.name, self.keys());
        }
    }
}

