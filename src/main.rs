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
use gtk::{gio, glib};
use quadra::Quadra;
use state::{AppState, Theme};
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
            quadra_overlay::initialize(app);
            let overlay_quadra = quadra.clone();
            quadra_overlay::set_join_handler(move |uri| {
                if let Some(quadra) = overlay_quadra.get() {
                    quadra.join_link(uri);
                }
            });
            app.connect_shutdown(glib::clone!(
                #[strong]
                state,
                move |_| {
                    quadra_overlay::shutdown();
                    state.save_pending_changes();
                }
            ));
            quadra.get_or_init(|| Quadra::start(app, &state));
        }
    ));

    app.connect_command_line(glib::clone!(
        #[strong]
        quadra,
        move |_, command_line| {
            if command_line::overlay_preview_requested_by(command_line) {
                if let Err(error) = quadra_overlay::preview() {
                    eprintln!("Couldn't show the overlay preview: {error}");
                }
                return glib::ExitCode::SUCCESS;
            }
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

    let theme = gtk::CssProvider::new();
    gtk::style_context_add_provider_for_display(
        &display,
        &theme,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let header = gtk::CssProvider::new();
    header.load_from_string(
        ".app-header { padding-left: 0px; }
         .app-header .app-icon { margin-left: 8px; }
         .picture-scrim { background-color: alpha(@window_bg_color, 0.55); }
         .has-background-picture headerbar { background-color: alpha(@headerbar_bg_color, 0.65); }",
    );
    gtk::style_context_add_provider_for_display(
        &display,
        &header,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let user = gtk::CssProvider::new();
    gtk::style_context_add_provider_for_display(&display, &user, gtk::STYLE_PROVIDER_PRIORITY_USER);
    let original_dpi = match gtk::Settings::for_display(&display).gtk_xft_dpi() {
        dpi if dpi > 0 => dpi,
        _ => 96 * 1024,
    };

    state.follow_properties(
        &["theme", "imported-theme", "imported-themes"],
        move |state| apply_theme(&theme, state),
    );
    state.follow_properties(&["ui-font"], move |state| {
        apply_font(&user, &state.ui_font())
    });
    state.follow_properties(&["text-size"], move |state| {
        apply_text_size(&display, original_dpi, state.text_size())
    });
}

fn apply_theme(provider: &gtk::CssProvider, state: &AppState) {
    let (color_scheme, stylesheet) = match state.theme() {
        Theme::Grid => (
            adw::ColorScheme::ForceDark,
            include_str!("styles/grid.css").to_owned(),
        ),
        Theme::Monochrome => (
            adw::ColorScheme::ForceDark,
            include_str!("styles/monochrome.css").to_owned(),
        ),
        Theme::Imported => match backend::themes::find(&state.imported_theme())
            .or_else(|| backend::themes::find(state::DEFAULT_THEME_NAME))
        {
            Some(theme) => (
                if theme.dark {
                    adw::ColorScheme::ForceDark
                } else {
                    adw::ColorScheme::ForceLight
                },
                theme.css,
            ),
            None => (adw::ColorScheme::Default, String::new()),
        },
        Theme::Adwaita => (adw::ColorScheme::Default, String::new()),
    };
    adw::StyleManager::default().set_color_scheme(color_scheme);
    provider.load_from_string(&stylesheet);
}

fn apply_font(provider: &gtk::CssProvider, family: &str) {
    let is_plain = family
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'));
    if family.is_empty() || !is_plain {
        provider.load_from_string("");
        return;
    }
    provider.load_from_string(&format!(
        "window, popover, tooltip {{ font-family: \"{family}\", sans-serif; }}"
    ));
}

fn apply_text_size(display: &gtk::gdk::Display, original_dpi: i32, percent: u32) {
    let dpi = (f64::from(original_dpi) * f64::from(percent) / 100.0).round() as i32;
    gtk::Settings::for_display(display).set_gtk_xft_dpi(dpi);
}
