use ksni::blocking::TrayMethods;
use ksni::{menu::StandardItem, MenuItem, Tray};

pub enum TrayMsg {
    Show,
    Quit,
}

struct ControlTray {
    tx: async_channel::Sender<TrayMsg>,
}

impl Tray for ControlTray {
    fn id(&self) -> String {
        "me.markoilioski.Control".into()
    }

    fn title(&self) -> String {
        "Control".into()
    }

    fn icon_name(&self) -> String {
        "me.markoilioski.Control".into()
    }

    // left click on the icon
    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send_blocking(TrayMsg::Show);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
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


    let tray = ControlTray { tx };
    match tray.spawn() {
        Ok(handle) => std::mem::forget(handle),
        Err(e) => eprintln!("tray: couldn't start: {e}"),
    }
    rx
}
