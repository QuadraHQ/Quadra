use super::style::Look;
use crate::quadra::Message;
use crate::utils::APP_ICON_PNG;
use iced::widget::{image, svg};
use iced::{Element, Length};
use std::sync::LazyLock;

static APP_ICON: LazyLock<image::Handle> =
    LazyLock::new(|| image::Handle::from_bytes(APP_ICON_PNG));

pub fn app_icon<'a>(size: f32) -> Element<'a, Message> {
    image(APP_ICON.clone())
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .into()
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Symbol {
    Home,
    Server,
    Settings,
    Play,
    Stop,
    Download,
    Terminal,
    Folder,
    File,
    Trash,
    Add,
    Remove,
    Clear,
    Warning,
    Check,
    Update,
    Expand,
    Collapse,
    Package,
    Display,
    Puzzle,
    Tools,
    Grid,
    Sliders,
    WindowMinimize,
    WindowMaximize,
    WindowRestore,
    WindowClose,
}

macro_rules! adwaita_icon {
    ($file:literal) => {
        LazyLock::new(|| {
            svg::Handle::from_memory(include_bytes!(concat!(
                "../../assets/icons/adwaita/",
                $file
            )))
        })
    };
}

static ADWAITA_HOME: LazyLock<svg::Handle> = adwaita_icon!("go-home-symbolic.svg");

macro_rules! symbols {
    ($($symbol:ident => $paths:literal,)*) => {
        fn handle(symbol: Symbol) -> svg::Handle {
            $(
                #[allow(non_upper_case_globals)]
                static $symbol: LazyLock<svg::Handle> = LazyLock::new(|| {
                    svg::Handle::from_memory(
                        concat!(
                            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">"#,
                            $paths,
                            "</svg>"
                        )
                        .as_bytes(),
                    )
                });
            )*
            match symbol {
                $(Symbol::$symbol => $symbol.clone(),)*
                Symbol::Home => ADWAITA_HOME.clone(),
            }
        }
    };
}

symbols! {
    Server => r#"<path fill="currentColor" stroke="none" fill-rule="evenodd" d="M2 1.0h12v3.25H2zM8.5 2.10h1v1.05h-1zM10.25 2.10h1v1.05h-1zM12.0 2.10h1v1.05h-1zM2 4.75h12v3.25H2zM8.5 5.85h1v1.05h-1zM10.25 5.85h1v1.05h-1zM12.0 5.85h1v1.05h-1zM2 8.5h12v3.25H2zM8.5 9.60h1v1.05h-1zM10.25 9.60h1v1.05h-1zM12.0 9.60h1v1.05h-1z"/><path d="M8 11.75v2M4.5 14.5h7"/>"#,
    Settings => r#"<path d="M13.03 6.03 L14.89 6.77 L14.89 9.23 L13.03 9.97 L12.95 10.16 L13.74 12.00 L12.00 13.74 L10.16 12.95 L9.97 13.03 L9.23 14.89 L6.77 14.89 L6.03 13.03 L5.84 12.95 L4.00 13.74 L2.26 12.00 L3.05 10.16 L2.97 9.97 L1.11 9.23 L1.11 6.77 L2.97 6.03 L3.05 5.84 L2.26 4.00 L4.00 2.26 L5.84 3.05 L6.03 2.97 L6.77 1.11 L9.23 1.11 L9.97 2.97 L10.16 3.05 L12.00 2.26 L13.74 4.00 L12.95 5.84Z"/><circle cx="8" cy="8" r="2.3"/>"#,
    Play => r#"<path d="M4.5 2.75v10.5L13 8z" fill="currentColor"/>"#,
    Stop => r#"<rect x="3.5" y="3.5" width="9" height="9" rx="1" fill="currentColor"/>"#,
    Download => r#"<path d="M8 2v8M4.5 6.75 8 10.25l3.5-3.5M2.5 13.5h11"/>"#,
    Terminal => r#"<rect x="1.5" y="2.5" width="13" height="11" rx="1.5"/><path d="m4.5 6 2 2-2 2M8 10.5h3.5"/>"#,
    Folder => r#"<path d="M1.75 4.25a1 1 0 0 1 1-1h3.5l1.5 1.5h5.5a1 1 0 0 1 1 1v6.5a1 1 0 0 1-1 1H2.75a1 1 0 0 1-1-1z"/>"#,
    File => r#"<path d="M4 1.75h5l3.25 3.25v9.25H4z"/><path d="M9 1.75V5h3.25"/>"#,
    Trash => r#"<path d="M2.5 4h11M6.25 4V2.5h3.5V4M4 4l.75 9.5h6.5L12 4M6.75 6.5v4.5M9.25 6.5v4.5"/>"#,
    Add => r#"<path d="M8 2.5v11M2.5 8h11"/>"#,
    Remove => r#"<path d="M2.5 8h11"/>"#,
    Clear => r#"<path d="m3.5 3.5 9 9M12.5 3.5l-9 9"/>"#,
    Warning => r#"<path d="M8 1.75 14.75 13.75H1.25z"/><path d="M8 6v3.5M8 11.75h.01"/>"#,
    Check => r#"<path d="m2.75 8.5 3.5 3.5 7-7.5"/>"#,
    Update => r#"<circle cx="8" cy="8" r="6.25"/><path d="M8 11V5M5.5 7.5 8 5l2.5 2.5"/>"#,
    Expand => r#"<path d="m4 6 4 4 4-4"/>"#,
    Collapse => r#"<path d="m4 10 4-4 4 4"/>"#,
    Package => r#"<path d="M8 1.75 13.75 4.75v6.5L8 14.25l-5.75-3v-6.5zM2.25 4.75 8 7.75l5.75-3M8 7.75v6.5"/>"#,
    Display => r#"<rect x="1.75" y="2.75" width="12.5" height="8.5" rx="1"/><path d="M8 11.25v2.5M5 13.75h6"/>"#,
    Puzzle => r#"<path d="M2.5 5.25h3a1.75 1.75 0 1 1 3.5 0h2.75v3a1.75 1.75 0 1 1 0 3.5v2.5H2.5z"/>"#,
    Tools => r#"<path d="M13.5 4.25 11.25 6.5 9.5 4.75l2.25-2.25a3.5 3.5 0 0 0-4.5 4.5L2.5 11.75l1.75 1.75L9 8.75a3.5 3.5 0 0 0 4.5-4.5z"/>"#,
    Grid => r#"<rect x="2.25" y="2.25" width="4.5" height="4.5" rx="1"/><rect x="9.25" y="2.25" width="4.5" height="4.5" rx="1"/><rect x="2.25" y="9.25" width="4.5" height="4.5" rx="1"/><rect x="9.25" y="9.25" width="4.5" height="4.5" rx="1"/>"#,
    Sliders => r#"<path d="M2 4.5h6M12 4.5h2M2 11.5h2M8 11.5h6"/><circle cx="10" cy="4.5" r="1.75"/><circle cx="6" cy="11.5" r="1.75"/>"#,
    WindowMinimize => r#"<path d="M4.5 11.5h7"/>"#,
    WindowMaximize => r#"<rect x="4.5" y="4.5" width="7" height="7" rx="1"/>"#,
    WindowRestore => r#"<rect x="4" y="6" width="6" height="6" rx="1"/><path d="M6.5 6V4.5a.5.5 0 0 1 .5-.5h4.5a.5.5 0 0 1 .5.5V9a.5.5 0 0 1-.5.5H10"/>"#,
    WindowClose => r#"<path d="m5 5 6 6M11 5l-6 6"/>"#,
}

pub fn symbol<'a>(symbol: Symbol, look: Look) -> Element<'a, Message> {
    tinted(symbol, look.text)
}

pub fn tinted<'a>(symbol: Symbol, color: iced::Color) -> Element<'a, Message> {
    sized(symbol, color, 16.0)
}

pub fn sized<'a>(symbol: Symbol, color: iced::Color, size: f32) -> Element<'a, Message> {
    svg(handle(symbol))
        .width(Length::Fixed(size))
        .height(Length::Fixed(size))
        .style(move |_, _| svg::Style { color: Some(color) })
        .into()
}
