use super::icons::Rgb;
use crate::components::imported_theme::parse_color;
use crate::state::{AppState, CursorStyle, DeathSound, FontStyle};
use std::path::PathBuf;

pub struct ModSettings {
    pub death_sound: DeathSound,
    pub custom_death_sound: PathBuf,
    pub old_character_sounds: bool,
    pub cursor_style: CursorStyle,
    pub custom_cursor: PathBuf,
    pub font_style: FontStyle,
    pub custom_font: PathBuf,
    pub icon_color: Option<Rgb>,
    pub quadra_logo: bool,
    pub custom_mods: bool,
}

impl ModSettings {
    pub fn of(state: &AppState) -> Self {
        Self {
            death_sound: state.death_sound(),
            custom_death_sound: state.custom_death_sound().into(),
            old_character_sounds: state.old_character_sounds(),
            cursor_style: state.cursor_style(),
            custom_cursor: state.custom_cursor().into(),
            font_style: state.font_style(),
            custom_font: state.custom_font().into(),
            icon_color: parse_color(&state.icon_color()).map(|color| {
                let [red, green, blue, _] = color.into_rgba8();
                [red, green, blue]
            }),
            quadra_logo: state.quadra_logo_in_roblox(),
            custom_mods: state.custom_mods(),
        }
    }
}
