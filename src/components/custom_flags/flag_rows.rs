use super::FlagsFor;
use crate::components::buttons::{TRASH_ICON, icon_button};
use crate::components::fast_flag_allowlist::is_listed;
use crate::components::field_row::FieldRow;
use crate::components::ignored_flag_icon::{ignored_flag_icon, show_if_ignored};
use crate::i18n::tr;
use crate::state::{AppState, FastFlagValue, FastFlags};
use crate::utils::scroll_into_view_once_shown;
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::rc::Rc;

pub type FlagRows = Rc<RefCell<Vec<FieldRow>>>;

pub fn show_custom_flags(
    group: &adw::PreferencesGroup,
    rows: &FlagRows,
    state: &AppState,
    flags_for: FlagsFor,
) {
    for row in rows.borrow_mut().drain(..) {
        group.remove(&row.row);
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
    let field = add_row(group, rows, state, flags_for, "");
    scroll_into_view_once_shown(&field.row);
    field.entry.grab_focus();
}

fn add_row(
    group: &adw::PreferencesGroup,
    rows: &FlagRows,
    state: &AppState,
    flags_for: FlagsFor,
    text: &str,
) -> FieldRow {
    let ignored_icon = ignored_flag_icon();
    let remove_button = icon_button(TRASH_ICON, tr!("Remove this flag"));

    let field = FieldRow::new(text, "NAME=value");
    field.add_prefix(&ignored_icon);
    field.add_suffix(&remove_button);
    group.add(&field.row);
    rows.borrow_mut().push(field.clone());
    show_ignored_if_allowlisted(&ignored_icon, flag_of(text).0, flags_for);

    field.entry.connect_changed(glib::clone!(
        #[strong]
        state,
        #[strong]
        rows,
        move |entry| {
            show_ignored_if_allowlisted(&ignored_icon, flag_of(&entry.text()).0, flags_for);
            save_flags(&state, &rows, flags_for);
        }
    ));
    remove_button.connect_clicked(glib::clone!(
        #[weak]
        group,
        #[weak(rename_to = row)]
        field.row,
        #[strong]
        state,
        #[strong]
        rows,
        move |_| {
            rows.borrow_mut().retain(|other| other.row != row);
            group.remove(&row);
            save_flags(&state, &rows, flags_for);
        }
    ));

    field
}

fn save_flags(state: &AppState, rows: &FlagRows, flags_for: FlagsFor) {
    let mut flags: std::collections::BTreeMap<String, FastFlagValue> = flags_for
        .flags(state)
        .0
        .into_iter()
        .filter(|(name, _)| is_shown_elsewhere(name, flags_for))
        .collect();

    for row in rows.borrow().iter() {
        let text = row.entry.text();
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
