use super::bound_rows::FIELD_WIDTH;
use crate::backend;
use crate::i18n::tr;
use crate::pages::settings::roblox_settings::frame_rate::{INVALID_HINT, INVALID_STYLE};
use crate::state::{AppState, FpsLimit, RobloxSettings, Runtime};
use gtk::glib;
use gtk::prelude::*;
use std::rc::Rc;

pub const PROPERTIES_THAT_DECIDE_LIMIT: [&str; 4] =
    ["refresh-rate", "roblox-settings", "running", "runtime"];

pub fn fps_limit_entry(state: &AppState, show_hint: impl Fn(&str) + 'static) -> gtk::Entry {
    let show_hint = Rc::new(show_hint);
    let entry = gtk::Entry::builder()
        .input_purpose(gtk::InputPurpose::Digits)
        .width_chars(1)
        .max_width_chars(1)
        .width_request(FIELD_WIDTH)
        .valign(gtk::Align::Center)
        .build();
    entry.update_property(&[gtk::accessible::Property::Label(tr!("FPS limit"))]);

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_LIMIT,
        glib::clone!(
            #[weak]
            entry,
            #[strong]
            show_hint,
            move |state| {
                show(state, &entry);
                show_hint(explanation(state));
            }
        ),
    );
    entry.connect_changed(glib::clone!(
        #[strong]
        state,
        #[strong]
        show_hint,
        move |entry| {
            entry.remove_css_class(INVALID_STYLE);
            show_hint(explanation(&state));
        }
    ));
    let apply_typed = glib::clone!(
        #[strong]
        state,
        #[weak]
        entry,
        move || {
            if !apply(&state, &entry) {
                entry.add_css_class(INVALID_STYLE);
                show_hint(crate::i18n::translate(INVALID_HINT));
            }
        }
    );
    entry.connect_activate(glib::clone!(
        #[strong]
        apply_typed,
        move |_| apply_typed()
    ));
    let focus = gtk::EventControllerFocus::new();
    focus.connect_leave(glib::clone!(
        #[strong]
        state,
        #[weak]
        entry,
        move |_| {
            if entry.text() != text_of(state.fps_limit()) {
                apply_typed();
            }
        }
    ));
    entry.add_controller(focus);
    entry
}

fn show(state: &AppState, entry: &gtk::Entry) {
    let limit = state.fps_limit();
    entry.set_text(&text_of(limit));
    entry.set_placeholder_text(Some(if limit == FpsLimit::Different {
        tr!("Different")
    } else {
        tr!("Default")
    }));
    entry.set_sensitive(state.fps_limit_can_be_changed());
}

fn apply(state: &AppState, entry: &gtk::Entry) -> bool {
    if !state.fps_limit_can_be_changed() {
        return true;
    }
    let limit = FpsLimit::from_text(&entry.text());
    if let Some(limit) = limit {
        backend::set_fps_limit(state, limit);
    }
    limit.is_some()
}

pub fn explanation(state: &AppState) -> &'static str {
    if state.runtime() == Runtime::Tetra {
        tr!("Empty follows your monitor")
    } else if state.running() {
        tr!("Close Roblox to change this")
    } else if state.roblox_settings() == RobloxSettings::NotCreated {
        tr!("Takes full effect after you play once")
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
