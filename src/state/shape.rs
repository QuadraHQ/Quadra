use super::Choice;
use crate::i18n::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraCorners")]
#[serde(rename_all = "kebab-case")]
pub enum Corners {
    #[default]
    Theme,
    Square,
    Soft,
    Round,
}

impl Choice for Corners {
    const ALL: &'static [Self] = &[Self::Theme, Self::Square, Self::Soft, Self::Round];

    fn label(self) -> &'static str {
        match self {
            Self::Theme => tr!("Theme's own"),
            Self::Square => tr!("Square"),
            Self::Soft => tr!("Soft"),
            Self::Round => tr!("Round"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraSpacing")]
#[serde(rename_all = "kebab-case")]
pub enum Spacing {
    #[default]
    Roomy,
    Compact,
}

impl Choice for Spacing {
    const ALL: &'static [Self] = &[Self::Roomy, Self::Compact];

    fn label(self) -> &'static str {
        match self {
            Self::Roomy => tr!("Roomy"),
            Self::Compact => tr!("Compact"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraDepth")]
#[serde(rename_all = "kebab-case")]
pub enum Depth {
    #[default]
    Soft,
    Flat,
}

impl Choice for Depth {
    const ALL: &'static [Self] = &[Self::Soft, Self::Flat];

    fn label(self) -> &'static str {
        match self {
            Self::Soft => tr!("Soft"),
            Self::Flat => tr!("Flat"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraBarPlace")]
#[serde(rename_all = "kebab-case")]
pub enum BarPlace {
    #[default]
    Left,
    Bottom,
}

impl Choice for BarPlace {
    const ALL: &'static [Self] = &[Self::Left, Self::Bottom];

    fn label(self) -> &'static str {
        match self {
            Self::Left => tr!("Left"),
            Self::Bottom => tr!("Bottom"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraPlayBackdrop")]
#[serde(rename_all = "kebab-case")]
pub enum PlayBackdrop {
    #[default]
    GameArt,
    Scene,
    Plain,
}

impl Choice for PlayBackdrop {
    const ALL: &'static [Self] = &[Self::GameArt, Self::Scene, Self::Plain];

    fn label(self) -> &'static str {
        match self {
            Self::GameArt => tr!("Game art"),
            Self::Scene => tr!("Animation"),
            Self::Plain => tr!("Plain"),
        }
    }
}
