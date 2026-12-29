use super::sizes::ICON;
use super::style::Look;
use crate::quadra::Message;
use crate::utils::APP_ICON_PNG;
use iced::widget::svg;
use iced::{Element, Length};
use std::sync::LazyLock;

pub fn app_icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    match ::image::load_from_memory_with_format(APP_ICON_PNG, ::image::ImageFormat::Png) {
        Ok(icon) => {
            let icon = icon.into_rgba8();
            let (width, height) = icon.dimensions();
            Some((icon.into_raw(), width, height))
        }
        Err(error) => {
            eprintln!("Failed to load the app icon: {error}");
            None
        }
    }
}

macro_rules! symbols {
    ($($symbol:ident => $file:literal,)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Symbol {
            $($symbol,)*
        }

        pub fn handle(symbol: Symbol) -> svg::Handle {
            $(
                #[allow(non_upper_case_globals)]
                static $symbol: LazyLock<svg::Handle> = LazyLock::new(|| {
                    svg::Handle::from_memory(include_bytes!(concat!(
                        "../../assets/icons/phosphor/",
                        $file,
                        ".svg"
                    )))
                });
            )*
            match symbol {
                $(Symbol::$symbol => $symbol.clone(),)*
            }
        }
    };
}

symbols! {
    Copy => "copy",
    Paste => "clipboard-text",
    SmoothEdges => "bezier-curve",
    CornerShadows => "cube",
    LampShadows => "lamp",
    SunShadows => "sun",
    Shine => "sparkle",
    LampGlow => "lightbulb",
    Logo => "../quadra",
    Mark => "../mark",
    Save => "floppy-disk",
    Shuffle => "shuffle",
    Search => "magnifying-glass",
    Pinned => "push-pin",
    Undo => "arrow-counter-clockwise",
    Rejoin => "map-pin",
    OpenOutside => "arrow-square-out",
    Crosshair => "crosshair",
    Scales => "scales",
    Brush => "paint-brush",
    User => "user",
    Square => "../square",
    Settings => "gear-six",
    SettingsFilled => "gear-six-fill",
    Play => "play",
    PlayFilled => "play-fill",
    Games => "game-controller",
    GamesFilled => "game-controller-fill",
    Palette => "palette",
    PaletteFilled => "palette-fill",
    SlidersFilled => "sliders-horizontal-fill",
    Stop => "stop",
    Download => "download-simple",
    Terminal => "terminal-window",
    Trash => "trash",
    Add => "plus",
    Clear => "x",
    Warning => "warning",
    Check => "check",
    Update => "arrow-circle-up",
    Expand => "caret-down",
    Collapse => "caret-up",
    Sliders => "sliders-horizontal",
    WindowMinimize => "minus",
    WindowMaximize => "stop",
    WindowRestore => "copy",
    WindowClose => "x",
}

pub fn symbol<'a>(symbol: Symbol, look: Look) -> Element<'a, Message> {
    tinted(symbol, look.text)
}

pub fn tinted<'a>(symbol: Symbol, color: iced::Color) -> Element<'a, Message> {
    sized(symbol, color, ICON)
}

pub fn sized<'a>(symbol: Symbol, color: iced::Color, size: f32) -> Element<'a, Message> {
    svg(handle(symbol))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_, _| svg::Style { color: Some(color) })
        .into()
}
