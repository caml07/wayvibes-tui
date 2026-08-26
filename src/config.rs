use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

const CONFIG_VERSION: u8 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u8,
    pub general: GeneralConfig,
    pub wayvibes: WayvibesConfig,
    pub ui: UiConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    pub soundpacks_dir: PathBuf,
    pub wayvibes_command: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WayvibesConfig {
    pub volume: f32,
    pub output_sink: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UiConfig {
    pub selected_soundpack: Option<String>,
    pub theme: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            general: GeneralConfig::default(),
            wayvibes: WayvibesConfig::default(),
            ui: UiConfig::default(),
        }
    }
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            soundpacks_dir: home_dir().join("wayvibes/soundpacks"),
            wayvibes_command: "wayvibes".into(),
        }
    }
}

impl Default for WayvibesConfig {
    fn default() -> Self {
        Self {
            volume: 1.0,
            output_sink: None,
        }
    }
}

impl Config {
    pub fn load() -> Result<(Self, PathBuf)> {
        let path = config_path();
        let legacy_path = home_dir().join(".config/wayvibes-tui/config.json");
        let source = if path.exists() {
            path.as_path()
        } else if path != legacy_path && legacy_path.exists() {
            legacy_path.as_path()
        } else {
            return Ok((Self::default(), path));
        };

        let raw = fs::read_to_string(source)
            .with_context(|| format!("failed to read {}", source.display()))?;
        let mut config: Self = serde_json::from_str(&raw)
            .with_context(|| format!("invalid configuration in {}", source.display()))?;

        if config.version > CONFIG_VERSION {
            bail!(
                "configuration version {} is newer than supported version {}",
                config.version,
                CONFIG_VERSION
            );
        }

        config.version = CONFIG_VERSION;
        config.wayvibes.volume = config.wayvibes.volume.clamp(0.0, 10.0);
        Ok((config, path))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let parent = path
            .parent()
            .context("configuration path has no parent directory")?;
        fs::create_dir_all(parent)?;

        let temporary = path.with_extension("json.tmp");
        let mut file = fs::File::create(&temporary)?;
        serde_json::to_writer_pretty(&mut file, self)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        fs::rename(&temporary, path)?;
        Ok(())
    }
}

pub fn config_home() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
}

pub fn state_home() -> PathBuf {
    env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/state"))
}

pub fn home_dir() -> PathBuf {
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn config_path() -> PathBuf {
    config_home().join("wayvibes-tui/config.json")
}

pub fn themes_path() -> PathBuf {
    config_home().join("wayvibes-tui/themes.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_the_legacy_schema() {
        let legacy = r#"{
            "general": { "soundpacks_dir": "/tmp/packs" },
            "wayvibes": { "volume": 3.5, "input_device": "ignored" },
            "theme": "everforest"
        }"#;

        let config: Config = serde_json::from_str(legacy).unwrap();
        assert_eq!(config.general.soundpacks_dir, PathBuf::from("/tmp/packs"));
        assert_eq!(config.wayvibes.volume, 3.5);
        assert_eq!(config.general.wayvibes_command, "wayvibes");
    }

    #[test]
    fn saves_valid_json_atomically() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("config/config.json");
        Config::default().save(&path).unwrap();

        let saved: Config = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(saved.version, CONFIG_VERSION);
    }
}
