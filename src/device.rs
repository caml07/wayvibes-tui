use std::{
    collections::HashMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use evdev::{Device, KeyCode};

use crate::config::config_home;

#[derive(Debug, Clone)]
pub struct InputDevice {
    pub name: String,
    pub event_path: PathBuf,
    pub stable_path: Option<PathBuf>,
    pub duplicate_name: bool,
}

impl InputDevice {
    pub fn display_name(&self) -> String {
        if self.duplicate_name {
            format!("{} ({})", self.name, self.event_path.display())
        } else {
            self.name.clone()
        }
    }

    fn record(&self) -> String {
        if self.duplicate_name {
            let path = self.stable_path.as_ref().unwrap_or(&self.event_path);
            format!("PATH:{}", path.display())
        } else {
            format!("NAME:{}", self.name)
        }
    }
}

pub fn discover() -> (Vec<InputDevice>, usize) {
    let mut devices = Vec::new();
    let mut inaccessible = 0;
    let Ok(entries) = fs::read_dir("/dev/input") else {
        return (devices, inaccessible);
    };

    for path in entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("event"))
        })
    {
        let Ok(device) = Device::open(&path) else {
            inaccessible += 1;
            continue;
        };
        let is_keyboard = device
            .supported_keys()
            .is_some_and(|keys| keys.contains(KeyCode::KEY_A));
        if !is_keyboard {
            continue;
        }

        devices.push(InputDevice {
            name: device.name().unwrap_or("Unnamed keyboard").to_owned(),
            stable_path: stable_path_for(&path),
            event_path: path,
            duplicate_name: false,
        });
    }

    let mut counts = HashMap::new();
    for device in &devices {
        *counts.entry(device.name.clone()).or_insert(0usize) += 1;
    }
    for device in &mut devices {
        device.duplicate_name = counts[&device.name] > 1;
    }
    devices.sort_by_key(|device| device.display_name().to_lowercase());
    (devices, inaccessible)
}

pub fn save_selection(device: &InputDevice) -> Result<()> {
    let path = upstream_config_path();
    let parent = path.parent().context("invalid WayVibes config path")?;
    fs::create_dir_all(parent)?;
    let temporary = path.with_extension("tmp");
    let mut file = fs::File::create(&temporary)?;
    writeln!(file, "{}", device.record())?;
    file.sync_all()?;
    fs::rename(temporary, path)?;
    Ok(())
}

pub fn selected_status(devices: &[InputDevice]) -> (String, bool) {
    if let Some(device) = selected_device(devices) {
        return (device.display_name(), true);
    }

    let Ok(record) = fs::read_to_string(upstream_config_path()) else {
        return ("Not configured".into(), false);
    };
    let record = record.trim();

    if let Some(name) = record.strip_prefix("NAME:") {
        return (format!("Unavailable: {name}"), false);
    }
    if let Some(path) = record.strip_prefix("PATH:") {
        let label = Path::new(path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(path);
        return (format!("Unavailable: {label}"), false);
    }

    ("Invalid configuration".into(), false)
}

pub fn selected_device(devices: &[InputDevice]) -> Option<InputDevice> {
    let record = fs::read_to_string(upstream_config_path()).ok()?;
    let record = record.trim();

    if let Some(name) = record.strip_prefix("NAME:") {
        let mut matches = devices.iter().filter(|device| device.name == name);
        let device = matches.next()?;
        return matches.next().is_none().then(|| device.clone());
    }

    if let Some(path) = record.strip_prefix("PATH:") {
        let configured = fs::canonicalize(path).ok()?;
        return devices
            .iter()
            .find(|device| fs::canonicalize(&device.event_path).ok().as_ref() == Some(&configured))
            .cloned();
    }

    None
}

fn upstream_config_path() -> PathBuf {
    config_home().join("wayvibes/input_device")
}

fn stable_path_for(event_path: &Path) -> Option<PathBuf> {
    let canonical = fs::canonicalize(event_path).ok()?;
    for directory in ["/dev/input/by-id", "/dev/input/by-path"] {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            if fs::canonicalize(entry.path()).ok().as_ref() == Some(&canonical) {
                return Some(entry.path());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_names_use_the_upstream_name_record() {
        let device = InputDevice {
            name: "Test Keyboard".into(),
            event_path: "/dev/input/event1".into(),
            stable_path: None,
            duplicate_name: false,
        };
        assert_eq!(device.record(), "NAME:Test Keyboard");
    }

    #[test]
    fn duplicate_names_use_a_stable_path() {
        let device = InputDevice {
            name: "Test Keyboard".into(),
            event_path: "/dev/input/event1".into(),
            stable_path: Some("/dev/input/by-id/test-event-kbd".into()),
            duplicate_name: true,
        };
        assert_eq!(device.record(), "PATH:/dev/input/by-id/test-event-kbd");
    }
}
