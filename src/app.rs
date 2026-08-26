use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use anyhow::{Result, bail};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::widgets::ListState;

use crate::{
    audio::{self, OutputSink},
    config::{self, Config},
    device::{self, InputDevice},
    key_monitor::KeyMonitor,
    process::{LaunchSpec, ProcessManager},
    soundpack::{self, Soundpack},
    theme::{self, ThemeSet},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Main,
    Themes,
    Devices,
    Outputs,
    Help,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeLevel {
    Info,
    Warning,
    Error,
}

pub struct Notice {
    pub text: String,
    pub level: NoticeLevel,
    created_at: Instant,
}

impl Notice {
    fn new(text: impl Into<String>, level: NoticeLevel) -> Self {
        Self {
            text: text.into(),
            level,
            created_at: Instant::now(),
        }
    }

    fn expired(&self) -> bool {
        self.created_at.elapsed().as_secs() >= 5
    }
}

pub struct App {
    pub config: Config,
    pub demo: bool,
    pub last_flash: Option<Instant>,
    pub flash_seed: u64,
    pub themes: ThemeSet,
    pub theme_state: ListState,
    pub theme_preview: Option<String>,
    pub theme_override: Option<String>,
    pub config_path: PathBuf,
    pub soundpacks: Vec<Soundpack>,
    pub pack_state: ListState,
    pub devices: Vec<InputDevice>,
    pub device_state: ListState,
    pub inaccessible_devices: usize,
    pub selected_device: String,
    pub device_ready: bool,
    pub key_monitor: KeyMonitor,
    pub outputs: Vec<OutputSink>,
    pub output_state: ListState,
    pub mode: Mode,
    pub process: ProcessManager,
    pub notice: Option<Notice>,
    pub pending_launch: Option<LaunchSpec>,
    pub quit_after_stop: bool,
    pub should_quit: bool,
}

impl App {
    pub fn new(demo: bool) -> Result<Self> {
        let (config, config_path) = Config::load()?;
        let process = ProcessManager::load()?;
        let soundpacks = soundpack::discover(&config.general.soundpacks_dir);
        let (devices, inaccessible_devices) = device::discover();
        let (selected_device, device_ready) = device::selected_status(&devices);
        let selected_input = device::selected_device(&devices);
        let key_monitor = KeyMonitor::new(selected_input.as_ref());
        let outputs = audio::discover_sinks();

        let mut pack_state = ListState::default();
        let selection = config
            .ui
            .selected_soundpack
            .as_deref()
            .and_then(|selected| {
                soundpacks
                    .iter()
                    .position(|pack| pack.directory_name == selected)
            })
            .or((!soundpacks.is_empty()).then_some(0));
        pack_state.select(selection);

        let mut device_state = ListState::default();
        device_state.select((!devices.is_empty()).then_some(0));
        let mut output_state = ListState::default();
        let output_selection = outputs
            .iter()
            .position(|sink| sink.name == config.wayvibes.output_sink)
            .unwrap_or(0);
        output_state.select(Some(output_selection));

        let themes = ThemeSet::load(&config::themes_path());
        let mut theme_state = ListState::default();
        theme_state.select(Some(themes.index_of(config.ui.theme.as_deref())));
        let (_, theme_errors) = theme::load_user_themes(&config::themes_path());
        let startup_notice = (!theme_errors.is_empty()).then(|| {
            Notice::new(
                format!("Custom themes skipped: {}", theme_errors.join("; ")),
                NoticeLevel::Warning,
            )
        });

        Ok(Self {
            config,
            demo,
            last_flash: None,
            flash_seed: 0x2545F4914F6CDD1D,
            themes,
            theme_state,
            theme_preview: None,
            theme_override: None,
            config_path,
            soundpacks,
            pack_state,
            devices,
            device_state,
            inaccessible_devices,
            selected_device,
            device_ready,
            key_monitor,
            outputs,
            output_state,
            mode: Mode::Main,
            process,
            notice: startup_notice,
            pending_launch: None,
            quit_after_stop: false,
            should_quit: false,
        })
    }

    pub fn handle_event(&mut self, event: Event) -> Result<()> {
        let Event::Key(key) = event else {
            return Ok(());
        };
        if key.kind != KeyEventKind::Press {
            return Ok(());
        }
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return self.request_quit();
        }
        if key.modifiers.contains(KeyModifiers::ALT) && key.code == KeyCode::Char('p') {
            self.demo = !self.demo;
            if self.demo {
                self.pending_launch = None;
            }
            self.notify(
                if self.demo {
                    "Preview on: keys only light up the deck."
                } else {
                    "Preview off: controls are live again."
                },
                NoticeLevel::Info,
            );
            return Ok(());
        }
        if self.demo
            && !matches!(self.mode, Mode::Themes | Mode::Quit)
            && !matches!(key.code, KeyCode::Esc | KeyCode::Char('q' | '?' | 't'))
        {
            return Ok(());
        }

        match self.mode {
            Mode::Main => self.handle_main_key(key),
            Mode::Themes => self.handle_theme_key(key),
            Mode::Devices => self.handle_device_key(key),
            Mode::Outputs => self.handle_output_key(key),
            Mode::Help => {
                if matches!(
                    key.code,
                    KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q')
                ) {
                    self.mode = Mode::Main;
                }
                Ok(())
            }
            Mode::Quit => self.handle_quit_key(key),
        }
    }

    const FLASH_INTERVAL: Duration = Duration::from_millis(400);

    pub fn tick(&mut self) -> Result<()> {
        self.key_monitor.poll();
        if self.demo && !self.key_monitor.has_seen_input() && self.flash_due() {
            self.flash_a_mapped_key();
        }
        self.process.tick()?;
        if self.notice.as_ref().is_some_and(Notice::expired) {
            self.notice = None;
        }
        if !self.demo
            && !self.process.is_running()
            && let Some(mut spec) = self.pending_launch.take()
        {
            self.revalidate_device();
            if self.device_ready {
                spec.input_device = self.selected_device.clone();
                match self.process.start(spec) {
                    Ok(()) => self.notify(
                        "WayVibes restarted with the selected settings.",
                        NoticeLevel::Info,
                    ),
                    Err(error) => self.notify(error.to_string(), NoticeLevel::Error),
                }
            } else {
                self.mode = Mode::Devices;
                self.notify(
                    "The selected keyboard is no longer readable.",
                    NoticeLevel::Error,
                );
            }
        }
        if self.quit_after_stop && !self.process.is_running() {
            self.should_quit = true;
        }
        Ok(())
    }

    pub fn selected_pack(&self) -> Option<&Soundpack> {
        self.pack_state
            .selected()
            .and_then(|index| self.soundpacks.get(index))
    }

    pub fn active_theme(&self) -> Option<&str> {
        self.theme_preview
            .as_deref()
            .or(self.theme_override.as_deref())
            .or(self.config.ui.theme.as_deref())
    }

    pub fn desired_spec(&self) -> Option<LaunchSpec> {
        let pack = self
            .selected_pack()?
            .is_valid()
            .then(|| self.selected_pack())
            .flatten()?;
        Some(LaunchSpec {
            command: self.config.general.wayvibes_command.clone(),
            soundpack: pack.path.clone(),
            volume: self.config.wayvibes.volume,
            input_device: self.selected_device.clone(),
            output_sink: self.config.wayvibes.output_sink.clone(),
        })
    }

    pub fn has_pending_changes(&self) -> bool {
        self.process
            .active_spec()
            .zip(self.desired_spec().as_ref())
            .is_some_and(|(active, desired)| active != desired)
    }

    pub fn notify(&mut self, text: impl Into<String>, level: NoticeLevel) {
        self.notice = Some(Notice::new(text, level));
    }

    fn handle_main_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('q') => self.request_quit(),
            KeyCode::Char('?') => {
                self.mode = Mode::Help;
                Ok(())
            }
            KeyCode::Down | KeyCode::Char('j') => {
                move_selection(&mut self.pack_state, self.soundpacks.len(), 1);
                self.persist_selection()
            }
            KeyCode::Up | KeyCode::Char('k') => {
                move_selection(&mut self.pack_state, self.soundpacks.len(), -1);
                self.persist_selection()
            }
            KeyCode::Enter => self.apply_selection(),
            KeyCode::Char('s') => self.toggle_process(),
            KeyCode::Char('d') => {
                self.mode = Mode::Devices;
                Ok(())
            }
            KeyCode::Char('o') => {
                self.mode = Mode::Outputs;
                Ok(())
            }
            KeyCode::Char('t') => {
                self.open_theme_lab();
                Ok(())
            }
            KeyCode::Char('r') => {
                self.refresh();
                Ok(())
            }
            KeyCode::Char(']') => self.change_volume(0.1),
            KeyCode::Char('[') => self.change_volume(-0.1),
            _ => Ok(()),
        }
    }

    fn handle_theme_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.theme_preview = None;
                self.mode = Mode::Main;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                move_selection(&mut self.theme_state, self.themes.len(), 1);
                self.sync_theme_preview();
            }
            KeyCode::Up | KeyCode::Char('k') => {
                move_selection(&mut self.theme_state, self.themes.len(), -1);
                self.sync_theme_preview();
            }
            KeyCode::Enter => self.apply_theme()?,
            _ => {}
        }
        Ok(())
    }

    fn handle_device_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => self.mode = Mode::Main,
            KeyCode::Down | KeyCode::Char('j') => {
                move_selection(&mut self.device_state, self.devices.len(), 1)
            }
            KeyCode::Up | KeyCode::Char('k') => {
                move_selection(&mut self.device_state, self.devices.len(), -1)
            }
            KeyCode::Enter => {
                if self.demo {
                    self.notify(
                        "Preview mode: input routing is disabled.",
                        NoticeLevel::Warning,
                    );
                    return Ok(());
                }
                let device = self
                    .device_state
                    .selected()
                    .and_then(|index| self.devices.get(index))
                    .cloned()
                    .ok_or_else(|| anyhow::anyhow!("no keyboard is available"))?;
                device::save_selection(&device)?;
                self.selected_device = device.display_name();
                self.device_ready = true;
                self.key_monitor.bind(Some(&device));
                self.notify(
                    "Input saved. Restart WayVibes to apply it.",
                    NoticeLevel::Info,
                );
                self.mode = Mode::Main;
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_output_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q') => self.mode = Mode::Main,
            KeyCode::Down | KeyCode::Char('j') => {
                move_selection(&mut self.output_state, self.outputs.len(), 1)
            }
            KeyCode::Up | KeyCode::Char('k') => {
                move_selection(&mut self.output_state, self.outputs.len(), -1)
            }
            KeyCode::Enter => {
                if self.demo {
                    self.notify(
                        "Preview mode: output routing is disabled.",
                        NoticeLevel::Warning,
                    );
                    return Ok(());
                }
                let sink = self
                    .output_state
                    .selected()
                    .and_then(|index| self.outputs.get(index))
                    .ok_or_else(|| anyhow::anyhow!("no output is available"))?;
                self.config.wayvibes.output_sink = sink.name.clone();
                self.config.save(&self.config_path)?;
                let message = if sink.name.is_some() {
                    "Output override saved. Restart to apply it; WayVibes support is best-effort."
                        .to_owned()
                } else {
                    "Using the system default output. Restart to apply it.".to_owned()
                };
                self.notify(message, NoticeLevel::Warning);
                self.mode = Mode::Main;
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_quit_key(&mut self, key: KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Char('l') => self.should_quit = true,
            KeyCode::Char('s') => {
                self.process.stop()?;
                self.quit_after_stop = true;
                self.mode = Mode::Main;
            }
            KeyCode::Esc | KeyCode::Char('q') => self.mode = Mode::Main,
            _ => {}
        }
        Ok(())
    }

    fn request_quit(&mut self) -> Result<()> {
        if self.process.is_running() {
            self.mode = Mode::Quit;
        } else {
            self.should_quit = true;
        }
        Ok(())
    }

    fn toggle_process(&mut self) -> Result<()> {
        if self.process.is_running() {
            self.pending_launch = None;
            self.process.stop()
        } else {
            self.start_selected()
        }
    }

    fn apply_selection(&mut self) -> Result<()> {
        let spec = self.validated_spec()?;
        if self.process.is_running() {
            if self.process.active_spec() == Some(&spec) {
                self.notify(
                    "The selected settings are already active.",
                    NoticeLevel::Info,
                );
                return Ok(());
            }
            self.pending_launch = Some(spec);
            self.process.stop()?;
        } else {
            self.process.start(spec)?;
            self.notify("WayVibes started.", NoticeLevel::Info);
        }
        Ok(())
    }

    fn start_selected(&mut self) -> Result<()> {
        let spec = self.validated_spec()?;
        self.process.start(spec)?;
        self.notify("WayVibes started.", NoticeLevel::Info);
        Ok(())
    }

    fn validated_spec(&mut self) -> Result<LaunchSpec> {
        self.revalidate_device();
        if !self.device_ready {
            self.mode = Mode::Devices;
            bail!("select a readable keyboard before starting WayVibes");
        }
        self.desired_spec()
            .ok_or_else(|| anyhow::anyhow!("select a valid soundpack first"))
    }

    fn change_volume(&mut self, amount: f32) -> Result<()> {
        self.config.wayvibes.volume =
            ((self.config.wayvibes.volume + amount).clamp(0.0, 10.0) * 10.0).round() / 10.0;
        self.config.save(&self.config_path)?;
        if self.process.is_running() {
            self.notify(
                "Volume changed. Press Enter to restart and apply it.",
                NoticeLevel::Warning,
            );
        }
        Ok(())
    }

    fn open_theme_lab(&mut self) {
        let name = self.themes.resolve(self.active_theme()).0;
        self.theme_state
            .select(Some(self.themes.index_of(Some(name))));
        self.theme_preview = Some(name.to_owned());
        self.mode = Mode::Themes;
    }

    fn sync_theme_preview(&mut self) {
        let index = self.theme_state.selected().unwrap_or_default();
        self.theme_preview = Some(self.themes.name_at(index).to_owned());
    }

    fn apply_theme(&mut self) -> Result<()> {
        let theme = self
            .theme_preview
            .take()
            .unwrap_or_else(|| self.themes.resolve(self.active_theme()).0.to_owned());
        if self.demo {
            self.theme_override = Some(theme);
        } else {
            self.config.ui.theme = Some(theme);
            self.config.save(&self.config_path)?;
        }
        self.mode = Mode::Main;
        Ok(())
    }

    fn flash_due(&mut self) -> bool {
        match self.last_flash {
            Some(seen) if seen.elapsed() < Self::FLASH_INTERVAL => false,
            _ => {
                self.last_flash = Some(Instant::now());
                true
            }
        }
    }

    fn flash_a_mapped_key(&mut self) {
        let Some(keys) = self
            .selected_pack()
            .map(|pack| pack.mapped_keys.iter().copied().collect::<Vec<_>>())
            .filter(|keys| !keys.is_empty())
        else {
            return;
        };
        self.flash_seed ^= self.flash_seed << 13;
        self.flash_seed ^= self.flash_seed >> 7;
        self.flash_seed ^= self.flash_seed << 17;
        let code = keys[(self.flash_seed % keys.len() as u64) as usize];
        self.key_monitor.simulate_press(code);
    }

    fn persist_selection(&mut self) -> Result<()> {
        if self.demo {
            return Ok(());
        }
        self.config.ui.selected_soundpack =
            self.selected_pack().map(|pack| pack.directory_name.clone());
        self.config.save(&self.config_path)
    }

    fn refresh(&mut self) {
        let selected = self.selected_pack().map(|pack| pack.directory_name.clone());
        self.soundpacks = soundpack::discover(&self.config.general.soundpacks_dir);
        self.pack_state.select(
            selected
                .and_then(|name| {
                    self.soundpacks
                        .iter()
                        .position(|pack| pack.directory_name == name)
                })
                .or((!self.soundpacks.is_empty()).then_some(0)),
        );
        self.revalidate_device();
        self.outputs = audio::discover_sinks();
        let output_selection = self
            .outputs
            .iter()
            .position(|sink| sink.name == self.config.wayvibes.output_sink)
            .unwrap_or(0);
        self.output_state.select(Some(output_selection));
        self.notify("Soundpacks and devices refreshed.", NoticeLevel::Info);
    }

    fn revalidate_device(&mut self) {
        (self.devices, self.inaccessible_devices) = device::discover();
        (self.selected_device, self.device_ready) = device::selected_status(&self.devices);
        let selected = device::selected_device(&self.devices);
        self.key_monitor.bind(selected.as_ref());
        self.device_state
            .select((!self.devices.is_empty()).then_some(0));
    }
}

fn move_selection(state: &mut ListState, length: usize, direction: isize) {
    if length == 0 {
        state.select(None);
        return;
    }
    let current = state.selected().unwrap_or(0);
    let next = if direction > 0 {
        (current + 1) % length
    } else if current == 0 {
        length - 1
    } else {
        current - 1
    };
    state.select(Some(next));
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use ratatui::widgets::ListState;

    use super::*;
    use crate::{config::Config, key_monitor::KeyMonitor, process::ProcessManager};

    fn test_app() -> App {
        App {
            config: Config::default(),
            demo: false,
            last_flash: None,
            flash_seed: 1,
            themes: ThemeSet::builtin(),
            theme_state: ListState::default(),
            theme_preview: None,
            theme_override: None,
            config_path: PathBuf::from("/tmp/unused-wayvibes-tui-app-test.json"),
            soundpacks: Vec::new(),
            pack_state: ListState::default(),
            devices: Vec::new(),
            device_state: ListState::default(),
            inaccessible_devices: 0,
            selected_device: String::new(),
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

    #[test]
    fn theme_lab_previews_applies_and_reverts() -> Result<()> {
        let mut app = test_app();
        app.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('t'),
            KeyModifiers::NONE,
        )))?;
        assert_eq!(app.mode, Mode::Themes);
        assert_eq!(app.theme_preview.as_deref(), Some("sampler"));

        app.handle_event(Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)))?;
        assert_eq!(app.theme_preview.as_deref(), Some("sampler-light"));

        app.handle_event(Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)))?;
        assert_eq!(app.mode, Mode::Main);
        assert!(app.theme_preview.is_none());
        assert!(app.config.ui.theme.is_none());

        app.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('t'),
            KeyModifiers::NONE,
        )))?;
        app.handle_event(Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)))?;
        app.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::NONE,
        )))?;
        assert_eq!(app.mode, Mode::Main);
        assert_eq!(app.config.ui.theme.as_deref(), Some("sampler-light"));
        Ok(())
    }

    #[test]
    fn alt_p_toggles_demo_mode() -> Result<()> {
        let mut app = test_app();
        assert!(!app.demo);
        let press = || Event::Key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::ALT));
        app.handle_event(press())?;
        assert!(app.demo);
        app.handle_event(press())?;
        assert!(!app.demo);
        Ok(())
    }

    #[test]
    fn demo_gate_ignores_all_normal_terminal_binds() -> Result<()> {
        let mut app = test_app();
        app.demo = true;
        for key in ['s', '[', ']', 'd', 'o', 'j', 'k', 'r'] {
            app.handle_event(Event::Key(KeyEvent::new(
                KeyCode::Char(key),
                KeyModifiers::NONE,
            )))?;
            assert!(app.notice.is_none(), "{key} must be silently ignored");
            assert_eq!(app.mode, Mode::Main);
        }
        Ok(())
    }

    #[test]
    fn entering_demo_cancels_a_pending_launch() -> Result<()> {
        let mut app = test_app();
        app.pending_launch = Some(LaunchSpec {
            command: "wayvibes".into(),
            soundpack: PathBuf::from("/tmp/pack"),
            volume: 1.0,
            input_device: "/dev/input/event0".into(),
            output_sink: None,
        });
        app.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('p'),
            KeyModifiers::ALT,
        )))?;
        assert!(app.demo);
        assert!(app.pending_launch.is_none());
        Ok(())
    }

    #[test]
    fn preview_quit_modal_allows_explicit_leave_or_stop() -> Result<()> {
        let mut leave = test_app();
        leave.demo = true;
        leave.mode = Mode::Quit;
        leave.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('l'),
            KeyModifiers::NONE,
        )))?;
        assert!(leave.should_quit);

        let mut stop = test_app();
        stop.demo = true;
        stop.mode = Mode::Quit;
        stop.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('s'),
            KeyModifiers::NONE,
        )))?;
        assert!(stop.quit_after_stop);
        assert_eq!(stop.mode, Mode::Main);
        Ok(())
    }

    #[test]
    fn demo_theme_lab_selects_for_the_session_without_writing_config() -> Result<()> {
        let mut app = test_app();
        app.demo = true;
        app.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('t'),
            KeyModifiers::NONE,
        )))?;
        app.handle_event(Event::Key(KeyEvent::new(KeyCode::Down, KeyModifiers::NONE)))?;
        app.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::NONE,
        )))?;
        assert_eq!(app.active_theme(), Some("sampler-light"));
        assert!(app.config.ui.theme.is_none());
        assert_eq!(app.mode, Mode::Main);
        Ok(())
    }

    #[test]
    fn demo_navigation_skips_config_persistence() -> Result<()> {
        let directory = std::env::temp_dir().join("wayvibes-tui-demo-persist");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("config.json");
        let _ = std::fs::remove_file(&path);
        let mut app = test_app();
        app.config_path = path.clone();
        app.demo = true;
        app.handle_event(Event::Key(KeyEvent::new(
            KeyCode::Char('j'),
            KeyModifiers::NONE,
        )))?;
        assert!(!path.exists(), "preview navigation must not write config");
        Ok(())
    }
}
