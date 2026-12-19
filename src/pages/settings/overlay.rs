use super::bound_rows::switch_row;
use crate::backend;
use crate::state::AppState;
use crate::utils::is_running_in_flatpak;
use adw::prelude::*;

pub fn overlay_section(state: &AppState) -> gtk::Box {
    let available = backend::overlay::available();
    let group = adw::PreferencesGroup::builder()
        .title("In-game overlay")
        .description(
            "A separate window over Roblox with servers, badges, games, history and notes. \
             On Wayland it uses layer-shell; GNOME and other desktops without layer-shell open a normal window.",
        )
        .build();

    let start = switch_row(state, "overlay-enabled", "Start with Roblox");
    start.set_subtitle("Open the overlay when a Roblox Player session starts");
    start.set_sensitive(available);
    group.add(&start);

    let open_row = adw::ActionRow::builder()
        .title("Open overlay now")
        .subtitle("Show the overlay without starting Roblox")
        .build();
    let open_button = gtk::Button::with_label("Open");
    open_button.add_css_class("flat");
    open_button.set_valign(gtk::Align::Center);
    open_button.set_sensitive(available);
    let state_for_open = state.clone();
    open_button.connect_clicked(move |_| {
        if let Err(error) = backend::overlay::open(&state_for_open) {
            state_for_open.report_error(&format!("{error:#}"));
        }
    });
    open_row.add_suffix(&open_button);
    group.add(&open_row);

    if !is_running_in_flatpak() {
        let shortcut_row = adw::ActionRow::builder()
            .title("KWin shortcut")
            .subtitle(
                "Install and enable the script, then set the key in System Settings → Shortcuts",
            )
            .build();
        let install_button = gtk::Button::with_label("Install");
        install_button.add_css_class("flat");
        install_button.set_valign(gtk::Align::Center);
        install_button.set_sensitive(available);
        let state_for_install = state.clone();
        let row_for_install = shortcut_row.clone();
        install_button.connect_clicked(move |_| {
            let row = row_for_install.clone();
            backend::overlay::install_kwin_script(&state_for_install, move || {
                row.set_subtitle("Installed. Set the key in System Settings → Shortcuts → KWin.");
            });
        });
        shortcut_row.add_suffix(&install_button);
        group.add(&shortcut_row);
    }

    if !available {
        let missing_row = adw::ActionRow::builder()
            .title("Overlay executable not found")
            .subtitle("Install Quadra with the overlay, or build quadra-overlay next to Quadra")
            .build();
        group.add(&missing_row);
    }

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&group);
    section
}
