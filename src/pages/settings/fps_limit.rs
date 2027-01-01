use super::roblox_settings::frame_rate::frame_rate_rows;
use super::rosemary_options::refresh_rate_row;
use crate::backend;
use crate::components::fps_limit_entry::fps_limit_entry;
use crate::i18n::tr;
use crate::state::{AppState, Client, Runtime};
use adw::prelude::*;
use gtk::glib;

pub fn rosemary_fps_limit_row(state: &AppState) -> adw::ExpanderRow {
    let row = adw::ExpanderRow::builder().title(tr!("FPS limit")).build();
    row.add_suffix(&fps_limit_entry(
        state,
        Runtime::Rosemary,
        glib::clone!(
            #[weak]
            row,
            move |hint| row.set_subtitle(hint)
        ),
    ));
    row.add_row(&refresh_rate_row(state, Client::Player));
    let (frame_rate_row, custom_frame_rate_row) = frame_rate_rows(state);
    row.add_row(&frame_rate_row);
    row.add_row(&custom_frame_rate_row);

    row.connect_map(glib::clone!(
        #[strong]
        state,
        move |_| backend::reload_roblox_settings(&state)
    ));
    row
}

pub fn tetra_fps_limit_row(state: &AppState) -> adw::ActionRow {
    let row = adw::ActionRow::builder().title(tr!("FPS limit")).build();
    let entry = fps_limit_entry(
        state,
        Runtime::Tetra,
        glib::clone!(
            #[weak]
            row,
            move |hint| row.set_subtitle(hint)
        ),
    );
    row.add_suffix(&entry);
    row.set_activatable_widget(Some(&entry));
    row
}
