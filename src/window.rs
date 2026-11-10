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
use gtk::prelude::*;
use gtk::{gio, glib};

mod imp {
    use super::*;

    #[derive(Debug, Default, gtk::CompositeTemplate)]
    #[template(resource = "/me/markoilioski/Control/window.ui")]
    pub struct ControlWindow {
        // Template widgets
        #[template_child]
        pub label: TemplateChild<gtk::Label>,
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

impl ControlWindow {
    pub fn new<P: IsA<gtk::Application>>(application: &P) -> Self {
        glib::Object::builder()
            .property("application", application)
            .build()
    }
}

