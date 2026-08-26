use std::{
    collections::{BTreeSet, HashMap},
    io,
    path::PathBuf,
    time::{Duration, Instant},
};

use evdev::{Device, EventSummary};

use crate::device::InputDevice;

const KEY_GLOW: Duration = Duration::from_millis(180);

pub struct KeyMonitor {
    device: Option<Device>,
    device_path: Option<PathBuf>,
    pressed: BTreeSet<u16>,
    recent: HashMap<u16, Instant>,
    last_key: Option<u16>,
    has_seen_input: bool,
    error: Option<String>,
}

impl KeyMonitor {
    pub fn new(selected: Option<&InputDevice>) -> Self {
        let mut monitor = Self::disconnected();
        monitor.bind(selected);
        monitor
    }

    pub fn disconnected() -> Self {
        Self {
            device: None,
            device_path: None,
            pressed: BTreeSet::new(),
            recent: HashMap::new(),
            last_key: None,
            has_seen_input: false,
            error: None,
        }
    }

    pub fn has_seen_input(&self) -> bool {
        self.has_seen_input
    }

    /// Lights a keycap without touching device state; used by preview mode.
    pub fn simulate_press(&mut self, code: u16) {
        let now = Instant::now();
        self.recent.insert(code, now);
        self.last_key = Some(code);
    }

    pub fn bind(&mut self, selected: Option<&InputDevice>) {
        let path = selected.map(|device| device.event_path.clone());
        if path == self.device_path && self.device.is_some() {
            return;
        }

        self.device = None;
        self.device_path = path.clone();
        self.pressed.clear();
        self.recent.clear();
        self.last_key = None;
        self.error = None;

        let Some(path) = path else {
            return;
        };
        match Device::open(&path).and_then(|device| {
            device.set_nonblocking(true)?;
            Ok(device)
        }) {
            Ok(device) => self.device = Some(device),
            Err(error) => self.error = Some(format!("key monitor: {error}")),
        }
    }

    pub fn poll(&mut self) {
        loop {
            let result = {
                let Some(device) = self.device.as_mut() else {
                    break;
                };
                device
                    .fetch_events()
                    .map(|events| events.collect::<Vec<_>>())
            };
            let events = match result {
                Ok(events) => events,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) => {
                    self.error = Some(format!("key monitor: {error}"));
                    self.device = None;
                    break;
                }
            };

            if events.is_empty() {
                break;
            }
            let now = Instant::now();
            for event in events {
                if let EventSummary::Key(_, key, value) = event.destructure() {
                    self.apply_event(key.code(), value, now);
                }
            }
        }

        let now = Instant::now();
        self.recent.retain(|code, seen| {
            self.pressed.contains(code) || now.duration_since(*seen) < KEY_GLOW
        });
    }

    pub fn is_active(&self, code: u16) -> bool {
        self.pressed.contains(&code)
            || self
                .recent
                .get(&code)
                .is_some_and(|seen| seen.elapsed() < KEY_GLOW)
    }

    pub fn last_key(&self) -> Option<u16> {
        self.last_key
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn is_connected(&self) -> bool {
        self.device.is_some()
    }

    fn apply_event(&mut self, code: u16, value: i32, now: Instant) {
        match value {
            0 => {
                self.pressed.remove(&code);
            }
            1 | 2 => {
                self.has_seen_input = true;
                self.pressed.insert(code);
                self.recent.insert(code, now);
                self.last_key = Some(code);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_press_repeat_and_release_without_history() {
        let mut monitor = KeyMonitor::disconnected();
        let now = Instant::now();

        monitor.apply_event(30, 1, now);
        assert!(monitor.pressed.contains(&30));
        assert_eq!(monitor.last_key(), Some(30));

        monitor.apply_event(30, 2, now);
        assert!(monitor.is_active(30));

        monitor.apply_event(30, 0, now);
        assert!(!monitor.pressed.contains(&30));
        assert!(monitor.is_active(30));
    }
}
