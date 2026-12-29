use super::FlagsFor;
use crate::components::ignored_flag_icon::{ignored_flag_icon, show_if_ignored};
use crate::i18n::tr;
use crate::pages::settings::fast_flag_allowlist::is_listed;
use crate::state::{AppState, FastFlagValue, FastFlags};
use crate::utils::scroll_into_view_once_shown;
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::rc::Rc;

pub type FlagRows = Rc<RefCell<Vec<adw::EntryRow>>>;

pub fn show_custom_flags(
    group: &adw::PreferencesGroup,
    rows: &FlagRows,
    state: &AppState,
    flags_for: FlagsFor,
) {
    for row in rows.borrow_mut().drain(..) {
        group.remove(&row);
    }
    for (name, value) in &flags_for.flags(state).0 {
        if !is_shown_elsewhere(name, flags_for) {
            let text = format!("{name}={}", value.as_text());
            add_row(group, rows, state, flags_for, &text);
        }
    }
}

pub fn add_flag(
    group: &adw::PreferencesGroup,
    rows: &FlagRows,
    state: &AppState,
    flags_for: FlagsFor,
) {
    let row = add_row(group, rows, state, flags_for, "");
    scroll_into_view_once_shown(&row);
    row.grab_focus();
}

fn add_row(
    group: &adw::PreferencesGroup,
    rows: &FlagRows,
    state: &AppState,
    flags_for: FlagsFor,
    text: &str,
) -> adw::EntryRow {
    let ignored_icon = ignored_flag_icon();
    let remove_button = gtk::Button::builder()
        .icon_name("user-trash-symbolic")
        .tooltip_text(tr!("Remove this flag"))
        .css_classes(["flat"])
        .valign(gtk::Align::Center)
        .build();

    let row = adw::EntryRow::builder()
        .title("NAME=value")
        .text(text)
        .build();
    row.add_prefix(&ignored_icon);
    row.add_suffix(&remove_button);
    group.add(&row);
    rows.borrow_mut().push(row.clone());
    show_ignored_if_allowlisted(&ignored_icon, flag_of(text).0, flags_for);

    row.connect_changed(glib::clone!(
        #[strong]
        state,
        #[strong]
        rows,
        move |row| {
            show_ignored_if_allowlisted(&ignored_icon, flag_of(&row.text()).0, flags_for);
            save_flags(&state, &rows, flags_for);
        }
    ));
    remove_button.connect_clicked(glib::clone!(
        #[weak]
        group,
        #[weak]
        row,
        #[strong]
        state,
        #[strong]
        rows,
        move |_| {
            rows.borrow_mut().retain(|other| *other != row);
            group.remove(&row);
            save_flags(&state, &rows, flags_for);
        }
    ));

    row
}

fn save_flags(state: &AppState, rows: &FlagRows, flags_for: FlagsFor) {
    let mut flags: std::collections::BTreeMap<String, FastFlagValue> = flags_for
        .flags(state)
        .0
        .into_iter()
        .filter(|(name, _)| is_shown_elsewhere(name, flags_for))
        .collect();

    for row in rows.borrow().iter() {
        let text = row.text();
        let (name, value) = flag_of(&text);
        if !name.is_empty() && !is_shown_elsewhere(name, flags_for) {
            flags.insert(name.to_owned(), FastFlagValue::parse(value));
        }
    }
    flags_for.set_flags(state, FastFlags(flags));
}

fn is_shown_elsewhere(name: &str, flags_for: FlagsFor) -> bool {
    flags_for.follows_allowlist() && is_listed(name)
}

fn show_ignored_if_allowlisted(icon: &gtk::Image, name: &str, flags_for: FlagsFor) {
    if flags_for.follows_allowlist() {
        show_if_ignored(icon, name);
    }
}

fn flag_of(text: &str) -> (&str, &str) {
    let (name, value) = text.split_once('=').unwrap_or((text, ""));
    (name.trim(), value)
}
