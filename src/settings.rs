use std::{fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::PKGDATADIR;
use indexmap::IndexMap;

const DEFAULT_PRESET: &str = "default-config-gnome.toml";

pub type Table = IndexMap<String, Vec<String>>;

#[derive(Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum AxisBinding {
    Keys(Vec<Vec<String>>),
    Rel(Vec<String>),
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct StickConfig {
    pub analog: bool,
    pub deadzone: f32,
    pub speed: f32,
    pub threshold: f32,
    pub once_x: bool,
    pub once_y: bool,
    #[serde(
        alias = "LeftStickX",
        alias = "RightStickX",
        skip_serializing_if = "Option::is_none"
    )]
    pub x: Option<AxisBinding>,
    #[serde(
        alias = "LeftStickY",
        alias = "RightStickY",
        skip_serializing_if = "Option::is_none"
    )]
    pub y: Option<AxisBinding>,
}

impl Default for StickConfig {
    fn default() -> Self {
        Self {
            analog: false,
            deadzone: 0.15,
            speed: 4.0,
            threshold: 0.5,
            once_x: false,
            once_y: false,
            x: None,
            y: None,
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Sticks {
    pub left: StickConfig,
    pub right: StickConfig,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct General {
    pub repeat_ms: u64,
    pub trigger_threshold: f32,
    pub sprint: f32,
    pub disable: Vec<String>,
    pub autostart: bool,
}
impl Default for General {
    fn default() -> Self {
        Self {
            repeat_ms: 60,
            trigger_threshold: 0.5,
            sprint: 2.0,
            disable: Vec::new(),
            autostart: false,
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Settings {
    pub settings: General,
    pub face: Table,
    pub bumpers: Table,
    pub dpad: Table,
    pub triggers: Table,
    pub menu: Table,
    pub sticks: Sticks,
}

impl Settings {
    pub fn table(&self, group: &str) -> Option<&Table> {
        match group {
            "face" => Some(&self.face),
            "bumpers" => Some(&self.bumpers),
            "dpad" => Some(&self.dpad),
            "triggers" => Some(&self.triggers),
            "menu" => Some(&self.menu),
            _ => None,
        }
    }

    pub fn table_mut(&mut self, group: &str) -> Option<&mut Table> {
        match group {
            "face" => Some(&mut self.face),
            "bumpers" => Some(&mut self.bumpers),
            "dpad" => Some(&mut self.dpad),
            "triggers" => Some(&mut self.triggers),
            "menu" => Some(&mut self.menu),
            _ => None,
        }
    }

    pub fn all_buttons(&self) -> impl Iterator<Item = (&String, &Vec<String>)> {
        self.face
            .iter()
            .chain(&self.bumpers)
            .chain(&self.dpad)
            .chain(&self.triggers)
            .chain(&self.menu)
    }
}

pub fn config_dir() -> PathBuf {
    gtk::glib::user_config_dir().join("control")
}

fn load_text() -> String {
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

pub fn load() -> Settings {
    toml::from_str(&load_text()).unwrap_or_else(|e| {
        eprintln!("config: parse error: {e}");
        Settings::default()
    })
}

pub fn save(settings: &Settings) -> io::Result<()> {
    let text = toml::to_string_pretty(settings).map_err(io::Error::other)?;
    fs::write(config_dir().join("config.toml"), text)
}

