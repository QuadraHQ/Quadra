use crate::backend;
use crate::state::{AppState, Interface};
use adw::prelude::*;
use gtk::glib;

const CANCEL_RESPONSE: &str = "cancel";
const SWITCH_RESPONSE: &str = "switch";
const FLATPAK_EXPLANATION: &str =
    "Not available in the Flatpak, which can't manage Quadra's shortcut";

pub fn interface_row(state: &AppState) -> adw::ActionRow {
    let button = gtk::Button::builder().valign(gtk::Align::Center).build();
    let row = adw::ActionRow::builder().build();
    row.add_suffix(&button);

    button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| match state.interface() {
            Interface::Graphical => confirm_terminal_interface(button, &state),
            Interface::Terminal => backend::set_interface(&state, Interface::Graphical),
        }
    ));

    state.follow_properties(
        &["interface"],
        glib::clone!(
            #[weak]
            row,
            #[weak]
            button,
            move |state| show_interface(&row, &button, state)
        ),
    );

    row
}

fn show_interface(row: &adw::ActionRow, button: &gtk::Button, state: &AppState) {
    let (title, subtitle, label) = match state.interface() {
        Interface::Graphical => (
            "Use TUI launcher",
            "Your Quadra shortcut opens the terminal interface instead of this window",
            "Switch",
        ),
        Interface::Terminal => (
            "Use the graphical interface",
            "Your Quadra shortcut opens the terminal interface. Switch back to open this window again",
            "Switch back",
        ),
    };
    row.set_title(title);
    button.set_label(label);

    let can_change = backend::interface_can_be_changed();
    row.set_subtitle(if can_change {
        subtitle
    } else {
        FLATPAK_EXPLANATION
    });
    button.set_sensitive(can_change);
}

fn confirm_terminal_interface(button: &gtk::Button, state: &AppState) {
    let dialog = adw::AlertDialog::builder()
        .heading("Use the TUI launcher?")
        .body(
            "Your Quadra shortcut will open the terminal interface instead of this window. \
             Running quadra without options still opens this window, and you can switch back \
             from the terminal interface's settings.",
        )
        .build();
    dialog.add_response(CANCEL_RESPONSE, "Cancel");
    dialog.add_response(SWITCH_RESPONSE, "Switch");
    dialog.set_response_appearance(SWITCH_RESPONSE, adw::ResponseAppearance::Suggested);
    dialog.set_close_response(CANCEL_RESPONSE);

    dialog.connect_response(
        Some(SWITCH_RESPONSE),
        glib::clone!(
            #[strong]
            state,
            move |_, _| switch_to_terminal(&state)
        ),
    );
    dialog.present(Some(button));
}

fn switch_to_terminal(state: &AppState) {
    backend::set_interface(state, Interface::Terminal);
    if state.interface() != Interface::Terminal {
        return;
    }
    if let Err(error) = backend::open_quadra_shortcut(state) {
        state.report_error(&format!("Couldn't open the terminal interface: {error:#}"));
        return;
    }
    let roblox_would_close_too = state.running();
    if !roblox_would_close_too && let Some(app) = gtk::gio::Application::default() {
        app.quit();
    }
}
