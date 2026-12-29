use crate::components::file_row::{Pick, file_row};
use crate::i18n::tr;
use crate::pages::settings::bound_rows::{choice_row, show_when};
use crate::state::{AppState, FontStyle};
use adw::prelude::*;

pub fn typography_group(state: &AppState) -> adw::PreferencesGroup {
    let style_row = choice_row::<FontStyle>(state, "font-style", tr!("Font"));
    style_row.set_subtitle(tr!("Replaces the text font inside the game"));

    let custom_row = file_row(
        state,
        "custom-font",
        tr!("Custom font"),
        &[Pick::File(&["ttf", "otf"])],
    );
    show_when(&custom_row, state, "font-style", |style: FontStyle| {
        style == FontStyle::Custom
    });

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Typography"))
        .build();
    group.add(&style_row);
    group.add(&custom_row);
    group
}
