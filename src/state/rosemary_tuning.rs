use super::Choice;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

pub const LATE_WARP_AHEADS: RangeInclusive<u32> = 0..=200;
pub const MOUSE_SMOOTHINGS: RangeInclusive<u32> = 0..=50;
pub const DEFAULT_MOUSE_SMOOTHING: u32 = 3;
pub const EFFECT_STRENGTHS: RangeInclusive<u32> = 0..=100;
pub const RENDER_SCALES: RangeInclusive<u32> = 30..=100;
pub const FULL_RENDER_SCALE: u32 = 100;
pub const DEFAULT_LOCK_SPINS: u32 = 128;
pub const RAY_LIGHTS: RangeInclusive<u32> = 10..=100;
pub const LIGHT_BOUNCES: RangeInclusive<u32> = 1..=8;
pub const DEFAULT_LIGHT_BOUNCES: u32 = 3;
pub const WORLD_SCALES: RangeInclusive<u32> = 50..=100;
pub const REDRAWN_EVERY: RangeInclusive<u32> = 1..=60;
pub const CLOUD_DETAILS: RangeInclusive<u32> = 1..=8;
pub const HDR_PEAKS: RangeInclusive<u32> = 203..=10_000;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rays {
    #[default]
    Off,
    Shadows,
    Light,
    Paths,
}

impl Choice for Rays {
    const ALL: &'static [Self] = &[Self::Off, Self::Shadows, Self::Light, Self::Paths];

    fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Shadows => "Ray traced shadows",
            Self::Light => "Ray traced light",
            Self::Paths => "Path tracing",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
            Self::Automatic => "Automatic",
            Self::Off => "Off",
            Self::On => "On",
            Self::Boost => "On + boost",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
            Self::Shared => "Off",
            Self::Reserved => "On",
            Self::Automatic => "Keep the faster",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
            Self::Default => "Default",
            Self::Sgsr => "SGSR",
            Self::Ravu => "RAVU",
        }
    }
}
