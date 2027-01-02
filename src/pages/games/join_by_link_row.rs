use super::place_link::place_id_in;
use crate::backend;
use crate::components::buttons::text_button;
use crate::components::field_row::FieldRow;
use crate::components::play_action::{PROPERTIES_THAT_DECIDE_PLAY_ACTION, can_join};
use crate::i18n::tr;
use crate::state::{AppState, NextGame};
use adw::prelude::*;
use gtk::glib;

const INVALID_INPUT_STYLE: &str = "error";

pub fn join_by_link_row(state: &AppState) -> adw::PreferencesRow {
    let field = FieldRow::new("", tr!("Paste a game's link or ID"));
    field.entry.remove_css_class("monospace");
    let join = text_button(tr!("Join"));
    field.add_suffix(&join);

    let start = glib::clone!(
        #[strong]
        state,
        #[weak(rename_to = entry)]
        field.entry,
        move || match place_id_in(&entry.text()) {
            Some(place_id) => {
                entry.set_text("");
                backend::play_game(&state, NextGame::any_server(place_id));
            }
            None => {
                entry.add_css_class(INVALID_INPUT_STYLE);
                entry.set_tooltip_text(Some(tr!("That isn't a roblox.com game link or ID")));
            }
        }
    );
    join.connect_clicked(glib::clone!(
        #[strong]
        start,
        move |_| start()
    ));
    field.entry.connect_activate(move |_| start());

    let show_whether_joinable = glib::clone!(
        #[weak(rename_to = entry)]
        field.entry,
        #[weak]
        join,
        move |state: &AppState| {
            let can_join = can_join(state);
            entry.set_sensitive(can_join);
            join.set_sensitive(can_join && !entry.text().trim().is_empty());
        }
    );
    field.entry.connect_changed(glib::clone!(
        #[strong]
        state,
        #[strong]
        show_whether_joinable,
        move |entry| {
            entry.remove_css_class(INVALID_INPUT_STYLE);
            entry.set_tooltip_text(None);
            show_whether_joinable(&state);
        }
    ));
    state.follow_properties(&PROPERTIES_THAT_DECIDE_PLAY_ACTION, show_whether_joinable);

    field.row
}
