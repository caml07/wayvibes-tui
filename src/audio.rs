use std::{
    io::Read,
    process::{Command, Stdio},
    time::Duration,
};

use wait_timeout::ChildExt;

#[derive(Debug, Clone)]
pub struct OutputSink {
    pub name: Option<String>,
    pub description: String,
    pub is_default: bool,
}

pub fn discover_sinks() -> Vec<OutputSink> {
    let default = command_output(["get-default-sink"]);
    let mut sinks = vec![OutputSink {
        name: None,
        description: "System default".into(),
        is_default: true,
    }];

    let Some(raw) = command_output(["list", "short", "sinks"]) else {
        return sinks;
    };

    for line in raw.lines() {
        let mut columns = line.split_whitespace();
        let _index = columns.next();
        let Some(name) = columns.next() else {
            continue;
        };
        sinks.push(OutputSink {
            name: Some(name.to_owned()),
            description: name.to_owned(),
            is_default: default.as_deref() == Some(name),
        });
    }
    sinks
}

fn command_output<const N: usize>(arguments: [&str; N]) -> Option<String> {
    let mut child = Command::new("pactl")
        .args(arguments)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let status = match child.wait_timeout(Duration::from_secs(2)).ok()? {
        Some(status) => status,
        None => {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
    };
    if !status.success() {
        return None;
    }
    let mut raw = String::new();
    child.stdout.take()?.read_to_string(&mut raw).ok()?;
    Some(raw.trim().to_owned())
}
