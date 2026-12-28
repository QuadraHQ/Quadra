mod app;
mod error_log;
mod input;
mod lists;
mod log_buffer;
mod logo;
mod palette;
mod roblox_rows;
mod rosemary_rows;
mod rows;
mod sections;
mod servers;
mod targets;
mod ui;

use crate::backend;
use crate::main_loop;
use crate::state::AppState;
use app::{App, Start};
use error_log::ErrorLog;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use std::process::ExitCode;
use std::time::{Duration, Instant};

const ANIMATED_FRAME: Duration = Duration::from_millis(33);
const IDLE_FRAME: Duration = Duration::from_millis(100);

pub fn run(arguments: &[String]) -> ExitCode {
    let start = match Start::parse(arguments) {
        Ok(start) => start,
        Err(error) => {
            eprintln!("quadra tui: {error}");
            return ExitCode::FAILURE;
        }
    };
    let error_log = ErrorLog::keep_errors_off_the_screen()
        .inspect_err(|error| eprintln!("quadra tui can't write its error log: {error}"))
        .ok();
    let state = AppState::load();
    backend::initialize_for_terminal(&state);
    let mut app = App::new(&state, start);

    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, &mut app);
    ratatui::restore();
    drop(error_log);

    state.save_pending_changes();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("quadra tui stopped: {error}");
            ExitCode::FAILURE
        }
    }
}

fn event_loop(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> std::io::Result<()> {
    let mut last_frame = Instant::now();
    while !app.should_quit() {
        main_loop::run_pending();

        let now = Instant::now();
        app.advance(now.duration_since(last_frame));
        last_frame = now;
        let log = app.log();
        let log = log.borrow();
        terminal.draw(|frame| ui::draw(frame, &app.view(log.lines())))?;

        let frame_time = if app.is_animating() {
            ANIMATED_FRAME
        } else {
            IDLE_FRAME
        };
        if event::poll(frame_time)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            app.handle_key(key);
        }
    }
    Ok(())
}
