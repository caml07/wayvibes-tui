use std::{
    env, fs,
    fs::{File, OpenOptions},
    io::Read,
    os::unix::{fs::PermissionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail};
use fs2::FileExt;
use nix::{
    sys::signal::{Signal, killpg},
    unistd::{Pid, Uid},
};
use serde::{Deserialize, Serialize};

use crate::config::state_home;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LaunchSpec {
    pub command: String,
    pub soundpack: PathBuf,
    pub volume: f32,
    pub input_device: String,
    pub output_sink: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct RuntimeRecord {
    pid: u32,
    start_ticks: u64,
    spec: LaunchSpec,
    log_path: PathBuf,
}

pub struct ProcessManager {
    _lock: Option<File>,
    child: Option<Child>,
    record: Option<RuntimeRecord>,
    stopping_since: Option<Instant>,
    last_error: Option<String>,
    started_at: Option<Instant>,
    ready: bool,
}

impl ProcessManager {
    pub fn load() -> Result<Self> {
        let directory = ensure_runtime_directory()?;
        let lock = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(directory.join("instance.lock"))?;
        lock.try_lock_exclusive()
            .context("another wayvibes-tui instance is already open")?;
        let mut manager = Self {
            _lock: Some(lock),
            child: None,
            record: None,
            stopping_since: None,
            last_error: None,
            started_at: None,
            ready: false,
        };

        if let Ok(raw) = fs::read(runtime_record_path())
            && let Ok(record) = serde_json::from_slice::<RuntimeRecord>(&raw)
            && process_start_ticks(record.pid) == Some(record.start_ticks)
        {
            manager.record = Some(record);
            manager.ready = true;
        } else {
            let _ = fs::remove_file(runtime_record_path());
        }
        Ok(manager)
    }

    pub fn start(&mut self, spec: LaunchSpec) -> Result<()> {
        if self.is_running() {
            bail!("WayVibes is already running under this TUI");
        }

        let log_dir = state_home().join("wayvibes-tui");
        fs::create_dir_all(&log_dir)?;
        let log_path = log_dir.join("wayvibes.log");
        let log = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&log_path)?;
        let stderr = log.try_clone()?;

        let mut command = Command::new(&spec.command);
        command
            .arg(&spec.soundpack)
            .arg("-v")
            .arg(spec.volume.to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(stderr))
            .process_group(0);
        if let Some(sink) = &spec.output_sink {
            command.env("PULSE_SINK", sink);
        } else {
            command.env_remove("PULSE_SINK");
        }

        let mut child = command
            .spawn()
            .with_context(|| format!("failed to start {}", spec.command))?;
        let pid = child.id();
        let setup = (|| -> Result<RuntimeRecord> {
            let start_ticks =
                process_start_ticks(pid).context("cannot inspect the started process")?;
            let record = RuntimeRecord {
                pid,
                start_ticks,
                spec,
                log_path,
            };
            save_runtime_record(&record)?;
            Ok(record)
        })();
        let record = match setup {
            Ok(record) => record,
            Err(error) => {
                let _ = killpg(Pid::from_raw(pid as i32), Signal::SIGKILL);
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        };

        self.child = Some(child);
        self.record = Some(record);
        self.started_at = Some(Instant::now());
        self.ready = false;
        self.stopping_since = None;
        self.last_error = None;
        Ok(())
    }

    pub fn stop(&mut self) -> Result<()> {
        let Some(record) = &self.record else {
            return Ok(());
        };
        killpg(Pid::from_raw(record.pid as i32), Signal::SIGTERM)
            .context("failed to stop WayVibes")?;
        self.stopping_since = Some(Instant::now());
        Ok(())
    }

    pub fn tick(&mut self) -> Result<()> {
        let was_stopping = self.stopping_since.is_some();
        let exited = if let Some(child) = &mut self.child {
            child.try_wait()?.map(|status| status.success())
        } else if let Some(record) = &self.record {
            (process_start_ticks(record.pid) != Some(record.start_ticks)).then_some(was_stopping)
        } else {
            None
        };

        if let Some(success) = exited {
            if !was_stopping {
                self.last_error = Some(self.last_log_line().unwrap_or_else(|| {
                    if success {
                        "WayVibes exited unexpectedly".into()
                    } else {
                        "WayVibes exited before it became ready".into()
                    }
                }));
            }
            self.clear_runtime();
            return Ok(());
        }

        if self.is_running() && !self.ready {
            if self
                .read_log()
                .is_some_and(|log| log.contains("Listening for key events"))
            {
                self.ready = true;
            } else if self
                .started_at
                .is_some_and(|started| started.elapsed() > Duration::from_secs(3))
            {
                self.last_error = Some(
                    self.last_log_line()
                        .unwrap_or_else(|| "WayVibes did not report readiness".into()),
                );
                if let Some(record) = &self.record {
                    let _ = killpg(Pid::from_raw(record.pid as i32), Signal::SIGKILL);
                }
                self.stopping_since = Some(Instant::now());
            }
        }

        if self
            .stopping_since
            .is_some_and(|started| started.elapsed() > Duration::from_secs(2))
            && let Some(record) = &self.record
        {
            let _ = killpg(Pid::from_raw(record.pid as i32), Signal::SIGKILL);
        }
        Ok(())
    }

    pub fn is_running(&self) -> bool {
        self.record.is_some()
    }

    pub fn is_stopping(&self) -> bool {
        self.stopping_since.is_some()
    }

    pub fn status_label(&self) -> &'static str {
        if self.is_stopping() {
            "STOPPING"
        } else if self.is_running() && !self.ready {
            "STARTING"
        } else if self.is_running() {
            "RUNNING"
        } else if self.last_error.is_some() {
            "FAILED"
        } else {
            "STOPPED"
        }
    }

    pub fn active_spec(&self) -> Option<&LaunchSpec> {
        self.record.as_ref().map(|record| &record.spec)
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }

    pub fn log_path(&self) -> Option<&Path> {
        self.record.as_ref().map(|record| record.log_path.as_path())
    }

    fn clear_runtime(&mut self) {
        if let Some(record) = &self.record {
            remove_runtime_record_if_matches(record);
        }
        self.child = None;
        self.record = None;
        self.stopping_since = None;
        self.started_at = None;
        self.ready = false;
    }

    fn last_log_line(&self) -> Option<String> {
        self.read_log()?
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .map(str::to_owned)
    }

    fn read_log(&self) -> Option<String> {
        let path = self.record.as_ref()?.log_path.clone();
        let mut raw = String::new();
        File::open(path).ok()?.read_to_string(&mut raw).ok()?;
        Some(raw)
    }

    #[cfg(test)]
    pub fn empty() -> Self {
        Self {
            _lock: None,
            child: None,
            record: None,
            stopping_since: None,
            last_error: None,
            started_at: None,
            ready: false,
        }
    }
}

fn runtime_directory() -> PathBuf {
    env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("/tmp/wayvibes-tui-{}", Uid::current())))
        .join("wayvibes-tui")
}

fn runtime_record_path() -> PathBuf {
    runtime_directory().join("process.json")
}

fn ensure_runtime_directory() -> Result<PathBuf> {
    let directory = runtime_directory();
    fs::create_dir_all(&directory)?;
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700))?;
    Ok(directory)
}

fn save_runtime_record(record: &RuntimeRecord) -> Result<()> {
    ensure_runtime_directory()?;
    let path = runtime_record_path();
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, serde_json::to_vec_pretty(record)?)?;
    fs::rename(temporary, path)?;
    Ok(())
}

fn remove_runtime_record_if_matches(record: &RuntimeRecord) {
    let path = runtime_record_path();
    let is_owned = fs::read(&path)
        .ok()
        .and_then(|raw| serde_json::from_slice::<RuntimeRecord>(&raw).ok())
        .as_ref()
        == Some(record);
    if is_owned {
        let _ = fs::remove_file(path);
    }
}

fn process_start_ticks(pid: u32) -> Option<u64> {
    let raw = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let fields = raw
        .rsplit_once(") ")?
        .1
        .split_whitespace()
        .collect::<Vec<_>>();
    fields.get(19)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_current_process_identity() {
        assert!(process_start_ticks(std::process::id()).is_some());
    }
}
