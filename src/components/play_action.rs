use crate::backend::{self, StudioTarget};
use crate::i18n::tr;
use crate::state::{AppState, Client, Session};

pub const PROPERTIES_THAT_DECIDE_PLAY_ACTION: [&str; 10] = [
    "player-session",
    "studio-session",
    "selected-client",
    "busy",
    "can-play",
    "can-open-studio",
    "roblox-installed",
    "studio-installed",
    "rosemary-installed",
    "runtime",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayAction {
    Install(Client),
    Play(Client),
    Opening,
    Stop(Client),
    Stopping,
}

impl PlayAction {
    pub fn for_client(state: &AppState, client: Client) -> Self {
        match state.session(client) {
            Session::Stopping => Self::Stopping,
            Session::Opening => Self::Opening,
            Session::Open => Self::Stop(client),
            Session::Closed if !state.is_installed(client) => Self::Install(client),
            Session::Closed => Self::Play(client),
        }
    }

    pub fn is_available(self, state: &AppState) -> bool {
        match self {
            Self::Install(_) => !state.busy(),
            Self::Play(client) => {
                state.can_start(client) && !state.busy() && !state.is_running(client)
            }
            Self::Stop(_) => true,
            Self::Opening | Self::Stopping => false,
        }
    }

    pub fn explanation_when_unavailable(self, state: &AppState) -> Option<&'static str> {
        match self {
            Self::Play(client) if !state.can_start(client) => Some(tr!(
                "The selected runner isn't installed. Choose another one in Settings."
            )),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Install(Client::Player) => tr!("Install Roblox"),
            Self::Install(Client::Studio) => tr!("Install Roblox Studio"),
            Self::Play(_) => tr!("Play"),
            Self::Opening => tr!("Opening…"),
            Self::Stop(_) => tr!("Stop"),
            Self::Stopping => tr!("Stopping…"),
        }
    }

    pub fn icon_name(self) -> &'static str {
        match self {
            Self::Install(_) => "folder-download-symbolic",
            Self::Play(_) | Self::Opening => "media-playback-start-symbolic",
            Self::Stop(_) | Self::Stopping => "media-playback-stop-symbolic",
        }
    }

    pub fn perform(self, state: &AppState) {
        match self {
            Self::Install(client) => backend::install(state, client),
            Self::Play(Client::Player) => backend::play(state),
            Self::Play(Client::Studio) => backend::open_studio(state, StudioTarget::StartPage),
            Self::Stop(client) => backend::stop(state, client),
            Self::Opening | Self::Stopping => {}
        }
    }
}

pub fn can_join(state: &AppState) -> bool {
    let is_between_games = matches!(
        state.session(Client::Player),
        Session::Closed | Session::Open
    );
    state.can_start(Client::Player) && !state.busy() && is_between_games
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk::glib;

    #[test]
    fn each_client_shows_the_action_for_its_own_session() {
        let state: AppState = glib::Object::builder()
            .property("roblox-installed", true)
            .property("studio-installed", true)
            .build();

        state.set_session(Client::Player, Session::Open);
        assert_eq!(
            PlayAction::for_client(&state, Client::Player),
            PlayAction::Stop(Client::Player)
        );
        assert_eq!(
            PlayAction::for_client(&state, Client::Studio),
            PlayAction::Play(Client::Studio)
        );

        state.set_session(Client::Studio, Session::Opening);
        assert_eq!(
            PlayAction::for_client(&state, Client::Studio),
            PlayAction::Opening
        );

        state.set_session(Client::Player, Session::Stopping);
        assert_eq!(
            PlayAction::for_client(&state, Client::Player),
            PlayAction::Stopping
        );
        assert_eq!(
            PlayAction::for_client(&state, Client::Studio),
            PlayAction::Opening
        );
    }
}
