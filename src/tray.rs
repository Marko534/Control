use ksni::blocking::TrayMethods;
use ksni::{
    MenuItem, Tray,
    menu::{CheckmarkItem, StandardItem},
};

use ksni::blocking::Handle;
use std::sync::OnceLock;

static HANDLE: OnceLock<Handle<ControlTray>> = OnceLock::new();

pub fn set_checked(on: bool) {
    if let Some(h) = HANDLE.get() {
        h.update(|t| t.enabled = on);
    }
}

pub enum TrayMsg {
    Show,
    Quit,
    Toggle(bool),
}

struct ControlTray {
    tx: async_channel::Sender<TrayMsg>,
    enabled: bool,
}

impl Tray for ControlTray {
    fn id(&self) -> String {
        "me.markoilioski.Control".into()
    }

    fn title(&self) -> String {
        "Control".into()
    }

    fn icon_name(&self) -> String {
        "me.markoilioski.Control-symbolic".into()
    }

    // left click on the icon
    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send_blocking(TrayMsg::Show);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            CheckmarkItem {
                label: "Controller enabled".into(),
                checked: self.enabled,
                activate: Box::new(|t: &mut Self| {
                    t.enabled = !t.enabled;
                    let _ = t.tx.send_blocking(TrayMsg::Toggle(t.enabled));
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Show".into(),
                activate: Box::new(|t: &mut Self| {
                    let _ = t.tx.send_blocking(TrayMsg::Show);
                }),
                ..Default::default()
            }
            .into(),
            StandardItem {
                label: "Quit".into(),
                activate: Box::new(|t: &mut Self| {
                    let _ = t.tx.send_blocking(TrayMsg::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

/// Starts the tray on its own thread and returns a receiver for its clicks.
pub fn start() -> async_channel::Receiver<TrayMsg> {
    let (tx, rx) = async_channel::unbounded();
    let tray = ControlTray { tx, enabled: true };
    match tray.spawn() {
        Ok(handle) => {
            let _ = HANDLE.set(handle);
        }
        Err(e) => eprintln!("tray: couldn't start: {e}"),
    }
    rx
}

