use crate::{ThemePreset, ThemeSettings};

pub const PANEL: &str = "#202020";
pub const HEADER: &str = "#1c1c1c";
pub const SURFACE: &str = "#2d2d2d";
pub const ELEVATED: &str = "#333333";
pub const TEXT: &str = "#ffffff";
pub const TEXT_SECONDARY: &str = "#c7c7c7";
pub const TEXT_DISABLED: &str = "#8a8a8a";
pub const ACCENT: &str = "#3b8f6a";
pub const BORDER: &str = "#6b6b6b";
pub const BUTTON: &str = "#323232";
pub const BUTTON_HOVER: &str = "#3e3e3e";
pub const DOCK: &str = "#181818";
pub const NOTIFICATION: &str = "#262626";
pub const SHADOW: &str = "#000000";

pub const CORNER_RADIUS: f32 = 8.0;
pub const BORDER_WIDTH: f32 = 1.0;
pub const SPACING: f32 = 8.0;
pub const ELEVATION: f32 = 4.0;

pub fn theme() -> ThemeSettings {
    ThemeSettings {
        preset: ThemePreset::Fishstrap,
        panel: PANEL.to_owned(),
        card: SURFACE.to_owned(),
        border: BORDER.to_owned(),
        text: TEXT.to_owned(),
        secondary_text: TEXT_SECONDARY.to_owned(),
        accent: ACCENT.to_owned(),
        button: BUTTON.to_owned(),
        button_hover: BUTTON_HOVER.to_owned(),
        dock: DOCK.to_owned(),
        notification: NOTIFICATION.to_owned(),
        shadow: SHADOW.to_owned(),
    }
}

pub fn is_stock(value: &ThemeSettings) -> bool {
    value == &theme()
}
