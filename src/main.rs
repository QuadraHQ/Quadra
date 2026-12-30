mod backend;
mod command_line;
mod components;
mod i18n;
mod pages;
mod quadra;
mod state;
mod tui;
mod utils;

use adw::{Application, prelude::*};
use components::icon::register_bundled_icons;
use components::look_provider::follow_look;
use gtk::{gio, glib};
use quadra::Quadra;
use state::AppState;
use std::cell::OnceCell;
use std::rc::Rc;

const APP_ID: &str = "org.quadrahq.Quadra";

fn main() -> glib::ExitCode {
    if let Some(exit_code) = command_line::run_without_window_if_requested() {
        return exit_code;
    }

    prefer_gl_renderer_for_animations();

    let app = Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();
    command_line::add_options(&app);
    let quadra: Rc<OnceCell<Rc<Quadra>>> = Rc::default();

    app.connect_startup(glib::clone!(
        #[strong]
        quadra,
        move |app| {
            let state = AppState::load();
            backend::initialize(&state);
            follow_theme(&state);
            app.connect_shutdown(glib::clone!(
                #[strong]
                state,
                move |_| state.save_pending_changes()
            ));
            quadra.get_or_init(|| Quadra::start(app, &state));
        }
    ));

    app.connect_command_line(glib::clone!(
        #[strong]
        quadra,
        move |_, command_line| {
            if let Some(quadra) = quadra.get() {
                match command_line::launch_requested_by(command_line) {
                    Some(request) => quadra.launch_directly(request),
                    None => quadra.activate(),
                }
            }
            glib::ExitCode::SUCCESS
        }
    ));

    app.connect_activate(move |_| {
        if let Some(quadra) = quadra.get() {
            quadra.activate();
        }
    });

    app.run()
}

/// GTK's default renderer imports a GL area's pixels slowly on some drivers
/// (about 15% of a core for a background animation here, against 4% with the
/// `gl` renderer). So when animations are saved as on, ask for `gl`, unless
/// the user already chose a renderer. Takes effect from the next start.
fn prefer_gl_renderer_for_animations() {
    if std::env::var_os("GSK_RENDERER").is_none() && state::animated_backgrounds_saved_on() {
        // SAFETY: this runs first thing in main(), before any thread exists.
        unsafe { std::env::set_var("GSK_RENDERER", "gl") };
    }
}

fn follow_theme(state: &AppState) {
    utils::register_bundled_fonts();

    let display = gtk::gdk::Display::default().unwrap();
    gtk::Settings::for_display(&display).set_gtk_icon_theme_name(Some("Adwaita"));
    register_bundled_icons(&display);
    follow_look(&display, state);
}
