use super::{AppState, Client};
use gtk::glib;
use gtk::prelude::*;

const GRAPHICS: [(&str, &str); 12] = [
    ("renderer", "studio-renderer"),
    ("gpu", "studio-gpu"),
    ("presentation-mode", "studio-presentation-mode"),
    ("display-sync", "studio-display-sync"),
    ("fast-color-blending", "studio-fast-color-blending"),
    ("opengl-swap-interval", "studio-opengl-swap-interval"),
    ("virtual-desktop", "studio-virtual-desktop"),
    ("use-x11", "studio-use-x11"),
    ("refresh-rate", "studio-refresh-rate"),
    ("mangohud", "studio-mangohud"),
    ("cpu-core-limit", "studio-cpu-core-limit"),
    ("video-memory-mb", "studio-video-memory-mb"),
];
const INPUT: [(&str, &str); 6] = [
    ("title-bar", "studio-title-bar"),
    ("show-menu-bar", "studio-show-menu-bar"),
    ("command-key", "studio-command-key"),
    ("ctrl-for-edit-shortcuts", "studio-ctrl-for-edit-shortcuts"),
    ("plain-ctrl-click", "studio-plain-ctrl-click"),
    ("web-compositing", "studio-web-compositing"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientOptions {
    Graphics,
    Input,
}

impl ClientOptions {
    pub const ALL: [Self; 2] = [Self::Graphics, Self::Input];

    fn pairs(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Graphics => &GRAPHICS,
            Self::Input => &INPUT,
        }
    }

    pub fn shared_with_studio(self) -> &'static str {
        match self {
            Self::Graphics => "studio-shares-graphics",
            Self::Input => "studio-shares-input",
        }
    }

    pub fn properties_of(self, client: Client) -> Vec<&'static str> {
        let pairs = self.pairs().iter();
        match client {
            Client::Player => pairs.map(|(players, _)| *players).collect(),
            Client::Studio => pairs
                .map(|(_, studios)| *studios)
                .chain([self.shared_with_studio()])
                .collect(),
        }
    }
}

impl Client {
    pub fn option(self, players: &'static str) -> &'static str {
        match self {
            Self::Player => players,
            Self::Studio => ClientOptions::ALL
                .into_iter()
                .flat_map(ClientOptions::pairs)
                .find(|(option, _)| *option == players)
                .map(|(_, studios)| *studios)
                .unwrap_or_else(|| panic!("Studio has no option of its own for {players}")),
        }
    }
}

impl AppState {
    pub fn option_used_by<T>(&self, client: Client, players: &'static str) -> T
    where
        T: for<'value> glib::value::FromValue<'value> + 'static,
    {
        let is_shared = ClientOptions::ALL.into_iter().any(|options| {
            options.pairs().iter().any(|(option, _)| *option == players)
                && self.property::<bool>(options.shared_with_studio())
        });
        let owner = if is_shared { Client::Player } else { client };
        self.property(owner.option(players))
    }

    pub(super) fn start_studios_own_options_from_players(&self) {
        for options in ClientOptions::ALL {
            self.connect_properties_notify(&[options.shared_with_studio()], move |state| {
                if state.property::<bool>(options.shared_with_studio()) {
                    return;
                }
                for (players, studios) in options.pairs() {
                    state.set_property_from_value(studios, &state.property_value(players));
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Renderer;

    #[test]
    fn every_option_has_a_studio_version_of_the_same_kind() {
        let state = AppState::default();
        for (players, studios) in GRAPHICS.iter().chain(&INPUT) {
            let kind = |property| state.find_property(property).unwrap().value_type();
            assert_eq!(kind(players), kind(studios), "{players}");
        }
    }

    #[test]
    fn studio_follows_the_player_until_it_has_its_own_options() {
        let state = AppState::default();
        state.start_studios_own_options_from_players();
        state.set_studio_shares_graphics(true);
        state.set_mangohud(true);
        state.set_renderer(Renderer::OpenGl);
        let uses_mangohud = |client| state.option_used_by::<bool>(client, "mangohud");
        assert!(uses_mangohud(Client::Studio));

        state.set_studio_shares_graphics(false);
        assert!(uses_mangohud(Client::Studio));
        assert_eq!(state.studio_renderer(), Renderer::OpenGl);

        state.set_studio_mangohud(false);
        assert!(!uses_mangohud(Client::Studio));
        assert!(uses_mangohud(Client::Player));

        state.set_studio_shares_graphics(true);
        assert!(uses_mangohud(Client::Studio));
    }
}
