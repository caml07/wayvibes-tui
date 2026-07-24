use std::process::Command;

use anyhow::Result;

use crate::{audio, config::Config, device, soundpack};

pub fn run() -> Result<()> {
    let (config, config_path) = Config::load()?;
    let packs = soundpack::discover(&config.general.soundpacks_dir);
    let valid_packs = packs.iter().filter(|pack| pack.is_valid()).count();
    let (devices, inaccessible) = device::discover();
    let (selected_device, device_ready) = device::selected_status(&devices);
    let sinks = audio::discover_sinks();

    println!(
        "wayvibes-tui {} compatibility report",
        env!("CARGO_PKG_VERSION")
    );
    println!("platform: {}", std::env::consts::OS);
    println!("config: {}", config_path.display());
    println!("soundpacks: {valid_packs}/{} valid", packs.len());
    println!(
        "soundpacks directory: {}",
        config.general.soundpacks_dir.display()
    );
    println!("readable keyboards: {}", devices.len());
    println!("unreadable input devices: {inaccessible}");
    println!("selected keyboard: {selected_device}");
    println!("keyboard configuration valid: {device_ready}");
    println!(
        "audio outputs discovered: {}",
        sinks.len().saturating_sub(1)
    );
    println!(
        "output override: {}",
        config
            .wayvibes
            .output_sink
            .as_deref()
            .unwrap_or("system default")
    );

    match Command::new(&config.general.wayvibes_command)
        .arg("--help")
        .output()
    {
        Ok(output) if output.status.success() => println!("wayvibes executable: OK"),
        Ok(output) => println!("wayvibes executable: FAILED ({})", output.status),
        Err(error) => println!("wayvibes executable: NOT FOUND ({error})"),
    }

    if !device_ready {
        println!(
            "action: verify /dev/input permissions and log in again after joining the input group"
        );
    }
    if sinks.len() == 1 {
        println!("action: pactl found no sinks; verify PipeWire-Pulse or PulseAudio is running");
    }
    println!(
        "note: output overrides are best-effort until WayVibes supports native output selection"
    );
    Ok(())
}
