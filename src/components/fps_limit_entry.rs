use super::bound_rows::FIELD_WIDTH;
use crate::backend;
use crate::i18n::tr;
use crate::pages::settings::roblox_settings::frame_rate::{INVALID_HINT, INVALID_STYLE};
use crate::state::{AppState, FpsLimit, RobloxSettings, Runtime};
use gtk::glib;
use gtk::prelude::*;
use std::rc::Rc;

pub const PROPERTIES_THAT_DECIDE_LIMIT: [&str; 3] = ["refresh-rate", "roblox-settings", "running"];

pub fn fps_limit_entry(
    state: &AppState,
    runtime: Runtime,
    show_hint: impl Fn(&str) + 'static,
) -> gtk::Entry {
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
                show(state, runtime, &entry);
                show_hint(explanation(state, runtime));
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
            show_hint(explanation(&state, runtime));
        }
    ));
    let apply_typed = glib::clone!(
        #[strong]
        state,
        #[weak]
        entry,
        move || {
            if !apply(&state, runtime, &entry) {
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
            if entry.text() != text_of(state.fps_limit(runtime)) {
                apply_typed();
            }
        }
    ));
    entry.add_controller(focus);
    entry
}

fn show(state: &AppState, runtime: Runtime, entry: &gtk::Entry) {
    let limit = state.fps_limit(runtime);
    entry.set_text(&text_of(limit));
    entry.set_placeholder_text(Some(if limit == FpsLimit::Different {
        tr!("Different")
    } else {
        tr!("Default")
    }));
    entry.set_sensitive(state.fps_limit_can_be_changed(runtime));
}

fn apply(state: &AppState, runtime: Runtime, entry: &gtk::Entry) -> bool {
    if !state.fps_limit_can_be_changed(runtime) {
        return true;
    }
    let limit = FpsLimit::from_text(&entry.text());
    if let Some(limit) = limit {
        backend::set_fps_limit(state, runtime, limit);
    }
    limit.is_some()
}

pub fn explanation(state: &AppState, runtime: Runtime) -> &'static str {
    if runtime == Runtime::Tetra {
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
    fn a_limit_for_tetra_reaches_roblox_for_macos_when_it_can() {
        for (settings, reaches_it) in [
            (RobloxSettings::NotCreated, true),
            (RobloxSettings::Unreadable(String::new()), false),
        ] {
            let state = AppState::default();
            state.set_roblox_settings(settings);
            backend::set_fps_limit(&state, Runtime::Tetra, FpsLimit::At(90));
            assert_eq!(state.fps_limit(Runtime::Tetra), FpsLimit::At(90));
            assert_eq!(state.roblox_awaits_fps_limit(), reaches_it);
        }
    }

    #[test]
    fn only_a_shared_limit_fills_the_box() {
        assert_eq!(text_of(FpsLimit::At(144)), "144");
        assert_eq!(text_of(FpsLimit::Default), "");
        assert_eq!(text_of(FpsLimit::Different), "");
    }
}
