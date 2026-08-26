use ratatui::style::Color;

use crate::keyboard_widget::KeyboardStyles;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub background: Color,
    pub surface: Color,
    pub raised: Color,
    pub well: Color,
    pub text: Color,
    pub accent: Color,
    pub accent_dim: Color,
    pub success: Color,
    pub danger: Color,
    pub border: Color,
    pub muted: Color,
    pub dim: Color,
}

pub const DEFAULT_THEME: &str = "sampler";

pub const THEMES: &[(&str, Palette)] = &[
    (
        "sampler",
        Palette {
            background: Color::Rgb(21, 20, 18),
            surface: Color::Rgb(28, 26, 23),
            raised: Color::Rgb(39, 35, 30),
            well: Color::Rgb(25, 23, 20),
            text: Color::Rgb(216, 199, 163),
            accent: Color::Rgb(225, 163, 59),
            accent_dim: Color::Rgb(76, 54, 24),
            success: Color::Rgb(145, 179, 107),
            danger: Color::Rgb(217, 107, 95),
            border: Color::Rgb(73, 62, 49),
            muted: Color::Rgb(129, 116, 99),
            dim: Color::Rgb(78, 71, 61),
        },
    ),
    (
        "sampler-light",
        Palette {
            background: Color::Rgb(239, 232, 218),
            surface: Color::Rgb(230, 221, 203),
            raised: Color::Rgb(221, 210, 187),
            well: Color::Rgb(226, 216, 196),
            text: Color::Rgb(58, 52, 39),
            accent: Color::Rgb(176, 120, 24),
            accent_dim: Color::Rgb(233, 207, 150),
            success: Color::Rgb(110, 143, 63),
            danger: Color::Rgb(184, 80, 63),
            border: Color::Rgb(181, 165, 131),
            muted: Color::Rgb(133, 119, 99),
            dim: Color::Rgb(171, 157, 133),
        },
    ),
    (
        "gruvbox",
        Palette {
            background: Color::Rgb(40, 40, 40),
            surface: Color::Rgb(50, 48, 47),
            raised: Color::Rgb(60, 56, 54),
            well: Color::Rgb(29, 32, 33),
            text: Color::Rgb(235, 219, 178),
            accent: Color::Rgb(250, 189, 47),
            accent_dim: Color::Rgb(80, 73, 69),
            success: Color::Rgb(184, 187, 38),
            danger: Color::Rgb(251, 73, 52),
            border: Color::Rgb(102, 92, 84),
            muted: Color::Rgb(146, 131, 116),
            dim: Color::Rgb(124, 111, 100),
        },
    ),
    (
        "gruvbox-light",
        Palette {
            background: Color::Rgb(251, 241, 199),
            surface: Color::Rgb(242, 229, 188),
            raised: Color::Rgb(235, 219, 178),
            well: Color::Rgb(237, 224, 192),
            text: Color::Rgb(60, 56, 54),
            accent: Color::Rgb(181, 118, 20),
            accent_dim: Color::Rgb(213, 196, 161),
            success: Color::Rgb(121, 116, 14),
            danger: Color::Rgb(204, 36, 29),
            border: Color::Rgb(168, 153, 132),
            muted: Color::Rgb(124, 111, 100),
            dim: Color::Rgb(146, 131, 116),
        },
    ),
    (
        "tokyo-night",
        Palette {
            background: Color::Rgb(22, 22, 30),
            surface: Color::Rgb(26, 27, 38),
            raised: Color::Rgb(36, 40, 59),
            well: Color::Rgb(15, 15, 22),
            text: Color::Rgb(192, 202, 245),
            accent: Color::Rgb(122, 162, 247),
            accent_dim: Color::Rgb(48, 53, 78),
            success: Color::Rgb(158, 206, 106),
            danger: Color::Rgb(247, 118, 142),
            border: Color::Rgb(41, 46, 66),
            muted: Color::Rgb(86, 95, 137),
            dim: Color::Rgb(65, 72, 104),
        },
    ),
    (
        "tokyo-night-light",
        Palette {
            background: Color::Rgb(225, 226, 231),
            surface: Color::Rgb(216, 218, 226),
            raised: Color::Rgb(207, 210, 221),
            well: Color::Rgb(221, 224, 232),
            text: Color::Rgb(55, 96, 191),
            accent: Color::Rgb(46, 125, 233),
            accent_dim: Color::Rgb(196, 200, 218),
            success: Color::Rgb(88, 117, 57),
            danger: Color::Rgb(245, 42, 101),
            border: Color::Rgb(168, 174, 203),
            muted: Color::Rgb(132, 140, 181),
            dim: Color::Rgb(154, 165, 206),
        },
    ),
    (
        "rose-pine",
        Palette {
            background: Color::Rgb(25, 23, 36),
            surface: Color::Rgb(31, 29, 46),
            raised: Color::Rgb(38, 35, 58),
            well: Color::Rgb(19, 17, 32),
            text: Color::Rgb(224, 222, 244),
            accent: Color::Rgb(246, 193, 119),
            accent_dim: Color::Rgb(64, 61, 82),
            success: Color::Rgb(49, 116, 143),
            danger: Color::Rgb(235, 111, 146),
            border: Color::Rgb(49, 47, 69),
            muted: Color::Rgb(144, 140, 170),
            dim: Color::Rgb(110, 106, 134),
        },
    ),
    (
        "rose-pine-light",
        Palette {
            background: Color::Rgb(250, 244, 237),
            surface: Color::Rgb(255, 250, 243),
            raised: Color::Rgb(244, 237, 232),
            well: Color::Rgb(247, 240, 233),
            text: Color::Rgb(87, 82, 121),
            accent: Color::Rgb(234, 157, 52),
            accent_dim: Color::Rgb(242, 233, 225),
            success: Color::Rgb(40, 105, 131),
            danger: Color::Rgb(180, 99, 122),
            border: Color::Rgb(223, 218, 217),
            muted: Color::Rgb(121, 117, 147),
            dim: Color::Rgb(152, 147, 165),
        },
    ),
    (
        "kanagawa",
        Palette {
            background: Color::Rgb(31, 31, 40),
            surface: Color::Rgb(42, 42, 51),
            raised: Color::Rgb(54, 54, 70),
            well: Color::Rgb(26, 26, 34),
            text: Color::Rgb(220, 215, 186),
            accent: Color::Rgb(230, 195, 132),
            accent_dim: Color::Rgb(54, 54, 70),
            success: Color::Rgb(152, 187, 108),
            danger: Color::Rgb(228, 106, 120),
            border: Color::Rgb(42, 42, 51),
            muted: Color::Rgb(114, 113, 105),
            dim: Color::Rgb(92, 92, 109),
        },
    ),
    (
        "kanagawa-light",
        Palette {
            background: Color::Rgb(242, 236, 188),
            surface: Color::Rgb(220, 213, 174),
            raised: Color::Rgb(205, 201, 164),
            well: Color::Rgb(233, 226, 181),
            text: Color::Rgb(84, 84, 100),
            accent: Color::Rgb(102, 147, 191),
            accent_dim: Color::Rgb(220, 213, 174),
            success: Color::Rgb(110, 145, 95),
            danger: Color::Rgb(196, 116, 110),
            border: Color::Rgb(201, 195, 145),
            muted: Color::Rgb(128, 128, 103),
            dim: Color::Rgb(168, 164, 137),
        },
    ),
    (
        "everforest",
        Palette {
            background: Color::Rgb(45, 53, 59),
            surface: Color::Rgb(52, 63, 68),
            raised: Color::Rgb(61, 72, 77),
            well: Color::Rgb(39, 46, 51),
            text: Color::Rgb(211, 198, 170),
            accent: Color::Rgb(219, 188, 127),
            accent_dim: Color::Rgb(65, 75, 80),
            success: Color::Rgb(167, 192, 128),
            danger: Color::Rgb(230, 126, 128),
            border: Color::Rgb(71, 82, 88),
            muted: Color::Rgb(157, 169, 160),
            dim: Color::Rgb(122, 132, 120),
        },
    ),
    (
        "everforest-light",
        Palette {
            background: Color::Rgb(253, 246, 227),
            surface: Color::Rgb(242, 238, 221),
            raised: Color::Rgb(234, 229, 205),
            well: Color::Rgb(246, 242, 226),
            text: Color::Rgb(92, 106, 114),
            accent: Color::Rgb(223, 160, 0),
            accent_dim: Color::Rgb(230, 223, 200),
            success: Color::Rgb(141, 161, 1),
            danger: Color::Rgb(248, 85, 82),
            border: Color::Rgb(214, 209, 167),
            muted: Color::Rgb(121, 133, 143),
            dim: Color::Rgb(166, 176, 160),
        },
    ),
];

pub fn resolve(name: Option<&str>) -> (&'static str, &'static Palette) {
    let found = name.and_then(|name| THEMES.iter().find(|(candidate, _)| *candidate == name));
    found.map_or((DEFAULT_THEME, &THEMES[0].1), |entry| (&entry.0, &entry.1))
}

pub fn cycle(current: Option<&str>) -> &'static str {
    let index = current
        .and_then(|name| THEMES.iter().position(|(candidate, _)| *candidate == name))
        .map_or(0, |index| index);
    let next = (index + 1) % THEMES.len();
    THEMES[next].0
}

impl From<&Palette> for KeyboardStyles {
    fn from(palette: &Palette) -> Self {
        Self {
            mapped: ratatui::style::Style::new()
                .fg(palette.text)
                .bg(palette.raised),
            unmapped: ratatui::style::Style::new()
                .fg(palette.dim)
                .bg(palette.well),
            active_mapped: ratatui::style::Style::new()
                .fg(palette.background)
                .bg(palette.accent),
            active_unmapped: ratatui::style::Style::new()
                .fg(palette.background)
                .bg(palette.danger),
            shadow: ratatui::style::Style::new()
                .fg(palette.border)
                .bg(palette.raised),
            active_mapped_shadow: ratatui::style::Style::new()
                .fg(palette.accent)
                .bg(palette.raised),
            active_unmapped_shadow: ratatui::style::Style::new()
                .fg(palette.danger)
                .bg(palette.raised),
            gap: ratatui::style::Style::new().bg(palette.surface),
        }
    }
}

use std::{
    collections::BTreeMap,
    fs,
    path::Path,
};

use serde::Deserialize;

#[derive(Deserialize)]
struct PaletteFile {
    background: Option<String>,
    surface: Option<String>,
    raised: Option<String>,
    well: Option<String>,
    text: Option<String>,
    accent: Option<String>,
    #[serde(rename = "accent_dim")]
    accent_dim_file: Option<String>,
    success: Option<String>,
    danger: Option<String>,
    border: Option<String>,
    muted: Option<String>,
    dim: Option<String>,
}

impl PaletteFile {
    fn into_palette(self) -> Result<Palette, String> {
        let field = |value: Option<String>, name: &str| {
            value
                .as_deref()
                .and_then(parse_hex)
                .ok_or_else(|| format!("invalid or missing `{name}`"))
        };
        Ok(Palette {
            background: field(self.background, "background")?,
            surface: field(self.surface, "surface")?,
            raised: field(self.raised, "raised")?,
            well: field(self.well, "well")?,
            text: field(self.text, "text")?,
            accent: field(self.accent, "accent")?,
            accent_dim: field(self.accent_dim_file, "accent_dim")?,
            success: field(self.success, "success")?,
            danger: field(self.danger, "danger")?,
            border: field(self.border, "border")?,
            muted: field(self.muted, "muted")?,
            dim: field(self.dim, "dim")?,
        })
    }
}

/// Built-in registry plus user themes loaded from
/// `$XDG_CONFIG_HOME/wayvibes-tui/themes.json`:
/// `{ "name": { "background": "#151412", ... } }`.
pub struct ThemeSet {
    entries: Vec<(&'static str, Palette, bool)>,
}

impl ThemeSet {
    pub fn load(user_path: &Path) -> Self {
        let mut entries = THEMES
            .iter()
            .map(|(name, palette)| (*name, *palette, true))
            .collect::<Vec<_>>();
        let (user, _errors) = load_user_themes(user_path);
        for (name, palette) in user {
            if let Some(slot) = entries.iter_mut().find(|(builtin, _, _)| *builtin == name) {
                slot.1 = palette;
            } else {
                entries.push((Box::leak(name.into_boxed_str()), palette, false));
            }
        }
        Self { entries }
    }

    pub fn builtin() -> Self {
        Self::load(Path::new("/nonexistent/themes.json"))
    }

    pub fn resolve<'a>(&'a self, name: Option<&str>) -> (&'static str, &'a Palette) {
        let found = self
            .entries
            .iter()
            .find(|(candidate, _, _)| Some(*candidate) == name);
        found.map_or((DEFAULT_THEME, &self.entries[0].1), |(name, palette, _)| {
            (name, palette)
        })
    }

    pub fn cycle(&self, current: Option<&str>) -> &'static str {
        let index = self
            .entries
            .iter()
            .position(|(candidate, _, _)| Some(*candidate) == current)
            .map_or(0, |index| index);
        self.entries[(index + 1) % self.entries.len()].0
    }

    pub fn is_custom(&self, name: Option<&str>) -> bool {
        !self
            .resolve(name)
            .0
            .is_empty()
            && self
                .entries
                .iter()
                .any(|(candidate, _, builtin)| Some(*candidate) == name && !*builtin)
    }
}

/// User-defined themes merged over the built-ins, parsed from
/// `$XDG_CONFIG_HOME/wayvibes-tui/themes.json`.
pub fn load_user_themes(path: &Path) -> (Vec<(String, Palette)>, Vec<String>) {
    let Ok(raw) = fs::read_to_string(path) else {
        return (Vec::new(), Vec::new());
    };
    let Ok(entries) = serde_json::from_str::<BTreeMap<String, PaletteFile>>(&raw) else {
        return (Vec::new(), vec!["themes.json is not a valid theme object".into()]);
    };
    let mut themes = Vec::new();
    let mut errors = Vec::new();
    for (name, file) in entries {
        match file.into_palette() {
            Ok(palette) => themes.push((name, palette)),
            Err(reason) => errors.push(format!("{name}: {reason}")),
        }
    }
    (themes, errors)
}

fn parse_hex(value: &str) -> Option<Color> {
    let hex = value.strip_prefix('#').unwrap_or(value);
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |range: std::ops::Range<usize>| u8::from_str_radix(&hex[range], 16).ok();
    Some(Color::Rgb(channel(0..2)?, channel(2..4)?, channel(4..6)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPECTED: [&str; 12] = [
        "sampler",
        "sampler-light",
        "gruvbox",
        "gruvbox-light",
        "tokyo-night",
        "tokyo-night-light",
        "rose-pine",
        "rose-pine-light",
        "kanagawa",
        "kanagawa-light",
        "everforest",
        "everforest-light",
    ];

    #[test]
    fn ships_twelve_curated_palettes_in_order() {
        let names: Vec<&str> = THEMES.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, EXPECTED);
    }

    #[test]
    fn unknown_names_fall_back_to_sampler() {
        let (name, _) = resolve(Some("does-not-exist"));
        let (fallback_name, _) = resolve(None);
        assert_eq!(name, "sampler");
        assert_eq!(fallback_name, "sampler");
    }

    #[test]
    fn cycling_walks_the_whole_registry_and_wraps() {
        let mut current = Some(DEFAULT_THEME);
        let mut visited: Vec<&str> = Vec::new();
        for _ in 0..THEMES.len() {
            let next = cycle(current);
            visited.push(next);
            current = Some(next);
        }
        assert_eq!(visited[0], "sampler-light");
        assert_eq!(visited[THEMES.len() - 1], "sampler");
        assert_eq!(visited.len(), EXPECTED.len());
    }

    #[test]
    fn light_palettes_keep_readable_text_contrast() {
        for (_, palette) in THEMES.iter().filter(|(name, _)| name.ends_with("light")) {
            assert_ne!(palette.text, palette.background);
            assert_ne!(palette.text, palette.surface);
        }
    }

    #[test]
    fn parses_hex_colors_with_or_without_hash() {
        assert_eq!(parse_hex("#e1a33b"), Some(Color::Rgb(225, 163, 59)));
        assert_eq!(parse_hex("e1a33b"), Some(Color::Rgb(225, 163, 59)));
        assert_eq!(parse_hex("#e1a3"), None);
        assert_eq!(parse_hex("#zzzzzz"), None);
        assert_eq!(parse_hex(""), None);
    }

    #[test]
    fn loads_user_themes_from_a_json_object() {
        let directory = std::env::temp_dir().join("wayvibes-tui-theme-test");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("themes.json");
        std::fs::write(
            &path,
            r##"{
  "midnight": {
    "background": "#0b0b10", "surface": "#12121a", "raised": "#1c1c28",
    "well": "#0e0e15", "text": "#d7d7e8", "accent": "#7aa2f7",
    "accent_dim": "#26263a", "success": "#9ece6a", "danger": "#f7768e",
    "border": "#2a2a40", "muted": "#6c6c8a", "dim": "#454560"
  }
}"##,
        )
        .unwrap();
        let (themes, errors) = load_user_themes(&path);
        assert!(errors.is_empty());
        assert_eq!(themes.len(), 1);
        assert_eq!(themes[0].0, "midnight");
        assert_eq!(themes[0].1.accent, Color::Rgb(122, 162, 247));
    }

    #[test]
    fn reports_invalid_entries_without_failing_the_rest() {
        let directory = std::env::temp_dir().join("wayvibes-tui-theme-test-invalid");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("themes.json");
        std::fs::write(&path, r#"{ "broken": { "accent": "nope" } }"#).unwrap();
        let (themes, errors) = load_user_themes(&path);
        assert!(themes.is_empty());
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("broken"));
    }

    #[test]
    fn missing_file_is_not_an_error() {
        let (themes, errors) = load_user_themes(Path::new("/nonexistent/themes.json"));
        assert!(themes.is_empty());
        assert!(errors.is_empty());
    }

    #[test]
    fn themeset_merges_user_entries_after_builtins() {
        let directory = std::env::temp_dir().join("wayvibes-tui-themeset");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("themes.json");
        std::fs::write(
            &path,
            r##"{
  "midnight": {
    "background": "#0b0b10", "surface": "#12121a", "raised": "#1c1c28",
    "well": "#0e0e15", "text": "#d7d7e8", "accent": "#7aa2f7",
    "accent_dim": "#26263a", "success": "#9ece6a", "danger": "#f7768e",
    "border": "#2a2a40", "muted": "#6c6c8a", "dim": "#454560"
  }
}"##,
        )
        .unwrap();
        let set = ThemeSet::load(&path);
        assert_eq!(set.cycle(None), "sampler-light");

        let (name, palette) = set.resolve(Some("midnight"));
        assert_eq!(name, "midnight");
        assert_eq!(palette.accent, Color::Rgb(122, 162, 247));
        assert!(set.is_custom(Some("midnight")));
        assert!(!set.is_custom(Some("sampler")));
        // cycling reaches the custom entry and wraps back to the first builtin
        let mut current = Some("everforest");
        let mut seen = Vec::new();
        for _ in 0..2 {
            current = Some(set.cycle(current));
            seen.push(current.unwrap().to_owned());
        }
        assert_eq!(seen, ["everforest-light".to_owned(), "midnight".to_owned()]);
    }

    #[test]
    fn themeset_user_entry_overrides_a_builtin_name() {
        let directory = std::env::temp_dir().join("wayvibes-tui-themeset-override");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("themes.json");
        std::fs::write(
            &path,
            r##"{
  "sampler": {
    "background": "#000000", "surface": "#111111", "raised": "#222222",
    "well": "#0a0a0a", "text": "#ffffff", "accent": "#ff0000",
    "accent_dim": "#330000", "success": "#00ff00", "danger": "#0000ff",
    "border": "#444444", "muted": "#888888", "dim": "#555555"
  }
}"##,
        )
        .unwrap();
        let set = ThemeSet::load(&path);
        let (name, palette) = set.resolve(Some("sampler"));
        assert_eq!(name, "sampler");
        assert_eq!(palette.accent, Color::Rgb(255, 0, 0));
    }

    #[test]
    fn keyboard_styles_derive_from_any_palette() {
        for (_, palette) in THEMES {
            let _styles = KeyboardStyles::from(palette);
        }
    }
}
