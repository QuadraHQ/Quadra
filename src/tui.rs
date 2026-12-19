mod app;
mod input;
mod lists;
mod log_buffer;
mod logo;
mod palette;
mod roblox_rows;
mod rows;
mod sections;
mod targets;
mod ui;

use crate::backend;
use crate::state::AppState;
use app::{App, Start};
use gtk::glib;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use std::time::{Duration, Instant};

const ANIMATED_FRAME: Duration = Duration::from_millis(33);
const IDLE_FRAME: Duration = Duration::from_millis(100);

pub fn run() -> glib::ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let start = match Start::parse(&arguments) {
        Ok(start) => start,
        Err(error) => {
            eprintln!("quadra tui: {error}");
            return glib::ExitCode::FAILURE;
        }
    };
    let state = AppState::load();
    backend::initialize_for_terminal(&state);
    let mut app = App::new(&state, start);

    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, &mut app);
    ratatui::restore();

    state.save_pending_changes();
    match result {
        Ok(()) => glib::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("quadra tui stopped: {error}");
            glib::ExitCode::FAILURE
        }
    }
}

fn event_loop(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> std::io::Result<()> {
    let mut last_frame = Instant::now();
    while !app.should_quit() {
        let context = glib::MainContext::default();
        while context.iteration(false) {}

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
