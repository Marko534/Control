use gtk::{gio, glib, prelude::*};

pub async fn set(on: bool) -> Result<(), glib::Error> {
    let conn = gio::bus_get_future(gio::BusType::Session).await?;

    let opts = glib::VariantDict::new(None);
    opts.insert("reason", "Start the controller mapper at login");
    opts.insert("autostart", on);
    opts.insert("commandline", vec!["control", "--gapplication-service"]);

    let params = glib::Variant::tuple_from_iter(["".to_variant(), opts.end()]);
    conn.call_future(
        Some("org.freedesktop.portal.Desktop"),
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Background",
        "RequestBackground",
        Some(&params),
        None,
        gio::DBusCallFlags::NONE,
        -1,
    )
    .await?;
    Ok(())
}

