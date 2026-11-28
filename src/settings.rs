use crate::config::PKGDATADIR;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

const DEFAULT_PRESET: &str = "default-config-gnome.toml";

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Settings {
    pub settings: General,
    pub face: FaceButtons,
    pub bumpers: Bumpers,
    pub triggers: Triggers,
    pub dpad: DPad,
    pub menu: MenuButtons,
    pub thumbs: Thumbs,
    pub sticks: Sticks,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct General {
    pub sprint: f32,
    pub disable: Vec<String>,
    pub autostart: bool,
}

impl Default for General {
    fn default() -> Self {
        Self {
            sprint: 2.0,
            disable: Vec::new(),
            autostart: false,
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct FaceButtons {
    pub south: Vec<String>,
    pub east: Vec<String>,
    pub west: Vec<String>,
    pub north: Vec<String>,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Bumpers {
    pub left: Vec<String>,
    pub right: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Triggers {
    pub left: Vec<String>,
    pub left_threshold: f32,
    pub right: Vec<String>,
    pub right_threshold: f32,
}

impl Default for Triggers {
    fn default() -> Self {
        Self {
            left: Vec::new(),
            left_threshold: 0.5,
            right: Vec::new(),
            right_threshold: 0.5,
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct DPad {
    pub up: Vec<String>,
    pub down: Vec<String>,
    pub left: Vec<String>,
    pub right: Vec<String>,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct MenuButtons {
    pub select: Vec<String>,
    pub start: Vec<String>,
    pub mode: Vec<String>,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Thumbs {
    pub left: Vec<String>,
    pub right: Vec<String>,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Sticks {
    pub left: StickConfig,
    pub right: StickConfig,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct StickConfig {
    pub deadzone: f32,
    pub speed: f32,
    pub threshold: f32,
    pub analog_x: bool,
    pub analog_y: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<AxisBinding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<AxisBinding>,
}

impl Default for StickConfig {
    fn default() -> Self {
        Self {
            deadzone: 0.15,
            speed: 4.0,
            threshold: 0.5,
            analog_x: false,
            analog_y: false,
            x: None,
            y: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(untagged)]
pub enum AxisBinding {
    Keys(Vec<Vec<String>>),
    Rel(Vec<String>),
}

pub fn config_dir() -> PathBuf {
    gtk::glib::user_config_dir().join("control")
}

fn config_path() -> PathBuf {
    config_dir().join("config.toml")
}

fn prepare_config_dir() -> io::Result<()> {
    let src = PathBuf::from(PKGDATADIR).join("config");
    let dir = config_dir();
    let presets = dir.join("presets");
    fs::create_dir_all(&presets)?;

    for entry in fs::read_dir(&src)? {
        let path = entry?.path();
        let target = presets.join(path.file_name().unwrap());
        if !target.exists() {
            fs::copy(&path, target)?;
        }
    }

    let config = config_path();
    if !config.exists() {
        fs::copy(presets.join(DEFAULT_PRESET), config)?;
    }
    Ok(())
}

pub fn load() -> Settings {
    if let Err(e) = prepare_config_dir() {
        eprintln!("config: couldn't prepare {}: {e}", config_dir().display());
    }

    let text = fs::read_to_string(config_path()).unwrap_or_else(|e| {
        eprintln!("config: couldn't read config.toml: {e}");
        String::new()
    });

    toml::from_str(&text).unwrap_or_else(|e| {
        eprintln!("config: parse error: {e}");
        Settings::default()
    })
}

pub fn save(settings: &Settings) -> io::Result<()> {
    let text = toml::to_string_pretty(settings).map_err(io::Error::other)?;
    fs::write(config_path(), text)
}

// TODO: Make better way for saving the changes form the gui
impl Settings {
    pub fn get_binding(&self, group: &str, name: &str) -> Vec<String> {
        match group {
            "face" => match name {
                "South" => self.face.south.clone(),
                "East" => self.face.east.clone(),
                "West" => self.face.west.clone(),
                "North" => self.face.north.clone(),
                _ => Vec::new(),
            },
            "dpad" => match name {
                "DPadUp" => self.dpad.up.clone(),
                "DPadDown" => self.dpad.down.clone(),
                "DPadLeft" => self.dpad.left.clone(),
                "DPadRight" => self.dpad.right.clone(),
                _ => Vec::new(),
            },
            "bumpers" => match name {
                "LeftTrigger" => self.bumpers.left.clone(),
                "RightTrigger" => self.bumpers.right.clone(),
                _ => Vec::new(),
            },
            "triggers" => match name {
                "LeftTrigger2" => self.triggers.left.clone(),
                "RightTrigger2" => self.triggers.right.clone(),
                _ => Vec::new(),
            },
            "menu" => match name {
                "Select" => self.menu.select.clone(),
                "Start" => self.menu.start.clone(),
                "Mode" => self.menu.mode.clone(),
                _ => Vec::new(),
            },
            "thumbs" => match name {
                "LeftThumb" => self.thumbs.left.clone(),
                "RightThumb" => self.thumbs.right.clone(),
                _ => Vec::new(),
            },
            "settings" => match name {
                "disable" => self.settings.disable.clone(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    pub fn set_binding(&mut self, group: &str, name: &str, keys: Vec<String>) {
        match group {
            "face" => match name {
                "South" => self.face.south = keys,
                "East" => self.face.east = keys,
                "West" => self.face.west = keys,
                "North" => self.face.north = keys,
                _ => {}
            },
            "dpad" => match name {
                "DPadUp" => self.dpad.up = keys,
                "DPadDown" => self.dpad.down = keys,
                "DPadLeft" => self.dpad.left = keys,
                "DPadRight" => self.dpad.right = keys,
                _ => {}
            },
            "bumpers" => match name {
                "LeftTrigger" => self.bumpers.left = keys,
                "RightTrigger" => self.bumpers.right = keys,
                _ => {}
            },
            "triggers" => match name {
                "LeftTrigger2" => self.triggers.left = keys,
                "RightTrigger2" => self.triggers.right = keys,
                _ => {}
            },
            "menu" => match name {
                "Select" => self.menu.select = keys,
                "Start" => self.menu.start = keys,
                "Mode" => self.menu.mode = keys,
                _ => {}
            },
            "thumbs" => match name {
                "LeftThumb" => self.thumbs.left = keys,
                "RightThumb" => self.thumbs.right = keys,
                _ => {}
            },
            "settings" => match name {
                "disable" => self.settings.disable = keys,
                _ => {}
            },
            _ => {}
        }
    }
}

