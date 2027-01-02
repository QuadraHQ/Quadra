use super::explained;
use crate::i18n::tr;
use crate::pages::theme::{adaptive_row, theme_gallery_row};
use crate::state::AppState;
use adw::prelude::*;

pub fn theme(state: &AppState) -> gtk::Box {
    let group = adw::PreferencesGroup::new();
    group.add(&adaptive_row(state));
    group.add(&theme_gallery_row(state));
    let content = explained(
        tr!("Pick a theme"),
        tr!("You can change its colours later, or import your own, on the Theme page."),
    );
    content.append(&group);
    content
}
