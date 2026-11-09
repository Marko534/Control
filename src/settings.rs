use std::{
    fs, io, path::{PathBuf},
};

use crate::config::PKGDATADIR;

// Preset used to create config.toml when it's missing
const DEFAULT_PRESET: &str = "default-config-gnome.toml";

/// Where Meson installs data/config (e.g. /app/share/control/config)

pub fn config_dir() -> PathBuf {
    gtk::glib::user_config_dir().join("control")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.toml")
}

pub fn load_text() -> String {
    let src = PathBuf::from(PKGDATADIR).join("config");
    let dir = config_dir();

    let prepare = || -> io::Result<()> {
        let presets = dir.join("presets");
        fs::create_dir_all(&presets)?;

        for entry in fs::read_dir(&src)? {
            let path = entry?.path();
            let target = presets.join(path.file_name().unwrap());
            if !target.exists() {
                fs::copy(&path, target)?;
            }
        }

        let config = dir.join("config.toml");
        if !config.exists() {
            fs::copy(presets.join(DEFAULT_PRESET), config)?;
        }
        Ok(())
    };

    if let Err(e) = prepare() {
        eprintln!("config: couldn't prepare {}: {e}", dir.display());
    }

    fs::read_to_string(dir.join("config.toml")).unwrap_or_else(|e| {
        eprintln!("config: couldn't read config.toml: {e}");
        String::new()
    })
}
