use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct Soundpack {
    pub path: PathBuf,
    pub directory_name: String,
    pub display_name: String,
    pub key_count: usize,
    pub mapped_keys: BTreeSet<u16>,
    pub includes_numpad: bool,
    pub error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SoundpackFile {
    name: Option<String>,
    #[serde(default)]
    includes_numpad: bool,
    defines: Option<BTreeMap<String, Value>>,
}

impl Soundpack {
    pub fn is_valid(&self) -> bool {
        self.error.is_none()
    }
}

pub fn discover(directory: &std::path::Path) -> Vec<Soundpack> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };

    let mut packs: Vec<_> = entries
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .file_type()
                .is_ok_and(|kind| kind.is_dir() || kind.is_symlink())
        })
        .map(|entry| inspect(entry.path()))
        .collect();
    packs.sort_by_key(|pack| pack.display_name.to_lowercase());
    packs
}

fn inspect(path: PathBuf) -> Soundpack {
    let directory_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("unknown")
        .to_owned();
    let config_path = path.join("config.json");

    let parsed = fs::read_to_string(&config_path)
        .map_err(|error| format!("cannot read config.json: {error}"))
        .and_then(|raw| {
            serde_json::from_str::<SoundpackFile>(&raw)
                .map_err(|error| format!("invalid config.json: {error}"))
        });

    match parsed {
        Ok(file) => {
            let display_name = file
                .name
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| directory_name.clone());
            let mapped_keys: BTreeSet<_> =
                file.defines.as_ref().map_or_else(BTreeSet::new, |defines| {
                    defines
                        .iter()
                        .filter_map(|(key, value)| {
                            value
                                .as_str()
                                .is_some_and(|path| !path.trim().is_empty())
                                .then(|| key.parse::<u16>().ok())
                                .flatten()
                        })
                        .collect()
                });
            let key_count = mapped_keys.len();
            let error = (key_count == 0).then(|| "config.json has no key mappings".to_owned());
            Soundpack {
                path,
                directory_name,
                display_name,
                key_count,
                mapped_keys,
                includes_numpad: file.includes_numpad,
                error,
            }
        }
        Err(error) => Soundpack {
            path,
            directory_name: directory_name.clone(),
            display_name: directory_name,
            key_count: 0,
            mapped_keys: BTreeSet::new(),
            includes_numpad: false,
            error: Some(error),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_invalid_packs_visible() {
        let temp = tempfile::tempdir().unwrap();
        fs::create_dir(temp.path().join("broken")).unwrap();
        let packs = discover(temp.path());
        assert_eq!(packs.len(), 1);
        assert!(!packs[0].is_valid());
    }

    #[test]
    fn reads_pack_name_and_mapping_count() {
        let temp = tempfile::tempdir().unwrap();
        let pack = temp.path().join("pack");
        fs::create_dir(&pack).unwrap();
        fs::write(
            pack.join("config.json"),
            r#"{"name":"Cream","includes_numpad":true,"defines":{"30":"a.wav","31":"b.wav"}}"#,
        )
        .unwrap();

        let packs = discover(temp.path());
        assert_eq!(packs[0].display_name, "Cream");
        assert_eq!(packs[0].key_count, 2);
        assert!(packs[0].mapped_keys.contains(&30));
        assert!(packs[0].includes_numpad);
        assert!(packs[0].is_valid());
    }
}
