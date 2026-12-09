/* application.rs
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

use std::cell::RefCell;

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{gio, glib};

use crate::autostart;
use crate::config::VERSION;
use crate::input::{self, InputEvent};
use crate::mapper::Mapper;
use crate::settings::{self, Settings};
use crate::tray::{self, TrayMsg};
use crate::window::ControlWindow;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct ControlApplication {
        pub hold: RefCell<Option<gio::ApplicationHoldGuard>>,
        pub mapper: RefCell<Option<Mapper>>,
        pub settings: RefCell<Settings>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for ControlApplication {
        const NAME: &'static str = "ControlApplication";
        type Type = super::ControlApplication;
        type ParentType = adw::Application;
    }

    impl ObjectImpl for ControlApplication {
        fn constructed(&self) {
            self.parent_constructed();
            let obj = self.obj();
            obj.setup_gactions();
            obj.set_accels_for_action("app.quit", &["<control>q"]);
        }
    }

    impl ApplicationImpl for ControlApplication {
        fn startup(&self) {
            self.parent_startup();
            let app = self.obj();

            *self.hold.borrow_mut() = Some(app.hold());
            *self.settings.borrow_mut() = settings::load();

            app.setup_mapper();
            app.setup_input();
            app.setup_tray();
        }

        fn activate(&self) {
            let app = self.obj();
            let window = app
                .active_window()
                .unwrap_or_else(|| ControlWindow::new(&*app).upcast());
            window.present();
        }
    }

    impl GtkApplicationImpl for ControlApplication {}
    impl AdwApplicationImpl for ControlApplication {}
}

glib::wrapper! {
    pub struct ControlApplication(ObjectSubclass<imp::ControlApplication>)
        @extends gio::Application, gtk::Application, adw::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl ControlApplication {
    pub fn new(application_id: &str, flags: &gio::ApplicationFlags) -> Self {
        glib::Object::builder()
            .property("application-id", application_id)
            .property("flags", flags)
            .property("resource-base-path", "/me/markoilioski/Control")
            .build()
    }

    fn setup_gactions(&self) {
        let quit_action = gio::ActionEntry::builder("quit")
            .activate(move |app: &Self, _, _| app.quit())
            .build();
        let about_action = gio::ActionEntry::builder("about")
            .activate(move |app: &Self, _, _| app.show_about())
            .build();
        self.add_action_entries([quit_action, about_action]);
    }

    fn setup_mapper(&self) {
        let imp = self.imp();
        match Mapper::new(&imp.settings.borrow()) {
            Ok(m) => *imp.mapper.borrow_mut() = Some(m),
            Err(e) => eprintln!("uinput unavailable: {e}"),
        }
    }

    fn setup_input(&self) {
        let weak = self.downgrade();
        input::start(move |ev| {
            let Some(app) = weak.upgrade() else { return };
            let is_pads = matches!(ev, InputEvent::Pads(_));

            if let Some(Some(on)) = app.with_mapper(|m| m.handle(ev)) {
                // the disable combo flipped the state
                tray::set_checked(on);
                app.show_notification(on);
                app.refresh_status();
            } else if is_pads {
                app.refresh_status();
            }
        });
    }

    fn setup_tray(&self) {
        let app = self.clone();
        let rx = tray::start();
        glib::spawn_future_local(async move {
            while let Ok(msg) = rx.recv().await {
                match msg {
                    TrayMsg::Show => app.activate(),
                    TrayMsg::Quit => {
                        app.imp().hold.borrow_mut().take();
                        app.quit();
                    }
                    TrayMsg::Toggle(on) => {
                        app.set_controller_enabled(on);
                        app.show_notification(on);
                    }
                }
            }
        });
    }

    pub fn with_mapper<R>(&self, f: impl FnOnce(&mut Mapper) -> R) -> Option<R> {
        self.imp().mapper.borrow_mut().as_mut().map(f)
    }

    pub fn status(&self) -> (bool, bool) {
        self.with_mapper(|m| m.status()).unwrap_or((false, false))
    }

    pub fn refresh_status(&self) {
        let (connected, enabled) = self.status();
        for w in self.windows() {
            if let Ok(win) = w.downcast::<ControlWindow>() {
                win.update_status(connected, enabled);
            }
        }
    }

    pub fn set_controller_enabled(&self, on: bool) {
        self.with_mapper(|m| m.set_enabled(on));
        tray::set_checked(on);
        self.refresh_status();
    }

    pub fn binding(&self, group: &str, name: &str) -> Vec<String> {
        self.imp().settings.borrow().get_binding(group, name)
    }

    pub fn apply_settings(&self) {
        let s = self.imp().settings.borrow().clone();
        if let Err(e) = settings::save(&s) {
            eprintln!("config: couldn't save: {e}");
        }
        self.with_mapper(|m| m.reload(&s));
    }

    pub fn set_autostart(&self, on: bool) {
        self.imp().settings.borrow_mut().settings.autostart = on;
        let s = self.imp().settings.borrow().clone();
        if let Err(e) = settings::save(&s) {
            eprintln!("config: couldn't save: {e}");
        }
        glib::spawn_future_local(async move {
            match autostart::set(on).await {
                Ok(()) => println!("autostart request sent (requested={on})"),
                Err(e) => eprintln!("autostart: {e}"),
            }
        });
    }

    pub fn get_stick_config(&self, stick_name: &str) -> crate::settings::StickConfig {
        let s = self.imp().settings.borrow();
        if stick_name == "left" {
            s.sticks.left.clone()
        } else {
            s.sticks.right.clone()
        }
    }

    pub fn modify_settings(&self, f: impl FnOnce(&mut Settings)) {
        let mut settings = self.imp().settings.borrow_mut();
        f(&mut settings);
        drop(settings);
        self.apply_settings();
    }

    pub fn show_notification(&self, on: bool) {
        let text = if on {
            "Controller enabled"
        } else {
            "Controller disabled"
        };
        let n = gio::Notification::new(text);

        // TODO: change the icon to a custom icon
        n.set_priority(gio::NotificationPriority::Urgent);
        self.send_notification(Some("controller-state"), &n);

        let app = self.clone();
        glib::timeout_add_seconds_local_once(2, move || {
            app.withdraw_notification("controller-state");
        });
    }

    fn show_about(&self) {
        let window = self.active_window().unwrap();
        let about = adw::AboutDialog::builder()
            .application_name("Control")
            .application_icon("me.markoilioski.Control")
            .developer_name("Marko Ilioski")
            .version(VERSION)
            .developers(vec!["Marko Ilioski"])
            // Translators: Replace "translator-credits" with your name/username, and optionally an email or URL.
            .translator_credits(&gettext("translator-credits"))
            .website("https://github.com/Marko534/Control")
            .copyright("© 2026 Marko Ilioski")
            .build();

        about.add_link("Donate with Patreon", "https://www.patreon.com/markoIlioski");
        about.add_link("Donate with Ko-fi", "https://ko-fi.com/markoilioski");
        // about.add_link("Donate with PayPal", "https://paypal.me/yourlink");

        about.present(Some(&window));
    }
}

