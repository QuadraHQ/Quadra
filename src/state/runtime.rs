use super::{AppState, Choice, Client};
use crate::i18n::tr;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraRuntime")]
#[serde(rename_all = "snake_case")]
pub enum Runtime {
    #[default]
    Rosemary,
    Tetra,
}

impl Choice for Runtime {
    const ALL: &'static [Self] = &[Self::Rosemary, Self::Tetra];

    fn label(self) -> &'static str {
        match self {
            Self::Rosemary => "Rosemary",
            Self::Tetra => "Tetra",
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "QuadraAndroidStore")]
#[serde(rename_all = "snake_case")]
pub enum AndroidStore {
    #[default]
    GooglePlay,
    MetaQuest,
}

impl Choice for AndroidStore {
    const ALL: &'static [Self] = &[Self::GooglePlay, Self::MetaQuest];

    fn label(self) -> &'static str {
        match self {
            Self::GooglePlay => tr!("Google Play"),
            Self::MetaQuest => tr!("Meta Quest"),
        }
    }
}

impl AppState {
    pub fn runtime_of(&self, client: Client) -> Runtime {
        match client {
            Client::Player => self.runtime(),
            Client::Studio => Runtime::Rosemary,
        }
    }

    pub fn can_choose_server(&self) -> bool {
        self.runtime() == Runtime::Rosemary
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_stays_on_rosemary_when_roblox_moves_to_tetra() {
        let state = AppState::default();
        state.set_runtime(Runtime::Tetra);

        assert_eq!(state.runtime_of(Client::Player), Runtime::Tetra);
        assert_eq!(state.runtime_of(Client::Studio), Runtime::Rosemary);
    }
}
