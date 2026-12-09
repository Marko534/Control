<div align="center">
  <img width="64" alt="me markoilioski Control" src="https://github.com/user-attachments/assets/954d6405-92eb-40c0-b111-04669e4c3f99" />
  <h1 align="center">Control</h1>
  <p align="center">Control your desktop with a gamepad
</p>
</div>

<img width="950" height="700" alt="Screenshot From 2026-12-09 18-42-15" src="https://github.com/user-attachments/assets/fa0863b7-0c61-4ee5-82ab-8d7db7ff0328" />

<img width="950" height="700" alt="Screenshot From 2026-12-09 18-48-24" src="https://github.com/user-attachments/assets/84b85331-a092-4b53-9a22-91cd7e02951d" />

## About

Use a gamepad as a keyboard and mouse. Move the cursor and scroll with the sticks, and turn any button into a key press or a shortcut. All buttons are customisable.

## Install
Download the latest release and install with flatpak.
(Flathub maybe soon)

## Build and Contribute
I like to use [Builder](https://apps.gnome.org/Builder/).

You can also build it and install it from terminal:
```bash
flatpak run --command=flathub-build org.flatpak.Builder --install me.markoilioski.Control.json
```

If you change Carg.toml run:
```bash
python flatpak-cargo-generator.py Cargo.lock -o cargo-sources.json
```

## Translation
(TODO!)
