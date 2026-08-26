use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, List, ListItem, Padding, Paragraph, Wrap},
};

use crate::{
    app::{App, Mode, NoticeLevel},
    keyboard_widget::{KeyboardDeck, KeyboardStyles, key_label},
    theme::Palette,
};

pub fn render(frame: &mut Frame, app: &mut App) {
    let palette = *app.themes.resolve(app.active_theme()).1;
    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::new().bg(palette.background).fg(palette.text)),
        area,
    );

    if area.width < 52 || area.height < 15 {
        render_too_small(frame, &palette, area);
        return;
    }

    let [header, chassis, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Fill(1),
        Constraint::Length(2),
    ])
    .areas(area);
    render_header(frame, app, &palette, header);
    render_chassis(frame, app, &palette, chassis);
    render_footer(frame, app, &palette, footer);

    match app.mode {
        Mode::Devices => render_device_drawer(frame, app, &palette),
        Mode::Outputs => render_output_drawer(frame, app, &palette),
        Mode::Themes => render_theme_lab(frame, app, &palette),
        Mode::Help => render_help_drawer(frame, &palette),
        Mode::Quit => render_quit(frame, &palette),
        Mode::Main => {}
    }
}

fn render_header(frame: &mut Frame, app: &App, palette: &Palette, area: Rect) {
    let [brand, context, status] = Layout::horizontal([
        Constraint::Length(32),
        Constraint::Fill(1),
        Constraint::Length(18),
    ])
    .areas(area);

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                " 󰌌 ",
                Style::new()
                    .fg(palette.background)
                    .bg(palette.accent)
                    .bold(),
            ),
            Span::styled(" WAYVIBES", Style::new().fg(palette.text).bold()),
            Span::styled(" / SAMPLER-01", Style::new().fg(palette.muted)),
        ])),
        brand,
    );

    let context_text = if app.demo {
        " PREVIEW MODE · CONTROLS LOCKED ".into()
    } else {
        app.selected_pack()
            .map(|pack| pack.display_name.to_uppercase())
            .unwrap_or_else(|| "NO PACK LOADED".into())
    };
    frame.render_widget(
        Paragraph::new(context_text)
            .style(if app.demo {
                Style::new()
                    .fg(palette.background)
                    .bg(palette.accent)
                    .bold()
            } else {
                Style::new().fg(palette.muted)
            })
            .alignment(Alignment::Center),
        context,
    );

    let (symbol, label, color) = if app.demo {
        ("■", "SAFE", palette.accent)
    } else {
        match app.process.status_label() {
            "RUNNING" => ("●", "RUNNING", palette.success),
            "STARTING" | "STOPPING" => ("◐", app.process.status_label(), palette.accent),
            "FAILED" => ("●", "FAILED", palette.danger),
            _ => ("○", app.process.status_label(), palette.muted),
        }
    };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(format!("{symbol} "), Style::new().fg(color).bold()),
            Span::styled(label, Style::new().fg(color).bold()),
            Span::styled("  ", Style::new()),
        ]))
        .alignment(Alignment::Right),
        status,
    );
}

fn render_chassis(frame: &mut Frame, app: &mut App, palette: &Palette, area: Rect) {
    let shell = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(Style::new().fg(palette.border))
        .style(Style::new().bg(palette.surface).fg(palette.text));
    let inner = shell.inner(area);
    frame.render_widget(shell, area);

    let controls_height = if inner.height >= 18 { 4 } else { 3 };
    let [content, controls] =
        Layout::vertical([Constraint::Fill(1), Constraint::Length(controls_height)]).areas(inner);

    if content.width >= 90 {
        let bank_width = (content.width / 3)
            .clamp(32, 42)
            .min(content.width.saturating_sub(48));
        let [bank, deck] =
            Layout::horizontal([Constraint::Length(bank_width), Constraint::Fill(1)])
                .areas(content);
        render_bank(frame, app, palette, bank, Borders::RIGHT);
        render_deck(frame, app, palette, deck);
    } else {
        let bank_height = content.height.saturating_sub(10).clamp(3, 7);
        let [bank, deck] =
            Layout::vertical([Constraint::Length(bank_height), Constraint::Fill(1)]).areas(content);
        render_bank(frame, app, palette, bank, Borders::BOTTOM);
        render_deck(frame, app, palette, deck);
    }

    render_controls(frame, app, palette, controls);
}

fn render_bank(frame: &mut Frame, app: &mut App, palette: &Palette, area: Rect, borders: Borders) {
    let active = app.process.active_spec().map(|spec| spec.soundpack.clone());
    let name_width = area.width.saturating_sub(10) as usize;
    let items = app.soundpacks.iter().enumerate().map(|(index, pack)| {
        let active_marker = if active.as_ref() == Some(&pack.path) {
            "●"
        } else {
            " "
        };
        let marker_style = if active_marker == "●" {
            Style::new().fg(palette.success)
        } else {
            Style::new().fg(palette.dim)
        };
        let pack_style = if pack.is_valid() {
            Style::new().fg(palette.text)
        } else {
            Style::new().fg(palette.danger)
        };
        ListItem::new(Line::from(vec![
            Span::styled(format!(" {active_marker} "), marker_style),
            Span::styled(format!("{:02} ", index + 1), Style::new().fg(palette.muted)),
            Span::styled(truncate(&pack.display_name, name_width), pack_style),
        ]))
    });

    let block = Block::default()
        .borders(borders)
        .border_style(Style::new().fg(palette.border))
        .title(Line::from(vec![
            Span::styled(" 󰏗  BANK ", Style::new().fg(palette.accent).bold()),
            Span::styled(
                format!("{:02} ", app.soundpacks.len()),
                Style::new().fg(palette.muted),
            ),
        ]))
        .padding(Padding::new(0, 1, 1, 0));
    let list = List::new(items)
        .block(block)
        .highlight_symbol("▌")
        .highlight_style(
            Style::new()
                .fg(palette.text)
                .bg(palette.accent_dim)
                .add_modifier(Modifier::BOLD),
        );
    frame.render_stateful_widget(list, area, &mut app.pack_state);
}

fn render_deck(frame: &mut Frame, app: &App, palette: &Palette, area: Rect) {
    if area.height < 10 {
        render_compact_deck(frame, app, palette, area);
        return;
    }

    let compact_vertical = area.height < 14;
    let [identity, keyboard, telemetry] = Layout::vertical([
        Constraint::Length(if compact_vertical { 2 } else { 3 }),
        Constraint::Fill(1),
        Constraint::Length(if compact_vertical { 1 } else { 2 }),
    ])
    .areas(area.inner(Margin::new(2, 0)));

    let Some(pack) = app.selected_pack() else {
        frame.render_widget(
            Paragraph::new("NO SOUNDPACKS FOUND")
                .style(Style::new().fg(palette.danger).bold())
                .alignment(Alignment::Center),
            area,
        );
        return;
    };

    let [meta, name] =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(identity);
    let [preset, format] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(18)]).areas(meta);
    let preset_number = app.pack_state.selected().map_or(0, |index| index + 1);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("PRESET ", Style::new().fg(palette.muted)),
            Span::styled(
                format!("{preset_number:02}"),
                Style::new().fg(palette.accent).bold(),
            ),
        ])),
        preset,
    );
    let layout_name = if pack.includes_numpad {
        "FULL-SIZE"
    } else {
        "TKL / 80%"
    };
    frame.render_widget(
        Paragraph::new(layout_name)
            .style(Style::new().fg(palette.muted))
            .alignment(Alignment::Right),
        format,
    );
    frame.render_widget(
        Paragraph::new(pack.display_name.as_str())
            .style(Style::new().fg(palette.accent).bold())
            .wrap(Wrap { trim: false }),
        name,
    );

    let styles = KeyboardStyles::from(palette);
    let keybed = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Thick)
        .border_style(Style::new().fg(palette.border))
        .style(Style::new().bg(palette.raised).fg(palette.text))
        .title(Line::from(vec![
            Span::styled(" KEYBED ", Style::new().fg(palette.text).bold()),
            Span::styled(
                if app.key_monitor.is_connected() {
                    "● LIVE "
                } else {
                    "○ OFFLINE "
                },
                Style::new().fg(if app.key_monitor.is_connected() {
                    palette.success
                } else {
                    palette.danger
                }),
            ),
        ]));
    let keyboard_inner = keybed.inner(keyboard).inner(Margin::new(1, 0));
    frame.render_widget(keybed, keyboard);
    frame.render_widget(
        KeyboardDeck::new(
            &pack.mapped_keys,
            &app.key_monitor,
            pack.includes_numpad,
            styles,
        ),
        keyboard_inner,
    );

    let monitor = if app.key_monitor.is_connected() {
        Span::styled("󰌌 LIVE", Style::new().fg(palette.success).bold())
    } else {
        Span::styled("󰌌 OFFLINE", Style::new().fg(palette.danger).bold())
    };
    let last_key = app
        .key_monitor
        .last_key()
        .map(key_label)
        .unwrap_or_else(|| "waiting".into());
    let mapped = app
        .key_monitor
        .last_key()
        .is_some_and(|code| pack.mapped_keys.contains(&code));
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            monitor,
            Span::styled("   LAST ", Style::new().fg(palette.muted)),
            Span::styled(
                last_key,
                Style::new()
                    .fg(if mapped {
                        palette.accent
                    } else {
                        palette.muted
                    })
                    .bold(),
            ),
            Span::styled(
                format!("   {:03} MAPPED", pack.key_count),
                Style::new().fg(palette.muted),
            ),
            Span::styled(
                if pack.includes_numpad && keyboard_inner.width < 104 {
                    "   NUMPAD HIDDEN"
                } else {
                    ""
                },
                Style::new().fg(palette.dim),
            ),
        ])),
        telemetry,
    );
}

fn render_compact_deck(frame: &mut Frame, app: &App, palette: &Palette, area: Rect) {
    let pack = app
        .selected_pack()
        .map(|pack| pack.display_name.as_str())
        .unwrap_or("No pack");
    let last = app
        .key_monitor
        .last_key()
        .map(key_label)
        .unwrap_or_else(|| "waiting".into());
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(vec![
                Span::styled(" DECK / ", Style::new().fg(palette.muted)),
                Span::styled(pack, Style::new().fg(palette.accent).bold()),
            ]),
            Line::from(vec![
                Span::styled(" 󰌌 LAST ", Style::new().fg(palette.muted)),
                Span::styled(last, Style::new().fg(palette.text).bold()),
            ]),
        ]),
        area,
    );
}

fn render_controls(frame: &mut Frame, app: &App, palette: &Palette, area: Rect) {
    let block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::new().fg(palette.border));
    let inner = block.inner(area).inner(Margin::new(1, 0));
    frame.render_widget(block, area);

    let [signal, fader, annunciator] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Fill(1),
    ])
    .areas(inner);
    render_signal_chain(frame, app, palette, signal);
    render_fader(frame, app, palette, fader);
    render_annunciator(frame, app, palette, annunciator);
}

fn render_signal_chain(frame: &mut Frame, app: &App, palette: &Palette, area: Rect) {
    let pack = app
        .selected_pack()
        .map(|pack| truncate(&pack.display_name, 22))
        .unwrap_or_else(|| "NO PACK".into());
    let output = app
        .config
        .wayvibes
        .output_sink
        .as_deref()
        .map(|sink| truncate(sink, 22))
        .unwrap_or_else(|| "SYSTEM DEFAULT".into());
    let input_color = if app.device_ready {
        palette.success
    } else {
        palette.danger
    };
    let compact = area.width < 86;
    let input = if compact {
        "KEYBOARD".into()
    } else {
        truncate(&app.selected_device, 24)
    };
    let output = if compact { "DEFAULT".into() } else { output };

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("󰌌 INPUT  ", Style::new().fg(palette.muted)),
            Span::styled(input, Style::new().fg(input_color).bold()),
            Span::styled("  ───▶  ", Style::new().fg(palette.border)),
            Span::styled("󰏗 PACK  ", Style::new().fg(palette.muted)),
            Span::styled(pack, Style::new().fg(palette.accent).bold()),
            Span::styled("  ───▶  ", Style::new().fg(palette.border)),
            Span::styled("󰕾 OUT  ", Style::new().fg(palette.muted)),
            Span::styled(output, Style::new().fg(palette.text)),
        ])),
        area,
    );
}

fn render_fader(frame: &mut Frame, app: &App, palette: &Palette, area: Rect) {
    let desired = app.config.wayvibes.volume;
    let active = app.process.active_spec().map(|spec| spec.volume);
    let bar_width = area.width.saturating_sub(46).clamp(12, 34) as usize;
    let active_position = active
        .map(|volume| ((volume / 10.0) * bar_width as f32).floor() as usize)
        .map(|position| position.min(bar_width.saturating_sub(1)));
    let mut spans = vec![
        Span::styled("󰕾 VOL ", Style::new().fg(palette.muted)),
        Span::styled(
            format!("{desired:04.1}  "),
            Style::new().fg(palette.accent).bold(),
        ),
    ];
    for (position, symbol) in fader_fill(desired, bar_width).into_iter().enumerate() {
        let (symbol, style) = if active_position == Some(position) {
            ("◆", Style::new().fg(palette.success).bold())
        } else {
            (
                symbol,
                Style::new().fg(if symbol == "─" {
                    palette.dim
                } else {
                    palette.accent
                }),
            )
        };
        spans.push(Span::styled(symbol, style));
    }
    if app.has_pending_changes() {
        spans.push(Span::styled(
            "  PENDING",
            Style::new().fg(palette.accent).bold(),
        ));
    } else if app.process.is_running() {
        spans.push(Span::styled(
            "  ACTIVE",
            Style::new().fg(palette.success).bold(),
        ));
    } else {
        spans.push(Span::styled("  READY", Style::new().fg(palette.muted)));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn fader_fill(volume: f32, width: usize) -> Vec<&'static str> {
    const FRACTION: [&str; 8] = ["─", "▏", "▎", "▍", "▌", "▋", "▊", "▉"];
    let eighths = ((volume.clamp(0.0, 10.0) / 10.0) * width as f32 * 8.0).round() as usize;
    (0..width)
        .map(|index| match eighths.saturating_sub(index * 8) {
            0 => "─",
            remaining if remaining < 8 => FRACTION[remaining],
            _ => "━",
        })
        .collect()
}

fn render_annunciator(frame: &mut Frame, app: &App, palette: &Palette, area: Rect) {
    let line = if app.demo {
        Line::from(vec![
            Span::styled("■ PREVIEW MODE  ", Style::new().fg(palette.accent).bold()),
            Span::styled(
                "Typing lights the keybed only. Alt+P returns live controls.",
                Style::new().fg(palette.text),
            ),
        ])
    } else if let Some(notice) = &app.notice {
        let color = match notice.level {
            NoticeLevel::Info => palette.success,
            NoticeLevel::Warning => palette.accent,
            NoticeLevel::Error => palette.danger,
        };
        Line::from(vec![
            Span::styled("■ ", Style::new().fg(color)),
            Span::styled(&notice.text, Style::new().fg(color)),
        ])
    } else if let Some(error) = app.process.last_error() {
        Line::from(vec![
            Span::styled("■ PROCESS  ", Style::new().fg(palette.danger).bold()),
            Span::styled(error, Style::new().fg(palette.danger)),
        ])
    } else if let Some(error) = app.key_monitor.error() {
        Line::from(vec![
            Span::styled("■ MONITOR  ", Style::new().fg(palette.danger).bold()),
            Span::styled(error, Style::new().fg(palette.danger)),
        ])
    } else if let Some(log) = app.process.log_path() {
        Line::from(vec![
            Span::styled("■ SYSTEM  ", Style::new().fg(palette.success).bold()),
            Span::styled(
                format!("Signal path ready  /  {}", log.display()),
                Style::new().fg(palette.muted),
            ),
        ])
    } else {
        Line::from(vec![
            Span::styled("■ SYSTEM  ", Style::new().fg(palette.success).bold()),
            Span::styled("Signal path ready", Style::new().fg(palette.muted)),
        ])
    };
    frame.render_widget(Paragraph::new(line), area);
}

fn render_footer(frame: &mut Frame, app: &App, palette: &Palette, area: Rect) {
    let hints = match app.mode {
        Mode::Main if app.demo => vec![
            ("ALT+P", "LIVE"),
            ("T", "THEMES"),
            ("?", "HELP"),
            ("Q", "QUIT"),
        ],
        Mode::Main => vec![
            ("ENTER", "APPLY"),
            (
                "S",
                if app.process.is_running() {
                    "STOP"
                } else {
                    "START"
                },
            ),
            ("D", "INPUT"),
            ("T", "THEME"),
            ("ALT+P", if app.demo { "LIVE" } else { "PREVIEW" }),
            ("O", "OUTPUT"),
            ("?", "MORE"),
        ],
        Mode::Devices | Mode::Outputs => {
            vec![("J/K", "MOVE"), ("ENTER", "SELECT"), ("ESC", "CLOSE")]
        }
        Mode::Themes => vec![
            ("J/K", "PREVIEW"),
            ("ENTER", if app.demo { "SELECT" } else { "APPLY" }),
            ("ESC", "REVERT"),
        ],
        Mode::Help => vec![("ESC", "CLOSE")],
        Mode::Quit => vec![
            ("L", "LEAVE RUNNING"),
            ("S", "STOP + QUIT"),
            ("ESC", "CANCEL"),
        ],
    };
    let mut spans = Vec::new();
    for (index, (key, action)) in hints.into_iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw("   "));
        }
        spans.push(Span::styled(
            format!(" {key} "),
            Style::new().fg(palette.background).bg(palette.text).bold(),
        ));
        spans.push(Span::styled(
            format!(" {action}"),
            Style::new().fg(palette.muted),
        ));
    }
    frame.render_widget(
        Paragraph::new(Line::from(spans)).alignment(Alignment::Center),
        area,
    );
}

fn render_device_drawer(frame: &mut Frame, app: &mut App, palette: &Palette) {
    let area = drawer_area(frame.area());
    frame.render_widget(Clear, area);
    let block = drawer_block(" 󰌌  INPUT ROUTING ", palette);
    let inner = block.inner(area).inner(Margin::new(1, 1));
    frame.render_widget(block, area);
    let [summary, list_area, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(2),
    ])
    .areas(inner);
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled(
                "SELECT EVDEV SOURCE",
                Style::new().fg(palette.accent).bold(),
            ),
            Line::styled(
                format!(
                    "{} readable / {} inaccessible",
                    app.devices.len(),
                    app.inaccessible_devices
                ),
                Style::new().fg(palette.muted),
            ),
        ]),
        summary,
    );
    let items = app.devices.iter().map(|device| {
        let selected = device.display_name() == app.selected_device;
        ListItem::new(Line::from(vec![
            Span::styled(
                if selected { "● " } else { "○ " },
                Style::new().fg(if selected {
                    palette.success
                } else {
                    palette.dim
                }),
            ),
            Span::raw(device.display_name()),
        ]))
    });
    let list = List::new(items)
        .highlight_symbol("▌")
        .highlight_style(Style::new().fg(palette.text).bg(palette.accent_dim).bold());
    frame.render_stateful_widget(list, list_area, &mut app.device_state);
    frame.render_widget(
        Paragraph::new("Enter writes WayVibes' native input configuration")
            .style(Style::new().fg(palette.muted))
            .wrap(Wrap { trim: true }),
        footer,
    );
}

fn render_output_drawer(frame: &mut Frame, app: &mut App, palette: &Palette) {
    let area = drawer_area(frame.area());
    frame.render_widget(Clear, area);
    let block = drawer_block(" 󰕾  OUTPUT ROUTING ", palette);
    let inner = block.inner(area).inner(Margin::new(1, 1));
    frame.render_widget(block, area);
    let [summary, list, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(3),
    ])
    .areas(inner);
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled(
                "PULSE / PIPEWIRE SINK",
                Style::new().fg(palette.accent).bold(),
            ),
            Line::styled(
                "Best-effort PULSE_SINK override",
                Style::new().fg(palette.muted),
            ),
        ]),
        summary,
    );
    let items = app.outputs.iter().map(|sink| {
        let configured = sink.name == app.config.wayvibes.output_sink;
        let suffix = if sink.is_default { "  DEFAULT" } else { "" };
        ListItem::new(Line::from(vec![
            Span::styled(
                if configured { "● " } else { "○ " },
                Style::new().fg(if configured {
                    palette.success
                } else {
                    palette.dim
                }),
            ),
            Span::raw(&sink.description),
            Span::styled(suffix, Style::new().fg(palette.muted)),
        ]))
    });
    let list_widget = List::new(items)
        .highlight_symbol("▌")
        .highlight_style(Style::new().fg(palette.text).bg(palette.accent_dim).bold());
    frame.render_stateful_widget(list_widget, list, &mut app.output_state);
    frame.render_widget(
        Paragraph::new("WayVibes needs native output-device support for guaranteed routing.")
            .style(Style::new().fg(palette.muted))
            .wrap(Wrap { trim: true }),
        footer,
    );
}

fn render_theme_lab(frame: &mut Frame, app: &mut App, palette: &Palette) {
    let area = drawer_area(frame.area());
    frame.render_widget(Clear, area);
    let block = drawer_block(" THEME LAB / LIVE PREVIEW ", palette);
    let inner = block.inner(area).inner(Margin::new(1, 1));
    frame.render_widget(block, area);

    let [summary, body, footer] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(2),
    ])
    .areas(inner);
    let name = app.themes.resolve(app.active_theme()).0;
    let source = if app.themes.is_builtin(name) {
        "BUILT-IN"
    } else {
        "CUSTOM"
    };
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled(name.to_uppercase(), Style::new().fg(palette.accent).bold()),
            Line::styled(source, Style::new().fg(palette.muted)),
        ]),
        summary,
    );

    let [list_area, preview] =
        Layout::horizontal([Constraint::Length(21), Constraint::Fill(1)]).areas(body);
    let items = (0..app.themes.len()).map(|index| {
        let theme = app.themes.name_at(index);
        let source = if app.themes.is_builtin(theme) {
            ""
        } else {
            " +"
        };
        ListItem::new(Line::from(vec![
            Span::styled(format!("{:02} ", index + 1), Style::new().fg(palette.dim)),
            Span::styled(theme, Style::new().fg(palette.text)),
            Span::styled(source, Style::new().fg(palette.accent)),
        ]))
    });
    let list = List::new(items)
        .highlight_symbol("▌")
        .highlight_style(Style::new().fg(palette.text).bg(palette.accent_dim).bold());
    frame.render_stateful_widget(list, list_area, &mut app.theme_state);

    let chips = Line::from(vec![
        Span::styled("  ■ ", Style::new().fg(palette.background)),
        Span::styled("BASE  ", Style::new().fg(palette.muted)),
        Span::styled("■ ", Style::new().fg(palette.surface)),
        Span::styled("SURFACE  ", Style::new().fg(palette.muted)),
        Span::styled("■ ", Style::new().fg(palette.text)),
        Span::styled("TEXT", Style::new().fg(palette.muted)),
    ]);
    let signals = Line::from(vec![
        Span::styled("■ ", Style::new().fg(palette.accent)),
        Span::styled("ACCENT  ", Style::new().fg(palette.muted)),
        Span::styled("■ ", Style::new().fg(palette.success)),
        Span::styled("OK  ", Style::new().fg(palette.muted)),
        Span::styled("■ ", Style::new().fg(palette.danger)),
        Span::styled("ALERT", Style::new().fg(palette.muted)),
    ]);
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled("SEMANTIC PALETTE", Style::new().fg(palette.text).bold()),
            Line::raw(""),
            chips,
            signals,
        ])
        .wrap(Wrap { trim: true }),
        preview.inner(Margin::new(1, 0)),
    );
    frame.render_widget(
        Paragraph::new(if app.demo {
            "Enter selects for this session. Esc reverts."
        } else {
            "Enter applies and saves. Esc reverts."
        })
        .style(Style::new().fg(palette.muted))
        .wrap(Wrap { trim: true }),
        footer,
    );
}

fn render_help_drawer(frame: &mut Frame, palette: &Palette) {
    let area = drawer_area(frame.area());
    frame.render_widget(Clear, area);
    let block = drawer_block(" 󰋖  CONTROL MANUAL ", palette);
    let inner = block.inner(area).inner(Margin::new(2, 1));
    frame.render_widget(block, area);
    let lines = vec![
        help_line("ENTER", "Apply or restart selected setup", palette),
        help_line("S", "Start / stop WayVibes", palette),
        help_line("J K", "Navigate preset bank", palette),
        help_line("[ ]", "Volume down / up", palette),
        help_line("D", "Route keyboard input", palette),
        help_line("O", "Route audio output", palette),
        help_line(
            "T",
            "Cycle deck theme; custom palettes live in themes.json",
            palette,
        ),
        help_line("R", "Refresh hardware and packs", palette),
        help_line("Q", "Quit with process choice", palette),
        Line::raw(""),
        Line::styled("LIVE KEY MONITOR", Style::new().fg(palette.accent).bold()),
        Line::styled(
            "Mapped presses glow amber. Unmapped presses glow red. No key text or history is stored.",
            Style::new().fg(palette.muted),
        ),
    ];
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
}

fn render_quit(frame: &mut Frame, palette: &Palette) {
    let area = centered_fixed(58, 10, frame.area());
    frame.render_widget(Clear, area);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::new().fg(palette.accent))
        .style(Style::new().bg(palette.surface).fg(palette.text))
        .title(Line::styled(
            " TRANSPORT / EJECT ",
            Style::new().fg(palette.accent).bold(),
        ));
    frame.render_widget(
        Paragraph::new(vec![
            Line::raw(""),
            Line::styled(
                "WayVibes is still running",
                Style::new().fg(palette.text).bold(),
            ),
            Line::raw(""),
            Line::from("[L] Leave running     [S] Stop + quit"),
            Line::styled("[Esc] Return to deck", Style::new().fg(palette.muted)),
        ])
        .block(block)
        .alignment(Alignment::Center),
        area,
    );
}

fn render_too_small(frame: &mut Frame, palette: &Palette, area: Rect) {
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled("󰌌 WAYVIBES", Style::new().fg(palette.accent).bold()),
            Line::styled(
                "Terminal too small for the sampler deck",
                Style::new().fg(palette.text),
            ),
            Line::styled(
                "Minimum: 52 columns x 15 rows",
                Style::new().fg(palette.muted),
            ),
        ])
        .alignment(Alignment::Center),
        area,
    );
}

fn drawer_block(title: &'static str, palette: &Palette) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Thick)
        .border_style(Style::new().fg(palette.border))
        .style(Style::new().bg(palette.surface).fg(palette.text))
        .title(Line::styled(title, Style::new().fg(palette.accent).bold()))
}

fn drawer_area(area: Rect) -> Rect {
    let width = (area.width * 52 / 100).clamp(42, 72).min(area.width);
    Rect::new(
        area.right().saturating_sub(width),
        area.y.saturating_add(2),
        width,
        area.height.saturating_sub(4),
    )
}

fn centered_fixed(width: u16, height: u16, area: Rect) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(
        area.x + area.width.saturating_sub(width) / 2,
        area.y + area.height.saturating_sub(height) / 2,
        width,
        height,
    )
}

fn help_line(key: &'static str, action: &'static str, palette: &Palette) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!(" {key:<7}"), Style::new().fg(palette.accent).bold()),
        Span::styled(action, Style::new().fg(palette.text)),
    ])
}

fn truncate(value: &str, width: usize) -> String {
    if value.chars().count() <= width {
        return format!("{value:<width$}");
    }
    if width <= 1 {
        return "…".into();
    }
    let mut truncated = value.chars().take(width - 1).collect::<String>();
    truncated.push('…');
    truncated
}

#[cfg(test)]
mod tests {
    use std::{collections::BTreeSet, path::PathBuf};

    use ratatui::{Terminal, backend::TestBackend, widgets::ListState};

    use super::*;
    use crate::{
        config::Config, key_monitor::KeyMonitor, process::ProcessManager, soundpack::Soundpack,
        theme::ThemeSet,
    };

    #[test]
    fn renders_all_responsive_breakpoints() {
        for (width, height) in [(120, 34), (90, 26), (70, 22), (60, 20)] {
            let backend = TestBackend::new(width, height);
            let mut terminal = Terminal::new(backend).unwrap();
            let mut app = test_app(false);
            terminal.draw(|frame| render(frame, &mut app)).unwrap();

            let content = buffer_text(terminal.backend());
            assert!(content.contains("WAYVIBES"));
            assert!(content.contains("Razer Green (Blackwidow Elite) - Akira"));
            assert!(content.contains("VOL"));
            if width == 120 {
                assert!(content.contains('╭'));
                assert!(content.contains('╰'));
            } else if width == 90 {
                assert!(content.contains("[Q"));
            }
        }
    }

    #[test]
    fn renders_full_size_pack_and_drawers() {
        let backend = TestBackend::new(132, 36);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut app = test_app(true);
        terminal.draw(|frame| render(frame, &mut app)).unwrap();
        assert!(buffer_text(terminal.backend()).contains("FULL-SIZE"));

        app.mode = Mode::Help;
        terminal.draw(|frame| render(frame, &mut app)).unwrap();
        let content = buffer_text(terminal.backend());
        assert!(content.contains("CONTROL MANUAL"));

        app.mode = Mode::Themes;
        app.theme_preview = Some("sampler-light".into());
        app.theme_state.select(Some(1));
        terminal.draw(|frame| render(frame, &mut app)).unwrap();
        let content = buffer_text(terminal.backend());
        assert!(content.contains("THEME LAB"));
        assert!(content.contains("SEMANTIC PALETTE"));
        assert!(content.contains("sampler-light"));

        app.mode = Mode::Main;
        app.demo = true;
        terminal.draw(|frame| render(frame, &mut app)).unwrap();
        let content = buffer_text(terminal.backend());
        assert!(content.contains("PREVIEW MODE"));
        assert!(content.contains("CONTROLS LOCKED"));
        assert!(content.contains("SAFE"));
        assert!(content.contains("ALT+P"));
    }

    #[test]
    fn fader_distinguishes_consecutive_tenths() {
        assert_ne!(fader_fill(3.3, 20), fader_fill(3.4, 20));
        assert_ne!(fader_fill(3.3, 12), fader_fill(3.4, 12));
    }

    fn buffer_text(backend: &TestBackend) -> String {
        backend
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }

    fn test_app(includes_numpad: bool) -> App {
        let mut pack_state = ListState::default();
        pack_state.select(Some(0));
        App {
            config: Config::default(),
            demo: false,
            last_flash: None,
            flash_seed: 1,
            themes: ThemeSet::builtin(),
            theme_state: ListState::default(),
            theme_preview: None,
            theme_override: None,
            config_path: PathBuf::from("/tmp/unused-wayvibes-tui-test.json"),
            soundpacks: vec![Soundpack {
                path: "/tmp/test-pack".into(),
                directory_name: "test-pack".into(),
                display_name: "Razer Green (Blackwidow Elite) - Akira".into(),
                key_count: 4,
                mapped_keys: BTreeSet::from([16, 17, 30, 57]),
                includes_numpad,
                error: None,
            }],
            pack_state,
            devices: Vec::new(),
            device_state: ListState::default(),
            inaccessible_devices: 0,
            selected_device: "Test Keyboard".into(),
            device_ready: true,
            key_monitor: KeyMonitor::disconnected(),
            outputs: Vec::new(),
            output_state: ListState::default(),
            mode: Mode::Main,
            process: ProcessManager::empty(),
            notice: None,
            pending_launch: None,
            quit_after_stop: false,
            should_quit: false,
        }
    }
}
