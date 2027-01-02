use crate::components::bound_rows::FIELD_WIDTH;
use crate::components::choice_width::fit_to_widest_choice;
use crate::components::custom_flags::{FlagsFor, custom_flags_group};
use crate::components::fast_flag_allowlist::{
    ALLOWLIST, ALLOWLIST_SOURCE, AllowlistedFlag, FlagCategory, FlagKind,
};
use crate::i18n::tr;
use crate::state::{AppState, Choice, FastFlagValue};
use adw::prelude::*;
use gtk::glib;

const INVALID_NUMBER_STYLE: &str = "error";

#[derive(Clone, Copy, PartialEq, Eq)]
enum ToggleSetting {
    Default,
    On,
    Off,
}

impl Choice for ToggleSetting {
    const ALL: &'static [Self] = &[Self::Default, Self::On, Self::Off];

    fn label(self) -> &'static str {
        match self {
            Self::Default => tr!("Default"),
            Self::On => tr!("On"),
            Self::Off => tr!("Off"),
        }
    }
}

impl ToggleSetting {
    fn of(value: Option<FastFlagValue>) -> Self {
        match value {
            Some(FastFlagValue::Toggle(true)) => Self::On,
            Some(FastFlagValue::Toggle(false)) => Self::Off,
            _ => Self::Default,
        }
    }

    fn value(self) -> Option<FastFlagValue> {
        match self {
            Self::Default => None,
            Self::On => Some(FastFlagValue::Toggle(true)),
            Self::Off => Some(FastFlagValue::Toggle(false)),
        }
    }
}

pub fn fast_flags_groups(state: &AppState) -> Vec<adw::PreferencesGroup> {
    let allowlist_link = gtk::LinkButton::builder()
        .uri(ALLOWLIST_SOURCE)
        .label(tr!("View the allowlist"))
        .valign(gtk::Align::Center)
        .build();

    let about_group = adw::PreferencesGroup::builder()
        .title("FastFlags")
        .description(tr!(
            "Hidden switches of Roblox. It only follows the ones it allows."
        ))
        .header_suffix(&allowlist_link)
        .build();

    let mut groups = vec![about_group];
    groups.extend(
        ALLOWLIST
            .iter()
            .map(|category| category_group(state, category)),
    );
    groups.push(custom_flags_group(state, FlagsFor::Player));
    groups
}

fn category_group(state: &AppState, category: &FlagCategory) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(crate::i18n::translate(category.title))
        .build();

    for flag in category.flags {
        match flag.kind {
            FlagKind::Toggle => group.add(&toggle_row(state, flag)),
            FlagKind::Number => group.add(&number_row(state, flag)),
        }
    }

    group
}

fn toggle_row(state: &AppState, flag: &'static AllowlistedFlag) -> adw::ComboRow {
    let current_setting = ToggleSetting::of(state.fast_flags().get(flag.name));

    let row = adw::ComboRow::builder()
        .title(crate::i18n::translate(flag.title))
        .subtitle(flag.name)
        .model(&gtk::StringList::new(&ToggleSetting::labels()))
        .selected(current_setting.position())
        .build();
    fit_to_widest_choice(&row);

    row.connect_selected_notify(glib::clone!(
        #[strong]
        state,
        move |row| {
            let setting =
                ToggleSetting::at_position(row.selected()).unwrap_or(ToggleSetting::Default);
            set_flag(&state, flag.name, setting.value());
        }
    ));
    state.connect_notify_local(
        Some("fast-flags"),
        glib::clone!(
            #[weak]
            row,
            move |state, _| {
                let setting = ToggleSetting::of(state.fast_flags().get(flag.name));
                if row.selected() != setting.position() {
                    row.set_selected(setting.position());
                }
            }
        ),
    );

    row
}

fn number_row(state: &AppState, flag: &'static AllowlistedFlag) -> adw::ActionRow {
    let current_number = match state.fast_flags().get(flag.name) {
        Some(FastFlagValue::Number(number)) => number.to_string(),
        _ => String::new(),
    };

    let entry = gtk::Entry::builder()
        .text(current_number)
        .placeholder_text(tr!("Default"))
        .input_purpose(gtk::InputPurpose::Number)
        .width_chars(1)
        .max_width_chars(1)
        .width_request(FIELD_WIDTH)
        .valign(gtk::Align::Center)
        .build();

    let row = adw::ActionRow::builder()
        .title(crate::i18n::translate(flag.title))
        .subtitle(flag.name)
        .activatable_widget(&entry)
        .build();
    row.add_suffix(&entry);

    entry.connect_changed(glib::clone!(
        #[strong]
        state,
        move |entry| {
            let text = entry.text();
            let text = text.trim();
            if text.is_empty() {
                show_number_is_valid(entry, true);
                set_flag(&state, flag.name, None);
            } else if let Ok(number) = text.parse() {
                show_number_is_valid(entry, true);
                set_flag(&state, flag.name, Some(FastFlagValue::Number(number)));
            } else {
                show_number_is_valid(entry, false);
            }
        }
    ));
    state.connect_notify_local(
        Some("fast-flags"),
        glib::clone!(
            #[weak]
            entry,
            move |state, _| show_number_from_state(&entry, flag, state)
        ),
    );

    row
}

fn show_number_from_state(entry: &gtk::Entry, flag: &AllowlistedFlag, state: &AppState) {
    let typed = entry.text();
    let typed = typed.trim();
    let typed_number = typed.parse::<i64>().ok();
    if !typed.is_empty() && typed_number.is_none() {
        return;
    }

    let saved_number = match state.fast_flags().get(flag.name) {
        Some(FastFlagValue::Number(number)) => Some(number),
        _ => None,
    };
    if typed_number != saved_number {
        entry.set_text(
            &saved_number
                .map(|number| number.to_string())
                .unwrap_or_default(),
        );
    }
}

fn show_number_is_valid(entry: &gtk::Entry, is_valid: bool) {
    if is_valid {
        entry.remove_css_class(INVALID_NUMBER_STYLE);
        entry.set_tooltip_text(None);
    } else {
        entry.add_css_class(INVALID_NUMBER_STYLE);
        entry.set_tooltip_text(Some(tr!(
            "Enter a whole number, or leave it empty for the default"
        )));
    }
}

fn set_flag(state: &AppState, name: &str, value: Option<FastFlagValue>) {
    state.set_fast_flags(state.fast_flags().with(name, value));
}
