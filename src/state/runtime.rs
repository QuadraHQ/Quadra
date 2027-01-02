use super::{AppState, Choice, Client};
use crate::i18n::tr;
use gtk::glib;
use gtk::prelude::*;
use serde::{Deserialize, Serialize};

pub const TETRA_SUPPORTS_VR: bool = cfg!(target_arch = "x86_64");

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RobloxEdition {
    Mac,
    Android,
    Vr,
}

impl Choice for RobloxEdition {
    const ALL: &'static [Self] = if TETRA_SUPPORTS_VR {
        &[Self::Mac, Self::Android, Self::Vr]
    } else {
        &[Self::Mac, Self::Android]
    };

    fn label(self) -> &'static str {
        match self {
            Self::Mac => "macOS",
            Self::Android => "Android",
            Self::Vr => tr!("VR (Meta Quest)"),
        }
    }
}

impl AppState {
    pub fn roblox_edition(&self) -> RobloxEdition {
        match self.runtime() {
            Runtime::Rosemary => RobloxEdition::Mac,
            Runtime::Tetra if self.tetra_vr() && TETRA_SUPPORTS_VR => RobloxEdition::Vr,
            Runtime::Tetra => RobloxEdition::Android,
        }
    }

    pub fn use_roblox_edition(&self, edition: RobloxEdition) {
        if edition == self.roblox_edition() {
            return;
        }
        let (runtime, store) = match edition {
            RobloxEdition::Mac => return self.set_runtime(Runtime::Rosemary),
            RobloxEdition::Android => (Runtime::Tetra, AndroidStore::GooglePlay),
            RobloxEdition::Vr => (Runtime::Tetra, AndroidStore::MetaQuest),
        };
        let _all_at_once = self.freeze_notify();
        self.set_tetra_vr(edition == RobloxEdition::Vr);
        self.set_android_store(store);
        self.set_runtime(runtime);
    }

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

    #[test]
    fn each_edition_brings_its_own_runtime_store_and_vr() {
        let state = AppState::default();
        for (edition, runtime, store, vr) in [
            (
                RobloxEdition::Vr,
                Runtime::Tetra,
                AndroidStore::MetaQuest,
                true,
            ),
            (
                RobloxEdition::Android,
                Runtime::Tetra,
                AndroidStore::GooglePlay,
                false,
            ),
            (
                RobloxEdition::Mac,
                Runtime::Rosemary,
                AndroidStore::GooglePlay,
                false,
            ),
        ] {
            if !RobloxEdition::ALL.contains(&edition) {
                continue;
            }
            state.use_roblox_edition(edition);
            assert_eq!(state.roblox_edition(), edition);
            assert_eq!(
                (state.runtime(), state.android_store(), state.tetra_vr()),
                (runtime, store, vr)
            );
        }
    }
}
