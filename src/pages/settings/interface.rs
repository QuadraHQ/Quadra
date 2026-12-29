use crate::backend;
use crate::components::dialog::{Alert, Response};
use crate::components::preferences::{PreferenceRow, preference_row, push_button};
use crate::components::style::{Emphasis, Look};
use crate::quadra::{Message, act};
use crate::state::{AppState, Interface};

const FLATPAK_EXPLANATION: &str =
    "Not available in the Flatpak, which can't manage Quadra's shortcut";

pub fn interface_row<'a>(state: &AppState, look: Look) -> PreferenceRow<'a> {
    let (title, subtitle, label, on_press) = match state.interface() {
        Interface::Graphical => (
            "Use Quadra in a terminal",
            "Your Quadra shortcut opens the terminal interface instead of this window",
            "Switch",
            Message::Alert(confirm_terminal_interface()),
        ),
        Interface::Terminal => (
            "Use the graphical interface",
            "Your Quadra shortcut opens the terminal interface. Switch back to open this window again",
            "Switch back",
            act(|state| backend::set_interface(state, Interface::Graphical)),
        ),
    };
    let can_change = backend::interface_can_be_changed();

    preference_row(look, title)
        .subtitle(if can_change {
            subtitle
        } else {
            FLATPAK_EXPLANATION
        })
        .suffix(
            push_button(look, label, Emphasis::Normal)
                .on_press_maybe(can_change.then_some(on_press)),
        )
        .enabled(can_change)
}

fn confirm_terminal_interface() -> Alert {
    Alert::new(
        "Use the TUI launcher?",
        "Your Quadra shortcut will open the terminal interface instead of this window. \
         Running quadra without options still opens this window, and you can switch back \
         from the terminal interface's settings.",
    )
    .with_response(Response::close("Cancel"))
    .with_response(Response::suggested("Switch", Message::SwitchToTerminal))
}
