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
            if let Some(edition) = RobloxEdition::at_position(choice.selected()) {
                state.use_roblox_edition(edition);
            }
        }
    ));
    choice
}
