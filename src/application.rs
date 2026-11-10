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

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{gio, glib};

use crate::ControlWindow;
use crate::config::VERSION;

<<<<<<< Updated upstream
<<<<<<< HEAD
<<<<<<< Updated upstream
=======
use std::cell::RefCell;

>>>>>>> Stashed changes
=======
use std::{cell::RefCell, rc::Rc};
=======
use std::cell::RefCell;
>>>>>>> Stashed changes

>>>>>>> 6605128 (Added an enable and disaable button draft)
mod imp {
    use super::*;

    #[derive(Default)]
    pub struct ControlApplication {
<<<<<<< HEAD
<<<<<<< Updated upstream
        hold: std::cell::RefCell<Option<gio::ApplicationHoldGuard>>,
=======
        pub hold: RefCell<Option<gio::ApplicationHoldGuard>>,
        pub mapper: RefCell<Option<crate::mapper::Mapper>>,
        pub settings: RefCell<crate::settings::Settings>,
<<<<<<< Updated upstream
>>>>>>> Stashed changes
=======
        pub hold: RefCell<Option<gio::ApplicationHoldGuard>>,
>>>>>>> 6605128 (Added an enable and disaable button draft)
=======
>>>>>>> Stashed changes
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
            *self.hold.borrow_mut() = Some(self.obj().hold());

<<<<<<< Updated upstream
<<<<<<< HEAD
<<<<<<< Updated upstream
            // keep the app alive when the last window closes
 *self.hold.borrow_mut() = Some(self.obj().hold());
=======
            let mapper = match crate::mapper::Mapper::new(&crate::settings::load_text()) {
                Ok(m) => Some(Rc::new(RefCell::new(m))),
                Err(e) => {
                    eprintln!("uinput unavailable: {e}");
                    None
                }
            };
>>>>>>> 6605128 (Added an enable and disaable button draft)
=======
            *self.settings.borrow_mut() = crate::settings::load();
>>>>>>> Stashed changes

            match crate::mapper::Mapper::new(&self.settings.borrow()) {
                Ok(m) => *self.mapper.borrow_mut() = Some(m),
                Err(e) => eprintln!("uinput unavailable: {e}"),
            }

<<<<<<< Updated upstream
<<<<<<< HEAD

            match crate::mapper::Mapper::new(&crate::settings::load_text()) {
                Ok(mut mapper) => crate::input::start(move |ev| mapper.handle(ev)),
                Err(e) => eprintln!("uinput unavailable: {e}"),
            }
=======
            *self.settings.borrow_mut() = crate::settings::load();
=======
=======
            let weak = self.obj().downgrade();
            crate::input::start(move |ev| {
                if let Some(app) = weak.upgrade() {
                    app.with_mapper(|m| m.handle(ev));
                }
            });

>>>>>>> Stashed changes
            let app = self.obj().clone();
            let rx = crate::tray::start();
            glib::spawn_future_local(async move {
                while let Ok(msg) = rx.recv().await {
                    match msg {
                        crate::tray::TrayMsg::Show => app.activate(),
                        crate::tray::TrayMsg::Quit => {
                            app.imp().hold.borrow_mut().take();
                            app.quit();
                        }
                        crate::tray::TrayMsg::Toggle(on) => {
                            app.with_mapper(|m| m.set_enabled(on));
                        }
                    }
                }
            });
        }
<<<<<<< Updated upstream
>>>>>>> 6605128 (Added an enable and disaable button draft)

            match crate::mapper::Mapper::new(&self.settings.borrow()) {
                Ok(m) => *self.mapper.borrow_mut() = Some(m),
                Err(e) => eprintln!("uinput unavailable: {e}"),
            }

            let weak = self.obj().downgrade();
            crate::input::start(move |ev| {
                if let Some(app) = weak.upgrade() {
                    app.with_mapper(|m| m.handle(ev));
                }
            });

            let app = self.obj().clone();
            let rx = crate::tray::start();
            glib::spawn_future_local(async move {
                while let Ok(msg) = rx.recv().await {
                    match msg {
                        crate::tray::TrayMsg::Show => app.activate(),
                        crate::tray::TrayMsg::Quit => {
                            app.imp().hold.borrow_mut().take();
                            app.quit();
                        }
                        crate::tray::TrayMsg::Toggle(on) => {
                            app.with_mapper(|m| m.set_enabled(on));
                        }
                    }
                }
            });
>>>>>>> Stashed changes
        }
=======
>>>>>>> Stashed changes
        fn activate(&self) {
            let application = self.obj();
            let window = application.active_window().unwrap_or_else(|| {
                let window = ControlWindow::new(&*application);
                window.upcast()
            });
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

    pub fn apply_settings(&self) {
        let s = self.imp().settings.borrow().clone();
        if let Err(e) = crate::settings::save(&s) {
            eprintln!("config: couldn't save: {e}");
        }
        self.with_mapper(|m| m.reload(&s));
    }

    pub fn with_mapper<R>(&self, f: impl FnOnce(&mut crate::mapper::Mapper) -> R) -> Option<R> {
        self.imp().mapper.borrow_mut().as_mut().map(f)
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
            .copyright("© 2026 Marko Ilioski")
            .build();

        about.present(Some(&window));
    }
}

