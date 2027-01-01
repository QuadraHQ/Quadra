use super::explained;
use crate::components::language_row::language_row;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;

pub fn language(state: &AppState) -> gtk::Box {
    let group = adw::PreferencesGroup::new();
    group.add(&language_row(state));
    let content = explained(
        tr!("Choose your language"),
        tr!(
            "Anything that isn't translated yet is shown in English. You can change this later in Settings."
        ),
    );
    content.append(&group);
    content
}
