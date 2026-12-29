use super::Choice;
use crate::i18n::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RosemaryPackage {
    SystemLibraries,
    SteamTool,
    AppImage,
}

impl RosemaryPackage {
    pub fn label(self) -> &'static str {
        match self {
            Self::SystemLibraries => tr!("System libraries"),
            Self::SteamTool => tr!("Steam tool"),
            Self::AppImage => "AppImage",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraPreferredPackage")]
#[serde(rename_all = "snake_case")]
pub enum PreferredPackage {
    #[default]
    Automatic,
    SystemLibraries,
    SteamTool,
    #[serde(rename = "appimage")]
    AppImage,
}

impl PreferredPackage {
    pub fn package(self) -> Option<RosemaryPackage> {
        match self {
            Self::Automatic => None,
            Self::SystemLibraries => Some(RosemaryPackage::SystemLibraries),
            Self::SteamTool => Some(RosemaryPackage::SteamTool),
            Self::AppImage => Some(RosemaryPackage::AppImage),
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Automatic => {
                tr!("Uses your system's libraries when they work, or a package that bundles them.")
            }
            Self::SystemLibraries => {
                tr!("The smallest. Needs WebKitGTK 6.0 and other libraries on your system.")
            }
            Self::SteamTool => tr!("Bundles WebKitGTK and the other libraries it needs."),
            Self::AppImage => {
                tr!("Bundles the same libraries as the Steam tool. Doesn't need FUSE.")
            }
        }
    }
}

impl Choice for PreferredPackage {
    const ALL: &'static [Self] = &[
        Self::Automatic,
        Self::SystemLibraries,
        Self::SteamTool,
        Self::AppImage,
    ];

    fn label(self) -> &'static str {
        self.package()
            .map_or(tr!("Automatic"), RosemaryPackage::label)
    }
}
