use std::collections::BTreeSet;

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Style,
    text::{Line, Span},
    widgets::{Paragraph, Widget},
};

use crate::key_monitor::KeyMonitor;

#[derive(Clone, Copy)]
pub struct KeyboardStyles {
    pub mapped: Style,
    pub unmapped: Style,
    pub active_mapped: Style,
    pub active_unmapped: Style,
    pub shadow: Style,
    pub active_mapped_shadow: Style,
    pub active_unmapped_shadow: Style,
    pub gap: Style,
}

pub struct KeyboardDeck<'a> {
    mapped_keys: &'a BTreeSet<u16>,
    monitor: &'a KeyMonitor,
    includes_numpad: bool,
    styles: KeyboardStyles,
}

impl<'a> KeyboardDeck<'a> {
    pub fn new(
        mapped_keys: &'a BTreeSet<u16>,
        monitor: &'a KeyMonitor,
        includes_numpad: bool,
        styles: KeyboardStyles,
    ) -> Self {
        Self {
            mapped_keys,
            monitor,
            includes_numpad,
            styles,
        }
    }
}

impl Widget for KeyboardDeck<'_> {
    fn render(self, area: Rect, buffer: &mut Buffer) {
        if area.width < 42 || area.height < 5 {
            Paragraph::new("Keyboard view needs a wider terminal")
                .style(self.styles.unmapped)
                .render(area, buffer);
            return;
        }

        let mechanical = area.height >= 10;
        let physical_rows = if mechanical {
            area.height as usize / 2
        } else {
            area.height as usize
        };
        let wants_function_row = physical_rows >= 6;
        let candidates = [
            (wants_function_row, false),
            (false, false),
            (wants_function_row, true),
            (false, true),
        ];
        let Some((show_function_row, compact)) =
            candidates.into_iter().find(|(functions, compact)| {
                keyboard_width(&keyboard_rows(*functions, false, false), *compact) <= area.width
            })
        else {
            Paragraph::new("Keyboard case is wider than this terminal")
                .style(self.styles.unmapped)
                .render(area, buffer);
            return;
        };

        let navigation_rows = keyboard_rows(show_function_row, true, false);
        let show_navigation = keyboard_width(&navigation_rows, compact) <= area.width;
        let numpad_rows = keyboard_rows(show_function_row, show_navigation, true);
        let show_numpad =
            self.includes_numpad && keyboard_width(&numpad_rows, compact) <= area.width;
        let rows = keyboard_rows(show_function_row, show_navigation, show_numpad);

        let lines = if mechanical {
            rows.into_iter()
                .flat_map(|row| self.render_mechanical_row(row, compact))
                .collect::<Vec<_>>()
        } else {
            rows.into_iter()
                .map(|row| self.render_compact_row(row, compact))
                .collect::<Vec<_>>()
        };
        Paragraph::new(lines).render(area, buffer);
    }
}

impl KeyboardDeck<'_> {
    fn render_mechanical_row(&self, row: Vec<Keycap>, compact: bool) -> [Line<'static>; 2] {
        let mut faces = Vec::new();
        let mut shadows = Vec::new();
        for key in row {
            let width = key.render_width(compact);
            let Some(code) = key.code else {
                faces.push(Span::styled(" ".repeat(width), self.styles.gap));
                shadows.push(Span::styled(" ".repeat(width), self.styles.gap));
                continue;
            };
            let (face, shadow) = self.key_styles(code);
            let label = fit_label(key.label, width.saturating_sub(2));
            let inner = width.saturating_sub(2);
            faces.push(Span::styled(format!("╭{label:^inner$}╮"), face));
            shadows.push(Span::styled(format!("╰{}╯", "━".repeat(inner)), shadow));
            if !compact {
                faces.push(Span::styled(" ", self.styles.gap));
                shadows.push(Span::styled(" ", self.styles.gap));
            }
        }
        [Line::from(faces), Line::from(shadows)]
    }

    fn render_compact_row(&self, row: Vec<Keycap>, compact: bool) -> Line<'static> {
        let mut spans = Vec::new();
        for key in row {
            let width = key.render_width(compact);
            let Some(code) = key.code else {
                spans.push(Span::styled(" ".repeat(width), self.styles.gap));
                continue;
            };
            let (face, _) = self.key_styles(code);
            let inner = width.saturating_sub(2);
            let label = fit_label(key.label, inner);
            spans.push(Span::styled(format!("[{label:^inner$}]"), face));
            if !compact {
                spans.push(Span::styled(" ", self.styles.gap));
            }
        }
        Line::from(spans)
    }

    fn key_styles(&self, code: u16) -> (Style, Style) {
        let mapped = self.mapped_keys.contains(&code);
        let active = self.monitor.is_active(code);
        match (active, mapped) {
            (true, true) => (self.styles.active_mapped, self.styles.active_mapped_shadow),
            (true, false) => (
                self.styles.active_unmapped,
                self.styles.active_unmapped_shadow,
            ),
            (false, true) => (self.styles.mapped, self.styles.shadow),
            (false, false) => (self.styles.unmapped, self.styles.shadow),
        }
    }
}

#[derive(Clone, Copy)]
struct Keycap {
    code: Option<u16>,
    label: &'static str,
    width: u16,
    compact_width: u16,
}

impl Keycap {
    fn render_width(self, compact: bool) -> usize {
        let configured = if compact {
            self.compact_width
        } else {
            self.width
        } as usize;
        configured.max(self.label.chars().count().saturating_add(2))
    }
}

const fn key(code: u16, label: &'static str) -> Keycap {
    Keycap {
        code: Some(code),
        label,
        width: 4,
        compact_width: 3,
    }
}

const fn wide(code: u16, label: &'static str, width: u16, compact_width: u16) -> Keycap {
    Keycap {
        code: Some(code),
        label,
        width,
        compact_width,
    }
}

const fn gap(width: u16) -> Keycap {
    Keycap {
        code: None,
        label: "",
        width,
        compact_width: width,
    }
}

fn keyboard_rows(functions: bool, navigation: bool, numpad: bool) -> Vec<Vec<Keycap>> {
    let mut rows = Vec::new();
    if functions {
        let mut row = vec![
            wide(1, "ESC", 5, 4),
            gap(2),
            key(59, "F1"),
            key(60, "F2"),
            key(61, "F3"),
            key(62, "F4"),
            gap(1),
            key(63, "F5"),
            key(64, "F6"),
            key(65, "F7"),
            key(66, "F8"),
            gap(1),
            key(67, "F9"),
            key(68, "F10"),
            key(87, "F11"),
            key(88, "F12"),
        ];
        if navigation {
            row.extend([gap(2), key(99, "PRT"), key(70, "SCR"), key(119, "PAU")]);
        }
        rows.push(row);
    }

    let mut number = vec![
        key(41, "`"),
        key(2, "1"),
        key(3, "2"),
        key(4, "3"),
        key(5, "4"),
        key(6, "5"),
        key(7, "6"),
        key(8, "7"),
        key(9, "8"),
        key(10, "9"),
        key(11, "0"),
        key(12, "-"),
        key(13, "="),
        wide(14, "BACK", 8, 5),
    ];
    append_navigation(
        &mut number,
        navigation,
        [key(110, "INS"), key(102, "HOM"), key(104, "PGU")],
    );
    append_numpad(
        &mut number,
        numpad,
        [key(69, "NUM"), key(98, "/"), key(55, "*"), key(74, "-")],
    );
    rows.push(number);

    let mut qwerty = vec![
        wide(15, "TAB", 6, 4),
        key(16, "Q"),
        key(17, "W"),
        key(18, "E"),
        key(19, "R"),
        key(20, "T"),
        key(21, "Y"),
        key(22, "U"),
        key(23, "I"),
        key(24, "O"),
        key(25, "P"),
        key(26, "["),
        key(27, "]"),
        wide(43, "\\", 6, 4),
    ];
    append_navigation(
        &mut qwerty,
        navigation,
        [key(111, "DEL"), key(107, "END"), key(109, "PGD")],
    );
    append_numpad(
        &mut qwerty,
        numpad,
        [key(71, "7"), key(72, "8"), key(73, "9"), key(78, "+")],
    );
    rows.push(qwerty);

    let mut home = vec![
        wide(58, "CAPS", 7, 5),
        key(30, "A"),
        key(31, "S"),
        key(32, "D"),
        key(33, "F"),
        key(34, "G"),
        key(35, "H"),
        key(36, "J"),
        key(37, "K"),
        key(38, "L"),
        key(39, ";"),
        key(40, "'"),
        wide(28, "ENTER", 9, 6),
    ];
    if navigation {
        home.extend([gap(14)]);
    }
    append_numpad(
        &mut home,
        numpad,
        [key(75, "4"), key(76, "5"), key(77, "6"), key(78, "+")],
    );
    rows.push(home);

    let mut lower = vec![
        wide(42, "SHIFT", 9, 6),
        key(44, "Z"),
        key(45, "X"),
        key(46, "C"),
        key(47, "V"),
        key(48, "B"),
        key(49, "N"),
        key(50, "M"),
        key(51, ","),
        key(52, "."),
        key(53, "/"),
        wide(54, "SHIFT", 11, 7),
    ];
    append_navigation(&mut lower, navigation, [gap(4), key(103, "UP"), gap(4)]);
    append_numpad(
        &mut lower,
        numpad,
        [key(79, "1"), key(80, "2"), key(81, "3"), key(96, "ENT")],
    );
    rows.push(lower);

    let mut bottom = vec![
        wide(29, "CTRL", 6, 4),
        wide(125, "SUPER", 7, 5),
        wide(56, "ALT", 6, 4),
        wide(57, "SPACE", 24, 14),
        wide(100, "ALT", 6, 4),
        wide(127, "MENU", 7, 5),
        wide(97, "CTRL", 7, 5),
    ];
    append_navigation(
        &mut bottom,
        navigation,
        [key(105, "LFT"), key(108, "DWN"), key(106, "RGT")],
    );
    if numpad {
        bottom.extend([gap(2), wide(82, "0", 9, 6), key(83, "."), key(96, "ENT")]);
    }
    rows.push(bottom);
    rows
}

fn append_navigation(row: &mut Vec<Keycap>, visible: bool, keys: [Keycap; 3]) {
    if visible {
        row.push(gap(2));
        row.extend(keys);
    }
}

fn append_numpad(row: &mut Vec<Keycap>, visible: bool, keys: [Keycap; 4]) {
    if visible {
        row.push(gap(2));
        row.extend(keys);
    }
}

fn keyboard_width(rows: &[Vec<Keycap>], compact: bool) -> u16 {
    rows.iter()
        .map(|row| {
            row.iter()
                .map(|key| {
                    let width = key.render_width(compact);
                    if key.code.is_some() && !compact {
                        width + 1
                    } else {
                        width
                    }
                })
                .sum::<usize>()
        })
        .max()
        .unwrap_or_default()
        .try_into()
        .unwrap_or(u16::MAX)
}

fn fit_label(label: &str, width: usize) -> String {
    label.chars().take(width).collect()
}

pub fn key_label(code: u16) -> String {
    let label = match code {
        1 => "ESC",
        2..=11 => return ((code - 1) % 10).to_string(),
        12 => "-",
        13 => "=",
        14 => "BACKSPACE",
        15 => "TAB",
        16 => "Q",
        17 => "W",
        18 => "E",
        19 => "R",
        20 => "T",
        21 => "Y",
        22 => "U",
        23 => "I",
        24 => "O",
        25 => "P",
        28 => "ENTER",
        30 => "A",
        31 => "S",
        32 => "D",
        33 => "F",
        34 => "G",
        35 => "H",
        36 => "J",
        37 => "K",
        38 => "L",
        42 | 54 => "SHIFT",
        44 => "Z",
        45 => "X",
        46 => "C",
        47 => "V",
        48 => "B",
        49 => "N",
        50 => "M",
        57 => "SPACE",
        103 => "UP",
        105 => "LEFT",
        106 => "RIGHT",
        108 => "DOWN",
        _ => return format!("KEY_{code}"),
    };
    label.to_owned()
}
