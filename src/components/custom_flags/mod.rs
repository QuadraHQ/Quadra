mod flag_rows;
mod transfer;

use crate::components::buttons::{ADD_ICON, icon_button, text_button};
use crate::i18n::tr;
use crate::state::{AppState, FastFlags};
use adw::prelude::*;
use flag_rows::{FlagRows, add_flag, show_custom_flags};
use glib::clone;
use gtk::glib;

#[derive(Clone, Copy)]
pub enum FlagsFor {
    Player,
    Studio,
}

impl FlagsFor {
    fn property(self) -> &'static str {
        match self {
            Self::Player => "fast-flags",
            Self::Studio => "studio-fast-flags",
        }
    }

    pub fn flags(self, state: &AppState) -> FastFlags {
        state.property(self.property())
    }

    pub fn set_flags(self, state: &AppState, flags: FastFlags) {
        state.set_property(self.property(), flags);
    }

    pub fn follows_allowlist(self) -> bool {
        matches!(self, Self::Player)
    }

    fn description(self) -> &'static str {
        match self {
            Self::Player => {
                tr!("Any other flag, written as NAME=value.")
            }
            Self::Studio => tr!("FastFlags for Roblox Studio, written as NAME=value."),
        }
    }
}

pub fn custom_flags_group(state: &AppState, flags_for: FlagsFor) -> adw::PreferencesGroup {
    let add_button = icon_button(ADD_ICON, tr!("Add a flag"));
    let import_button = labelled_button(tr!("Import"), tr!("Import flags from JSON"));
    let export_button = labelled_button(tr!("Export"), tr!("Export flags as JSON"));

    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    buttons.append(&add_button);
    buttons.append(&import_button);
    buttons.append(&export_button);

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Custom flags"))
        .description(flags_for.description())
        .header_suffix(&buttons)
        .build();

    let rows = FlagRows::default();
    show_custom_flags(&group, &rows, state, flags_for);

    add_button.connect_clicked(clone!(
        #[weak]
        group,
        #[strong]
        rows,
        #[strong]
        state,
        move |_| add_flag(&group, &rows, &state, flags_for)
    ));
    import_button.connect_clicked(clone!(
        #[weak]
        group,
        #[strong]
        rows,
        #[strong]
        state,
        move |button| {
            let (group, rows) = (group.clone(), rows.clone());
            transfer::show_import(button, &state, flags_for, move |state| {
                show_custom_flags(&group, &rows, state, flags_for)
            });
        }
    ));
    export_button.connect_clicked(clone!(
        #[strong]
        state,
        move |button| transfer::show_export(button, &state, flags_for)
    ));

    group
}

fn labelled_button(label: &str, tooltip: &str) -> gtk::Button {
    let button = text_button(label);
    button.set_tooltip_text(Some(tooltip));
    button
}
