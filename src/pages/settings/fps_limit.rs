use super::roblox_settings::frame_rate::{INVALID_HINT, INVALID_STYLE, frame_rate_rows};
use super::rosemary_options::refresh_rate_row;
use crate::backend;
use crate::components::bound_rows::FIELD_WIDTH;
use crate::i18n::tr;
use crate::state::{AppState, Client, FpsLimit, Runtime};
use adw::prelude::*;
use gtk::glib;

const PROPERTIES_THAT_DECIDE_LIMIT: [&str; 4] =
    ["refresh-rate", "roblox-settings", "running", "runtime"];

#[derive(Clone, glib::Downgrade)]
pub struct Widgets {
    row: adw::ExpanderRow,
    entry: gtk::Entry,
}

pub fn fps_limit_row(state: &AppState) -> adw::ExpanderRow {
    let entry = gtk::Entry::builder()
        .input_purpose(gtk::InputPurpose::Digits)
        .width_chars(1)
        .max_width_chars(1)
        .width_request(FIELD_WIDTH)
        .valign(gtk::Align::Center)
        .build();
    let row = adw::ExpanderRow::builder().title(tr!("FPS limit")).build();
    entry.update_property(&[gtk::accessible::Property::Label(tr!("FPS limit"))]);
    row.add_suffix(&entry);
    row.add_row(&refresh_rate_row(state, Client::Player));
    let (frame_rate_row, custom_frame_rate_row) = frame_rate_rows(state);
    row.add_row(&frame_rate_row);
    row.add_row(&custom_frame_rate_row);

    row.connect_map(glib::clone!(
        #[strong]
        state,
        move |_| backend::reload_roblox_settings(&state)
    ));
    let widgets = Widgets {
        row: row.clone(),
        entry: entry.clone(),
    };
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_LIMIT,
        glib::clone!(
            #[weak]
            widgets,
            move |state| show(state, &widgets)
        ),
    );
    entry.connect_changed(glib::clone!(
        #[strong]
        state,
        #[weak]
        widgets,
        move |entry| {
            entry.remove_css_class(INVALID_STYLE);
            widgets.row.set_subtitle(explanation(&state));
        }
    ));
    entry.connect_activate(glib::clone!(
        #[strong]
        state,
        #[weak]
        widgets,
        move |_| apply(&state, &widgets)
    ));
    let focus = gtk::EventControllerFocus::new();
    focus.connect_leave(glib::clone!(
        #[strong]
        state,
        #[weak]
        widgets,
        move |_| {
            if widgets.entry.text() != text_of(state.fps_limit()) {
                apply(&state, &widgets);
            }
        }
    ));
    entry.add_controller(focus);

    row
}

fn show(state: &AppState, widgets: &Widgets) {
    let limit = state.fps_limit();
    widgets.entry.set_text(&text_of(limit));
    widgets
        .entry
        .set_placeholder_text(Some(if limit == FpsLimit::Different {
            tr!("Different")
        } else {
            tr!("Default")
        }));
    widgets
        .entry
        .set_sensitive(state.fps_limit_can_be_changed());
    let has_separate_limits = state.runtime() == Runtime::Rosemary;
    widgets.row.set_enable_expansion(has_separate_limits);
    widgets.row.set_subtitle(explanation(state));
}

fn apply(state: &AppState, widgets: &Widgets) {
    if !state.fps_limit_can_be_changed() {
        return;
    }
    match FpsLimit::from_text(&widgets.entry.text()) {
        Some(limit) => backend::set_fps_limit(state, limit),
        None => {
            widgets.entry.add_css_class(INVALID_STYLE);
            widgets
                .row
                .set_subtitle(crate::i18n::translate(INVALID_HINT));
        }
    }
}

fn explanation(state: &AppState) -> &'static str {
    if state.runtime() == Runtime::Tetra {
        tr!("Empty follows your monitor")
    } else if state.roblox_frame_rate().is_none() {
        tr!("Play once to set Roblox and Rosemary together")
    } else if state.running() {
        tr!("Close Roblox to change this")
    } else {
        tr!("Sets Roblox and Rosemary together")
    }
}

fn text_of(limit: FpsLimit) -> String {
    match limit {
        FpsLimit::At(rate) => rate.to_string(),
        FpsLimit::Default | FpsLimit::Different => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_shared_limit_fills_the_box() {
        assert_eq!(text_of(FpsLimit::At(144)), "144");
        assert_eq!(text_of(FpsLimit::Default), "");
        assert_eq!(text_of(FpsLimit::Different), "");
    }
}
