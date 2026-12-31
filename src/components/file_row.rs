use super::icon::Symbol;
use super::preferences::{PreferenceRow, icon_button, preference_row, push_button};
use super::style::{Emphasis, Look};
use crate::quadra::{Message, act};
use crate::state::AppState;
use crate::utils::path_for_display;
use std::path::Path;

const NOTHING_CHOSEN: &str = "Nothing chosen";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    File(&'static [&'static str]),
    Folder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChosenPath {
    DeathSound,
    Cursor,
    Font,
    BackgroundPicture,
    DlssDirectory,
    Dlss5Directory,
    MaterialsDirectory,
    PhotoDirectory,
}

impl ChosenPath {
    pub fn get(self, state: &AppState) -> String {
        match self {
            Self::DeathSound => state.custom_death_sound(),
            Self::Cursor => state.custom_cursor(),
            Self::Font => state.custom_font(),
            Self::BackgroundPicture => state.background_picture(),
            Self::DlssDirectory => state.dlss_directory(),
            Self::Dlss5Directory => state.dlss5_directory(),
            Self::MaterialsDirectory => state.materials_directory(),
            Self::PhotoDirectory => state.photo_directory(),
        }
    }

    pub fn set(self, state: &AppState, path: impl Into<String>) {
        match self {
            Self::DeathSound => state.set_custom_death_sound(path),
            Self::Cursor => state.set_custom_cursor(path),
            Self::Font => state.set_custom_font(path),
            Self::BackgroundPicture => state.set_background_picture(path),
            Self::DlssDirectory => state.set_dlss_directory(path),
            Self::Dlss5Directory => state.set_dlss5_directory(path),
            Self::MaterialsDirectory => state.set_materials_directory(path),
            Self::PhotoDirectory => state.set_photo_directory(path),
        }
    }
}

pub fn file_row<'a>(
    state: &AppState,
    look: Look,
    chosen_path: ChosenPath,
    title: &'a str,
    picks: &'static [Pick],
) -> PreferenceRow<'a> {
    let path = chosen_path.get(state);
    let mut row = preference_row(look, title).subtitle(shown(&path));

    if !path.is_empty() {
        row = row.suffix(icon_button(
            look,
            Symbol::Clear,
            "Clear",
            Some(act(move |state| chosen_path.set(state, ""))),
        ));
    }
    for &pick in picks {
        let label = match pick {
            Pick::Folder if picks.len() > 1 => "Choose a folder…",
            Pick::File(_) | Pick::Folder => "Choose…",
        };
        row = row.suffix(
            push_button(look, label, Emphasis::Normal)
                .on_press(Message::PickPath(chosen_path, pick)),
        );
    }

    row
}

fn shown(path: &str) -> String {
    if path.is_empty() {
        NOTHING_CHOSEN.to_owned()
    } else {
        path_for_display(Path::new(path))
    }
}
