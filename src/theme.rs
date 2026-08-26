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

pub const THEMES: &[(&str, Palette)] = &[(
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
)];

pub fn resolve(name: Option<&str>) -> (&'static str, &'static Palette) {
    let _ = name;
    (DEFAULT_THEME, &THEMES[0].1)
}

pub fn cycle(_current: Option<&str>) -> &'static str {
    DEFAULT_THEME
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
    fn keyboard_styles_derive_from_any_palette() {
        for (_, palette) in THEMES {
            let _styles = KeyboardStyles::from(palette);
        }
    }
}
