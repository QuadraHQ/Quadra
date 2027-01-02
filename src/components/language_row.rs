use super::choice_width::fit_to_widest_choice;
use crate::i18n::{languages, tr};
use crate::state::{AppState, SYSTEM_LANGUAGE};
use adw::prelude::*;

pub fn language_row(state: &AppState) -> adw::ComboRow {
    let (codes, names): (Vec<&str>, Vec<&str>) =
        std::iter::once((SYSTEM_LANGUAGE, tr!("Same as your system")))
            .chain(
                languages()
                    .into_iter()
                    .map(|language| (language.code, language.name)),
            )
            .unzip();
    let position_of = {
        let codes = codes.clone();
        move |chosen: &str| codes.iter().position(|code| *code == chosen).unwrap_or(0) as u32
    };
    let row = adw::ComboRow::builder()
        .title(tr!("Language"))
        .model(&gtk::StringList::new(&names))
        .build();
    fit_to_widest_choice(&row);

    state
        .bind_property("language", &row, "selected")
        .transform_to(move |_, chosen: String| Some(position_of(&chosen)))
        .transform_from(move |_, position: u32| {
            codes.get(position as usize).map(|code| (*code).to_owned())
        })
        .bidirectional()
        .sync_create()
        .build();
    row
}
