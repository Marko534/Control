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

        #[template_child]
        pub face_south: TemplateChild<adw::ExpanderRow>,
        #[template_child]
        pub face_east: TemplateChild<adw::ExpanderRow>,
        #[template_child]
        pub face_west: TemplateChild<adw::ExpanderRow>,
        #[template_child]
        pub face_north: TemplateChild<adw::ExpanderRow>,

        #[template_child]
        pub bumper_left: TemplateChild<adw::ExpanderRow>,
        #[template_child]
        pub bumper_right: TemplateChild<adw::ExpanderRow>,

        #[template_child]
        pub menu_select: TemplateChild<adw::ExpanderRow>,
        #[template_child]
        pub menu_start: TemplateChild<adw::ExpanderRow>,
        #[template_child]
        pub menu_mode: TemplateChild<adw::ExpanderRow>,

        #[template_child]
        pub dpad_up: TemplateChild<adw::ExpanderRow>,
        #[template_child]
        pub dpad_down: TemplateChild<adw::ExpanderRow>,
        #[template_child]
        pub dpad_left: TemplateChild<adw::ExpanderRow>,
        #[template_child]
        pub dpad_right: TemplateChild<adw::ExpanderRow>,

        #[template_child]
        pub trigger_left: TemplateChild<adw::ExpanderRow>,
        #[template_child]
        pub trigger_right: TemplateChild<adw::ExpanderRow>,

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

        let mut add_row = |group: &str, name: &str, expander: &adw::ExpanderRow| {
            let b = BindingRow::new(app, &model, &names, group, name, expander);
            imp.bindings.borrow_mut().push(b);
        };

        // Face
        add_row("face", "South", &imp.face_south);
        add_row("face", "East", &imp.face_east);
        add_row("face", "West", &imp.face_west);
        add_row("face", "North", &imp.face_north);

        // Bumpers
        add_row("bumpers", "LeftTrigger", &imp.bumper_left);
        add_row("bumpers", "RightTrigger", &imp.bumper_right);

        // Menu
        add_row("menu", "Select", &imp.menu_select);
        add_row("menu", "Start", &imp.menu_start);
        add_row("menu", "Mode", &imp.menu_mode);

        // Dpad
        add_row("dpad", "DPadUp", &imp.dpad_up);
        add_row("dpad", "DPadDown", &imp.dpad_down);
        add_row("dpad", "DPadLeft", &imp.dpad_left);
        add_row("dpad", "DPadRight", &imp.dpad_right);

        // Triggers
        add_row("triggers", "LeftTrigger2", &imp.trigger_left);
        add_row("triggers", "RightTrigger2", &imp.trigger_right);
    }
}

struct BindingRow {
    app: glib::WeakRef<ControlApplication>,
    expander: adw::ExpanderRow,
    model: gtk::StringList,
    names: Rc<Vec<String>>,
    group: String,
    name: String,
    rows: RefCell<Vec<adw::ComboRow>>,
}

impl BindingRow {
    fn new(
        app: &ControlApplication,
        model: &gtk::StringList,
        names: &Rc<Vec<String>>,
        group: &str,
        name: &str,
        expander: &adw::ExpanderRow,
    ) -> Rc<Self> {
        let this = Rc::new(Self {
            app: app.downgrade(),
            expander: expander.clone(),
            model: model.clone(),
            names: names.clone(),
            group: group.to_owned(),
            name: name.to_owned(),
            rows: RefCell::new(Vec::new()),
        });

        for key in app.binding(group, name) {
            let pos = names.iter().position(|n| *n == key).unwrap_or(0) as u32;
            this.add_row(pos);
        }
        this.add_row(0);
        this.update_subtitle();
        this
    }

    fn add_row(self: &Rc<Self>, selected: u32) {
        let row = adw::ComboRow::new();
        row.set_model(Some(&self.model));
        row.set_enable_search(true);
        row.set_expression(Some(&gtk::PropertyExpression::new(
            gtk::StringObject::static_type(),
            None::<gtk::Expression>,
            "string",
        )));
        row.set_selected(selected);

        let weak = Rc::downgrade(self);
        row.connect_selected_notify(move |r| {
            if let Some(this) = weak.upgrade() {
                this.changed(r);
            }
        });

        self.expander.add_row(&row);
        self.rows.borrow_mut().push(row);
        self.renumber();
    }

    fn changed(self: &Rc<Self>, row: &adw::ComboRow) {
        let is_none = row.selected() == 0;
        let (idx, last) = {
            let rows = self.rows.borrow();
            (
                rows.iter().position(|r| r == row),
                rows.len().saturating_sub(1),
            )
        };
        let Some(idx) = idx else { return };

        if is_none && idx != last {

            let row = row.clone();
            let this = self.clone();
            glib::idle_add_local_once(move || {
                this.expander.remove(&row);
                this.rows.borrow_mut().retain(|r| r != &row);
                this.renumber();
                this.save();
            });
            return;
        }
        if !is_none && idx == last {
            self.add_row(0);
        }
        self.save();
    }

    fn renumber(&self) {
        for (i, r) in self.rows.borrow().iter().enumerate() {
            r.set_title(&format!("Key {}", i + 1));
        }
    }

    fn keys(&self) -> Vec<String> {
        self.rows
            .borrow()
            .iter()
            .filter_map(|r| {
                let i = r.selected() as usize;
                (i != 0).then(|| self.names[i].clone())
            })
            .collect()
    }

    fn update_subtitle(&self) {
        let keys = self.keys();
        self.expander.set_subtitle(&if keys.is_empty() {
            "None".to_string()
        } else {
            keys.join(" + ")
        });
    }

    fn save(&self) {
        self.update_subtitle();
        if let Some(app) = self.app.upgrade() {
            app.set_binding(&self.group, &self.name, self.keys());
        }
    }
}
