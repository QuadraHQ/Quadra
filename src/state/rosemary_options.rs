use super::Choice;
use crate::i18n::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraRenderer")]
pub enum Renderer {
    #[default]
    #[serde(rename = "metal")]
    Metal,
    #[serde(rename = "opengl")]
    OpenGl,
}

impl Choice for Renderer {
    const ALL: &'static [Self] = &[Self::Metal, Self::OpenGl];

    fn label(self) -> &'static str {
        match self {
            Self::Metal => tr!("Metal (via Vulkan)"),
            Self::OpenGl => "OpenGL",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraPresentationMode")]
#[serde(rename_all = "snake_case")]
pub enum PresentationMode {
    #[default]
    Default,
    Immediate,
    Fifo,
    FifoRelaxed,
    Mailbox,
}

impl Choice for PresentationMode {
    const ALL: &'static [Self] = &[
        Self::Default,
        Self::Immediate,
        Self::Fifo,
        Self::FifoRelaxed,
        Self::Mailbox,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Default => tr!("Default"),
            Self::Immediate => tr!("Immediate (no V-Sync)"),
            Self::Fifo => tr!("FIFO (V-Sync)"),
            Self::FifoRelaxed => tr!("FIFO relaxed (adaptive V-Sync)"),
            Self::Mailbox => tr!("Mailbox"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraSwapInterval")]
#[serde(rename_all = "snake_case")]
pub enum SwapInterval {
    #[default]
    Default,
    Immediate,
    VSync,
    AdaptiveVSync,
}

impl Choice for SwapInterval {
    const ALL: &'static [Self] = &[
        Self::Default,
        Self::Immediate,
        Self::VSync,
        Self::AdaptiveVSync,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Default => tr!("Default"),
            Self::Immediate => tr!("Immediate (no V-Sync)"),
            Self::VSync => "V-Sync",
            Self::AdaptiveVSync => tr!("Adaptive V-Sync"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraVirtualDesktop")]
pub enum VirtualDesktop {
    #[default]
    #[serde(rename = "off")]
    Off,
    #[serde(rename = "fullscreen")]
    FullScreen,
    #[serde(rename = "1280x720")]
    Hd,
    #[serde(rename = "1600x900")]
    HdPlus,
    #[serde(rename = "1920x1080")]
    FullHd,
    #[serde(rename = "2560x1440")]
    QuadHd,
}

impl Choice for VirtualDesktop {
    const ALL: &'static [Self] = &[
        Self::Off,
        Self::FullScreen,
        Self::Hd,
        Self::HdPlus,
        Self::FullHd,
        Self::QuadHd,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Off => tr!("Off"),
            Self::FullScreen => tr!("Full screen"),
            Self::Hd => "1280 × 720",
            Self::HdPlus => "1600 × 900",
            Self::FullHd => "1920 × 1080",
            Self::QuadHd => "2560 × 1440",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraTitleBar")]
#[serde(rename_all = "snake_case")]
pub enum TitleBar {
    #[default]
    MacStyle,
    System,
}

impl Choice for TitleBar {
    const ALL: &'static [Self] = &[Self::MacStyle, Self::System];

    fn label(self) -> &'static str {
        match self {
            Self::MacStyle => tr!("Mac-style"),
            Self::System => tr!("System"),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraCommandKey")]
#[serde(rename_all = "snake_case")]
pub enum CommandKey {
    #[default]
    Super,
    Ctrl,
    Alt,
}

impl Choice for CommandKey {
    const ALL: &'static [Self] = &[Self::Super, Self::Ctrl, Self::Alt];

    fn label(self) -> &'static str {
        match self {
            Self::Super => tr!("Super"),
            Self::Ctrl => "Ctrl",
            Self::Alt => "Alt",
        }
    }
}
