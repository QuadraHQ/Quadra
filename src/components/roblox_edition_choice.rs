use super::command_dialog::show_command_dialog;
use crate::backend;
use crate::i18n::tr;
use crate::state::{AppState, Choice, RobloxEdition};
use gtk::glib;
use gtk::prelude::*;

const PROPERTIES_THAT_DECIDE_EDITION: [&str; 3] = ["runtime", "android-store", "tetra-vr"];

pub fn roblox_edition_choice(state: &AppState) -> gtk::DropDown {
    let choice = gtk::DropDown::builder()
        .model(&gtk::StringList::new(&RobloxEdition::labels()))
        .tooltip_text(tr!("Which Roblox to play"))
        .css_classes(["beside-main-action"])
        .valign(gtk::Align::Center)
        .build();
    choice.update_property(&[gtk::accessible::Property::Label(tr!(
        "Which Roblox to play"
    ))]);
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_EDITION,
        glib::clone!(
            #[weak]
            choice,
            move |state| choice.set_selected(state.roblox_edition().position())
        ),
    );
    choice.connect_selected_notify(glib::clone!(
        #[strong]
        state,
        move |choice| {
            let chosen = RobloxEdition::at_position(choice.selected())
                .filter(|&edition| edition != state.roblox_edition());
            let Some(edition) = chosen else {
                return;
            };
            state.use_roblox_edition(edition);
            if edition == RobloxEdition::Vr {
                ask_for_vr_access(choice);
            }
        }
    ));
    choice
}

fn ask_for_vr_access(choice: &gtk::DropDown) {
    if let Some(command) = backend::missing_vr_access() {
        show_command_dialog(
            choice,
            tr!("Let Quadra reach your headset"),
            tr!(
                "Quadra runs as a Flatpak, so it can't reach this computer's VR software yet. Run this in a terminal to let it find WiVRn or Monado and talk to it, then restart Quadra:"
            ),
            &command,
        );
    }
}
