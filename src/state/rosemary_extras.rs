use super::Choice;
use crate::i18n::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

pub const LATE_WARP_AHEADS: RangeInclusive<u32> = 0..=200;
pub const MOUSE_SMOOTHINGS: RangeInclusive<u32> = 0..=50;
pub const DEFAULT_MOUSE_SMOOTHING: u32 = 3;
pub const EFFECT_STRENGTHS: RangeInclusive<u32> = 0..=100;
pub const RENDER_SCALES: RangeInclusive<u32> = 30..=100;
pub const FULL_RENDER_SCALE: u32 = 100;
pub const DEFAULT_LOCK_SPINS: u32 = 128;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraReflex")]
#[serde(rename_all = "snake_case")]
pub enum Reflex {
    #[default]
    Automatic,
    Off,
    On,
    Boost,
}

impl Choice for Reflex {
    const ALL: &'static [Self] = &[Self::Automatic, Self::Off, Self::On, Self::Boost];

    fn label(self) -> &'static str {
        match self {
            Self::Automatic => tr!("Automatic"),
            Self::Off => tr!("Off"),
            Self::On => tr!("On"),
            Self::Boost => tr!("On + boost"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraMainThreadCore")]
#[serde(rename_all = "snake_case")]
pub enum MainThreadCore {
    #[default]
    Shared,
    Reserved,
    Automatic,
}

impl Choice for MainThreadCore {
    const ALL: &'static [Self] = &[Self::Shared, Self::Reserved, Self::Automatic];

    fn label(self) -> &'static str {
        match self {
            Self::Shared => tr!("Off"),
            Self::Reserved => tr!("On"),
            Self::Automatic => tr!("Keep the faster"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraUpscaler")]
#[serde(rename_all = "snake_case")]
pub enum Upscaler {
    #[default]
    Default,
    Sgsr,
    Ravu,
}

impl Choice for Upscaler {
    const ALL: &'static [Self] = &[Self::Default, Self::Sgsr, Self::Ravu];

    fn label(self) -> &'static str {
        match self {
            Self::Default => tr!("Default"),
            Self::Sgsr => "SGSR",
            Self::Ravu => "RAVU",
        }
    }
}
