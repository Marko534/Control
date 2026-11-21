use ashpd::desktop::background::Background;

/// Returns whether autostart is actually enabled after the request.
pub async fn set(on: bool) -> ashpd::Result<bool> {
    let response = Background::request()
        .reason("Start the controller mapper at login")
        .auto_start(on)
        .command(&["control", "--gapplication-service"])
        .dbus_activatable(false)
        .send()
        .await?
        .response()?;

    Ok(response.auto_start())
}

