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
        pub left_trigger_threshold: TemplateChild<adw::SpinRow>,
        #[template_child]
        pub right_trigger_threshold: TemplateChild<adw::SpinRow>,

        #[template_child]
        pub enable_toggle: TemplateChild<gtk::ToggleButton>,
        #[template_child]
        pub enable_content: TemplateChild<adw::ButtonContent>,
        #[template_child]
        pub autostart_row: TemplateChild<adw::SwitchRow>,

        #[template_child]
        pub sprint_row: TemplateChild<adw::SpinRow>,
        #[template_child]
        pub disable_combo: TemplateChild<adw::ExpanderRow>,

        #[template_child]
        pub left_stick_deadzone: TemplateChild<adw::SpinRow>,
        #[template_child]
        pub left_stick_speed: TemplateChild<adw::SpinRow>,
        #[template_child]
        pub left_stick_threshold: TemplateChild<adw::SpinRow>,
        #[template_child]
        pub left_x_analog: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub left_x_analog_bind: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub left_x_neg_bind: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub left_x_pos_bind: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub left_y_analog: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub left_y_analog_bind: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub left_y_neg_bind: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub left_y_pos_bind: TemplateChild<adw::ComboRow>,

        #[template_child]
        pub right_stick_deadzone: TemplateChild<adw::SpinRow>,
        #[template_child]
        pub right_stick_speed: TemplateChild<adw::SpinRow>,
        #[template_child]
        pub right_stick_threshold: TemplateChild<adw::SpinRow>,
        #[template_child]
        pub right_x_analog: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub right_x_analog_bind: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub right_x_neg_bind: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub right_x_pos_bind: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub right_y_analog: TemplateChild<adw::SwitchRow>,
        #[template_child]
        pub right_y_analog_bind: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub right_y_neg_bind: TemplateChild<adw::ComboRow>,
        #[template_child]
        pub right_y_pos_bind: TemplateChild<adw::ComboRow>,

        #[template_child]
        pub left_thumb: TemplateChild<adw::ExpanderRow>,
        #[template_child]
        pub right_thumb: TemplateChild<adw::ExpanderRow>,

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

fn button_names() -> Vec<String> {
    vec![
        "None".to_string(),
        "South".to_string(),
        "East".to_string(),
        "North".to_string(),
        "West".to_string(),
        "C".to_string(),
        "Z".to_string(),
        "LeftTrigger".to_string(),
        "LeftTrigger2".to_string(),
        "RightTrigger".to_string(),
        "RightTrigger2".to_string(),
        "Select".to_string(),
        "Start".to_string(),
        "Mode".to_string(),
        "LeftThumb".to_string(),
        "RightThumb".to_string(),
        "DPadUp".to_string(),
        "DPadDown".to_string(),
        "DPadLeft".to_string(),
        "DPadRight".to_string(),
    ]
}

const REL_OPTIONS: &[&str] = &["REL_X", "REL_Y", "REL_WHEEL", "REL_HWHEEL"];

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

        // Thumbs
        add_row("thumbs", "LeftThumb", &imp.left_thumb);
        add_row("thumbs", "RightThumb", &imp.right_thumb);

        // --- Settings: Sprint ---
        let sprint_val = app.imp().settings.borrow().settings.sprint;
        imp.sprint_row.set_value(sprint_val as f64);
        let app_clone = app.clone();
        imp.sprint_row.connect_value_notify(move |r| {
            let val = r.value() as f32;
            app_clone.modify_settings(|s| s.settings.sprint = val);
        });

        // --- Settings: Disable Combo ---
        let disable_list = app.imp().settings.borrow().settings.disable.clone();

        let mut setup_disable = |btn_name: &str, row: &adw::SwitchRow| {
            // Set initial state
            row.set_active(disable_list.contains(&btn_name.to_string()));

            let name_clone = btn_name.to_string();
            let app_clone = app.clone();
            row.connect_active_notify(move |r| {
                let is_active = r.is_active();
                let name = name_clone.clone();
                app_clone.modify_settings(|s| {
                    if is_active {
                        if !s.settings.disable.contains(&name) {
                            s.settings.disable.push(name);
                        }
                    } else {
                        s.settings.disable.retain(|x| x != &name);
                    }
                });
            });
        };

        let btn_names = Rc::new(button_names());
        let btn_refs: Vec<&str> = btn_names.iter().map(String::as_str).collect();
        let btn_model = gtk::StringList::new(&btn_refs);

        let disable_row = BindingRow::new(
            app,
            &btn_model,
            &btn_names,
            "settings",
            "disable",
            &imp.disable_combo,
        );
        imp.bindings.borrow_mut().push(disable_row);
        let (l_th, r_th) = {
            let s = app.imp().settings.borrow();
            (s.triggers.left_threshold, s.triggers.right_threshold)
        };

        imp.left_trigger_threshold.set_value(l_th as f64);
        let app_clone = app.clone();
        imp.left_trigger_threshold.connect_value_notify(move |r| {
            let val = r.value() as f32;
            app_clone.modify_settings(|s| s.triggers.left_threshold = val);
        });

        imp.right_trigger_threshold.set_value(r_th as f64);
        let app_clone = app.clone();
        imp.right_trigger_threshold.connect_value_notify(move |r| {
            let val = r.value() as f32;
            app_clone.modify_settings(|s| s.triggers.right_threshold = val);
        });

        // --- Inline Sticks Setup ---
        let mut setup_stick_spin = |stick_name: &str,
                                    spin: &adw::SpinRow,
                                    getter: fn(&mut crate::settings::StickConfig) -> &mut f32,
                                    init_val: f32| {
            spin.set_value(init_val as f64);
            let s_name = stick_name.to_owned();
            let app_clone = app.clone();

            spin.connect_value_notify(move |r| {
                let val = r.value() as f32;
                app_clone.modify_settings(|s| {
                    let cfg = if s_name == "left" {
                        &mut s.sticks.left
                    } else {
                        &mut s.sticks.right
                    };
                    *getter(cfg) = val;
                });
            });
        };

        let l_cfg = app.get_stick_config("left");
        setup_stick_spin(
            "left",
            &imp.left_stick_deadzone,
            |c| &mut c.deadzone,
            l_cfg.deadzone,
        );
        setup_stick_spin("left", &imp.left_stick_speed, |c| &mut c.speed, l_cfg.speed);
        setup_stick_spin(
            "left",
            &imp.left_stick_threshold,
            |c| &mut c.threshold,
            l_cfg.threshold,
        );

        let r_cfg = app.get_stick_config("right");
        setup_stick_spin(
            "right",
            &imp.right_stick_deadzone,
            |c| &mut c.deadzone,
            r_cfg.deadzone,
        );
        setup_stick_spin(
            "right",
            &imp.right_stick_speed,
            |c| &mut c.speed,
            r_cfg.speed,
        );
        setup_stick_spin(
            "right",
            &imp.right_stick_threshold,
            |c| &mut c.threshold,
            r_cfg.threshold,
        );

        let rel_model = gtk::StringList::new(REL_OPTIONS);
        let key_model = gtk::StringList::new(&refs);

        let mut setup_axis = |stick_name: &str,
                              axis_name: &str,
                              sw: &adw::SwitchRow,
                              ab: &adw::ComboRow,
                              nb: &adw::ComboRow,
                              pb: &adw::ComboRow| {
            ab.set_model(Some(&rel_model));
            ab.set_expression(Some(&gtk::PropertyExpression::new(
                gtk::StringObject::static_type(),
                None::<gtk::Expression>,
                "string",
            )));

            nb.set_model(Some(&key_model));
            nb.set_enable_search(true);
            nb.set_expression(Some(&gtk::PropertyExpression::new(
                gtk::StringObject::static_type(),
                None::<gtk::Expression>,
                "string",
            )));

            pb.set_model(Some(&key_model));
            pb.set_enable_search(true);
            pb.set_expression(Some(&gtk::PropertyExpression::new(
                gtk::StringObject::static_type(),
                None::<gtk::Expression>,
                "string",
            )));

            let config = app.get_stick_config(stick_name);
            let axis_cfg = if axis_name == "x" {
                &config.x
            } else {
                &config.y
            };

            if let Some(crate::settings::AxisBinding::Rel(v)) = axis_cfg {
                sw.set_active(true);
                let key = v.first().map(|s| s.as_str()).unwrap_or("");
                let idx = REL_OPTIONS.iter().position(|&x| x == key).unwrap_or(0);
                ab.set_selected(idx as u32);
            } else if let Some(crate::settings::AxisBinding::Keys(v)) = axis_cfg {
                sw.set_active(false);
                if v.len() == 2 {
                    let neg = v[0].first().map(|s| s.as_str()).unwrap_or("None");
                    let pos = v[1].first().map(|s| s.as_str()).unwrap_or("None");
                    nb.set_selected(names.iter().position(|n| n == neg).unwrap_or(0) as u32);
                    pb.set_selected(names.iter().position(|n| n == pos).unwrap_or(0) as u32);
                }
            }

            let s_name = stick_name.to_owned();
            let a_name = axis_name.to_owned();

            // Clone the app and widgets to capture them in the closure
            let app_clone = app.clone();
            let sw_clone = sw.clone();
            let ab_clone = ab.clone();
            let nb_clone = nb.clone();
            let pb_clone = pb.clone();

            // Create a shared save function wrapped in Rc
            let save: Rc<dyn Fn()> = Rc::new(move || {
                let is_analog = sw_clone.is_active();
                let binding = if is_analog {
                    let idx = ab_clone.selected() as usize;
                    crate::settings::AxisBinding::Rel(vec![REL_OPTIONS[idx].to_string()])
                } else {
                    let neg_idx = nb_clone.selected() as usize;
                    let pos_idx = pb_clone.selected() as usize;
                    let neg = if neg_idx == 0 {
                        vec![]
                    } else {
                        vec![
                            nb_clone
                                .model()
                                .unwrap()
                                .item(neg_idx as u32)
                                .unwrap()
                                .downcast::<gtk::StringObject>()
                                .unwrap()
                                .string()
                                .to_string(),
                        ]
                    };
                    let pos = if pos_idx == 0 {
                        vec![]
                    } else {
                        vec![
                            pb_clone
                                .model()
                                .unwrap()
                                .item(pos_idx as u32)
                                .unwrap()
                                .downcast::<gtk::StringObject>()
                                .unwrap()
                                .string()
                                .to_string(),
                        ]
                    };
                    crate::settings::AxisBinding::Keys(vec![neg, pos])
                };

                app_clone.modify_settings(|s| {
                    let cfg = if s_name == "left" {
                        &mut s.sticks.left
                    } else {
                        &mut s.sticks.right
                    };
                    if a_name == "x" {
                        cfg.analog_x = is_analog;
                        cfg.x = Some(binding);
                    } else {
                        cfg.analog_y = is_analog;
                        cfg.y = Some(binding);
                    }
                });
            });

            // Connect the same shared function to all signals
            let save_sw = save.clone();
            sw.connect_active_notify(move |_| save_sw());

            let save_ab = save.clone();
            ab.connect_selected_notify(move |_| save_ab());

            let save_nb = save.clone();
            nb.connect_selected_notify(move |_| save_nb());

            let save_pb = save.clone();
            pb.connect_selected_notify(move |_| save_pb());
        };

        setup_axis(
            "left",
            "x",
            &imp.left_x_analog,
            &imp.left_x_analog_bind,
            &imp.left_x_neg_bind,
            &imp.left_x_pos_bind,
        );
        setup_axis(
            "left",
            "y",
            &imp.left_y_analog,
            &imp.left_y_analog_bind,
            &imp.left_y_neg_bind,
            &imp.left_y_pos_bind,
        );
        setup_axis(
            "right",
            "x",
            &imp.right_x_analog,
            &imp.right_x_analog_bind,
            &imp.right_x_neg_bind,
            &imp.right_x_pos_bind,
        );
        setup_axis(
            "right",
            "y",
            &imp.right_y_analog,
            &imp.right_y_analog_bind,
            &imp.right_y_neg_bind,
            &imp.right_y_pos_bind,
        );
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
            let keys = self.keys();
            let group = self.group.clone();
            let name = self.name.clone();
            app.modify_settings(|s| s.set_binding(&group, &name, keys));
        }
    }
}

