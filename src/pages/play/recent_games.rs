use crate::components::cover_grid::{CoverGrid, covers_across};
use crate::i18n::tr;
use crate::state::{AppState, Game};
use gtk::glib;
use gtk::prelude::*;

const GAP: i32 = 14;

pub struct RecentGames {
    pub widget: gtk::Box,
    state: AppState,
    revealer: gtk::Revealer,
    covers: CoverGrid,
}

impl RecentGames {
    pub fn new(state: &AppState) -> Self {
        let covers = CoverGrid::new();
        covers.add_css_class("recent-covers");
        covers.set_margin_top(GAP);
        let revealer = gtk::Revealer::builder()
            .transition_type(gtk::RevealerTransitionType::SlideUp)
            .child(&covers)
            .build();
        let widget = gtk::Box::new(gtk::Orientation::Vertical, 0);
        widget.append(&opener(state));
        widget.append(&revealer);
        Self {
            widget,
            state: state.clone(),
            revealer,
            covers,
        }
    }

    pub fn show(&self, picked: Option<&Game>, covers_fit: bool, width: i32) {
        let state = &self.state;
        let offers_covers = covers_fit && state.show_recent_games();
        self.revealer
            .set_reveal_child(offers_covers && state.recent_games_open());
        let games = among_covers(
            state.server_history().recent_games(),
            picked,
            covers_across(width),
        );
        let state_to_change = state.clone();
        self.covers
            .show(state, &games, picked.map(Game::id), move |_, place_id| {
                state_to_change.pick_or_unpick_game(place_id);
            });
    }
}

fn opener(state: &AppState) -> gtk::ToggleButton {
    let content = gtk::Box::builder().spacing(8).build();
    content.append(&gtk::Image::from_icon_name("pan-end-symbolic"));
    content.append(&gtk::Label::new(Some(tr!("Recent games"))));
    let opener = gtk::ToggleButton::builder()
        .child(&content)
        .css_classes(["on-picture-button", "opener"])
        .halign(gtk::Align::Start)
        .valign(gtk::Align::End)
        .vexpand(true)
        .build();
    state.follow_properties(
        &["recent-games-open"],
        glib::clone!(
            #[weak]
            opener,
            move |state| opener.set_active(state.recent_games_open())
        ),
    );
    opener.connect_toggled(glib::clone!(
        #[strong]
        state,
        move |opener| {
            if opener.is_active() != state.recent_games_open() {
                state.open_recent_games(opener.is_active());
            }
        }
    ));
    opener
}

fn among_covers(mut games: Vec<Game>, picked: Option<&Game>, across: usize) -> Vec<Game> {
    let position = picked.and_then(|picked| games.iter().position(|game| game.id() == picked.id()));
    if let Some(position) = position.filter(|&position| position >= across) {
        games.swap(position, across - 1);
    }
    games.truncate(across);
    games
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{JoinedServer, ServerHistory};

    #[test]
    fn opening_picks_nothing_even_if_a_game_was_shown_elsewhere() {
        let server = JoinedServer {
            job_id: "a".to_owned(),
            address: None,
            location: None,
            joined_at: 1,
        };
        let state = AppState::default();
        state.set_server_history(ServerHistory::default().with_join(5, server));
        state.set_shown_place_id(5u64);
        state.open_recent_games(true);
        assert_eq!(state.picked_game(), None);
        state.pick_game(5);
        assert_eq!(state.picked_game().unwrap().latest_place(), 5);
    }

    #[test]
    fn choosing_the_picked_game_again_unpicks_it_and_keeps_the_games_open() {
        let server = JoinedServer {
            job_id: "a".to_owned(),
            address: None,
            location: None,
            joined_at: 1,
        };
        let state = AppState::default();
        state.set_server_history(ServerHistory::default().with_join(5, server));
        state.open_recent_games(true);
        state.pick_or_unpick_game(5);
        assert_eq!(state.picked_game().unwrap().latest_place(), 5);
        state.pick_or_unpick_game(5);
        assert_eq!(state.picked_game(), None);
        assert!(state.recent_games_open());
    }

    #[test]
    fn a_picked_game_is_always_among_the_covers() {
        let game = |place_id| Game {
            universe_id: None,
            name: String::new(),
            places: vec![place_id],
            servers: Vec::new(),
        };
        let games: Vec<Game> = (1..=5).map(game).collect();
        let places = |picked: Option<u64>| -> Vec<u64> {
            among_covers(games.clone(), picked.map(game).as_ref(), 3)
                .iter()
                .map(Game::latest_place)
                .collect()
        };
        assert_eq!(places(None), [1, 2, 3]);
        assert_eq!(places(Some(2)), [1, 2, 3]);
        assert_eq!(places(Some(5)), [1, 2, 5]);
        assert_eq!(places(Some(9)), [1, 2, 3]);
    }
}
