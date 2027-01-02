use super::Choice;
use crate::i18n::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

pub const TUI_ANIMATION_SPEEDS: RangeInclusive<u32> = 25..=300;
pub const TUI_ANIMATION_SPEED_STEP: u32 = 25;
pub const DEFAULT_TUI_ANIMATION_SPEED: u32 = 100;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraTuiAccent")]
#[serde(rename_all = "snake_case")]
pub enum TuiAccent {
    #[default]
    Quadra,
    Ocean,
    Forest,
    Sunset,
    Mono,
}

impl Choice for TuiAccent {
    const ALL: &'static [Self] = &[
        Self::Quadra,
        Self::Ocean,
        Self::Forest,
        Self::Sunset,
        Self::Mono,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Quadra => "quadra",
            Self::Ocean => tr!("ocean"),
            Self::Forest => tr!("forest"),
            Self::Sunset => tr!("sunset"),
            Self::Mono => tr!("mono"),
        }
    }
}
