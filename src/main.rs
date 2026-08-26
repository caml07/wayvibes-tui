mod app;
mod audio;
mod config;
mod device;
mod diagnostics;
mod key_monitor;
mod keyboard_widget;
mod process;
mod soundpack;
mod theme;
mod ui;

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use anyhow::Result;
use app::{App, NoticeLevel};
use crossterm::event::{self, Event};
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};

fn main() -> Result<()> {
    if std::env::args().any(|argument| argument == "--diagnose") {
        return diagnostics::run();
    }
    if std::env::args().any(|argument| matches!(argument.as_str(), "--help" | "-h")) {
        println!("wayvibes-tui {}", env!("CARGO_PKG_VERSION"));
        println!(
            "\nUsage: wayvibes-tui [--demo] [--diagnose]\n\n  --demo      Open in preview mode: typing only lights up the deck\n  --diagnose  Print a non-interactive compatibility report"
        );
        return Ok(());
    }

    let shutdown = Arc::new(AtomicBool::new(false));
    for signal in [SIGINT, SIGTERM, SIGHUP] {
        signal_hook::flag::register(signal, Arc::clone(&shutdown))?;
    }

    let demo = std::env::args().any(|argument| argument == "--demo");
    let mut app = App::new(demo)?;
    let mut terminal = match ratatui::try_init() {
        Ok(terminal) => terminal,
        Err(error) => {
            let _ = ratatui::try_restore();
            return Err(error.into());
        }
    };
    let result = run(&mut terminal, &mut app, shutdown);
    ratatui::try_restore()?;
    result
}

fn run(
    terminal: &mut ratatui::DefaultTerminal,
    app: &mut App,
    shutdown: Arc<AtomicBool>,
) -> Result<()> {
    while !app.should_quit {
        if shutdown.load(Ordering::Relaxed) {
            app.should_quit = true;
            continue;
        }

        app.tick()?;
        terminal.draw(|frame| ui::render(frame, app))?;

        if event::poll(Duration::from_millis(120))? {
            let event = event::read()?;
            if matches!(event, Event::Key(_) | Event::Resize(_, _))
                && let Err(error) = app.handle_event(event)
            {
                app.notify(error.to_string(), NoticeLevel::Error);
            }
        }
    }

    Ok(())
}
