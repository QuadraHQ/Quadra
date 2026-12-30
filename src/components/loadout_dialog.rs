use crate::backend::loadouts;
use crate::i18n::{tr, translate};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const CANCEL_RESPONSE: &str = "cancel";
const SAVE_RESPONSE: &str = "save";

pub fn ask_for_loadout_name(parent: &impl IsA<gtk::Widget>, state: &AppState) {
    let state = state.clone();
    ask_for_name(parent, tr!("Save as a new loadout"), "", move |name| {
        loadouts::save_as_new(&state, name)
    });
}

pub fn ask_for_new_loadout_name(parent: &impl IsA<gtk::Widget>, state: &AppState, old: &str) {
    let (state, old_name) = (state.clone(), old.to_owned());
    ask_for_name(parent, tr!("Rename this loadout"), old, move |name| {
        loadouts::rename(&state, &old_name, name)
    });
}

fn ask_for_name(
    parent: &impl IsA<gtk::Widget>,
    heading: &str,
    name: &str,
    save: impl Fn(&str) -> Result<(), &'static str> + 'static,
) {
    let entry = gtk::Entry::builder()
        .placeholder_text(tr!("Name"))
        .text(name)
        .activates_default(true)
        .build();
    let dialog = adw::AlertDialog::builder()
        .heading(heading)
        .extra_child(&entry)
        .default_response(SAVE_RESPONSE)
        .close_response(CANCEL_RESPONSE)
        .build();
    dialog.add_response(CANCEL_RESPONSE, tr!("Cancel"));
    dialog.add_response(SAVE_RESPONSE, tr!("Save"));
    dialog.set_response_appearance(SAVE_RESPONSE, adw::ResponseAppearance::Suggested);
    dialog.set_response_enabled(SAVE_RESPONSE, !name.trim().is_empty());
    entry.connect_changed(glib::clone!(
        #[weak]
        dialog,
        move |entry| dialog.set_response_enabled(SAVE_RESPONSE, !entry.text().trim().is_empty())
    ));
    let parent = parent.clone().upcast::<gtk::Widget>();
    dialog.connect_response(
        Some(SAVE_RESPONSE),
        glib::clone!(
            #[weak]
            entry,
            #[weak]
            parent,
            move |_, _| {
                if let Err(problem) = save(&entry.text()) {
                    explain_problem(&parent, translate(problem));
                }
            }
        ),
    );
    dialog.present(Some(&parent));
    entry.grab_focus();
}

fn explain_problem(parent: &gtk::Widget, problem: &str) {
    let dialog = adw::AlertDialog::builder()
        .heading(tr!("Couldn't save the loadout"))
        .body(problem)
        .close_response(CANCEL_RESPONSE)
        .build();
    dialog.add_response(CANCEL_RESPONSE, tr!("Close"));
    dialog.present(Some(parent));
}
