use super::Choice;
use crate::i18n::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraDeathSound")]
#[serde(rename_all = "snake_case")]
pub enum DeathSound {
    #[default]
    Stock,
    ClassicOof,
    Custom,
}

impl Choice for DeathSound {
    const ALL: &'static [Self] = &[Self::Stock, Self::ClassicOof, Self::Custom];

    fn label(self) -> &'static str {
        match self {
            Self::Stock => tr!("Default"),
            Self::ClassicOof => tr!("Classic OOF"),
            Self::Custom => tr!("Custom file"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraCursorStyle")]
#[serde(rename_all = "snake_case")]
pub enum CursorStyle {
    #[default]
    Stock,
    Classic2006,
    Classic2013,
    PurpleCross,
    Dot,
    Modern,
    Dark,
    Neon,
    Crosshair,
    Ring,
    Custom,
}

impl Choice for CursorStyle {
    const ALL: &'static [Self] = &[
        Self::Stock,
        Self::Classic2006,
        Self::Classic2013,
        Self::PurpleCross,
        Self::Dot,
        Self::Modern,
        Self::Dark,
        Self::Neon,
        Self::Crosshair,
        Self::Ring,
        Self::Custom,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Stock => tr!("Default"),
            Self::Classic2006 => "2006",
            Self::Classic2013 => "2013",
            Self::PurpleCross => tr!("Purple cross"),
            Self::Dot => tr!("Dot"),
            Self::Modern => tr!("Modern arrow"),
            Self::Dark => tr!("Dark arrow"),
            Self::Neon => tr!("Neon arrow"),
            Self::Crosshair => tr!("Crosshair"),
            Self::Ring => tr!("Ring"),
            Self::Custom => tr!("Custom file or folder"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraFontStyle")]
#[serde(rename_all = "snake_case")]
pub enum FontStyle {
    #[default]
    Stock,
    ComicNeue,
    PressStart,
    Bangers,
    Vt323,
    PatrickHand,
    AtkinsonHyperlegible,
    Custom,
}

impl FontStyle {
    pub fn preset(self) -> Option<&'static crate::utils::PresetFont> {
        let index = match self {
            Self::Stock | Self::Custom => return None,
            Self::ComicNeue => 0,
            Self::PressStart => 1,
            Self::Bangers => 2,
            Self::Vt323 => 3,
            Self::PatrickHand => 4,
            Self::AtkinsonHyperlegible => 5,
        };
        crate::utils::PRESET_FONTS.get(index)
    }
}

impl Choice for FontStyle {
    const ALL: &'static [Self] = &[
        Self::Stock,
        Self::ComicNeue,
        Self::PressStart,
        Self::Bangers,
        Self::Vt323,
        Self::PatrickHand,
        Self::AtkinsonHyperlegible,
        Self::Custom,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Stock => tr!("Default"),
            Self::ComicNeue => "Comic Neue",
            Self::PressStart => "Press Start 2P",
            Self::Bangers => "Bangers",
            Self::Vt323 => "VT323",
            Self::PatrickHand => "Patrick Hand",
            Self::AtkinsonHyperlegible => "Atkinson Hyperlegible",
            Self::Custom => tr!("Custom file"),
        }
    }
}
