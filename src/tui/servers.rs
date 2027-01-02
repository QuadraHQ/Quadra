use super::rows::{Notices, Row};
use super::targets::launch_problem;
use crate::backend;
use crate::i18n::tr;
use crate::pages::games::time_since::time_since;
use crate::state::{AppState, Client, JoinedServer, NextGame, PlayedGame};
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

const SERVER_INDENT: &str = "    ";

#[derive(Clone, Default)]
pub struct ExpandedGames(Rc<RefCell<HashSet<u64>>>);

impl ExpandedGames {
    fn contains(&self, place_id: u64) -> bool {
        self.0.borrow().contains(&place_id)
    }

    fn set(&self, place_id: u64, expanded: bool) {
        let mut places = self.0.borrow_mut();
        if expanded {
            places.insert(place_id);
        } else {
            places.remove(&place_id);
        }
    }
}

pub fn rows(state: &AppState, expanded: &ExpandedGames) -> Vec<Row> {
    let history = state.server_history();
    if history.0.is_empty() {
        return vec![Row::info(
            tr!("no servers yet"),
            tr!("games you join will show up here"),
        )];
    }

    let mut rows = vec![Row::header(tr!("server history"))];
    for game in &history.0 {
        rows.push(game_row(game, expanded));
        if expanded.contains(game.place_id) {
            rows.extend(
                game.servers
                    .iter()
                    .map(|server| server_row(game.place_id, server))
                    .map(|row| row.disabled_when(!state.can_choose_server())),
            );
        }
    }
    rows.push(Row::action(
        tr!("clear history"),
        "",
        Some(tr!("clear the server history? this can't be undone.")),
        |state, _| backend::forget_server_history(state),
    ));
    rows
}

fn game_row(game: &PlayedGame, expanded: &ExpandedGames) -> Row {
    let place_id = game.place_id;
    let label = if game.name.is_empty() {
        tr!("place {place_id}", place_id = place_id)
    } else {
        game.name.to_lowercase()
    };
    let last_played = game.last_played_at().map(time_since).unwrap_or_default();
    let expanded = expanded.clone();
    Row::action(&label, last_played, None, move |state, notices| {
        join(state, notices, |state| {
            backend::play_game(state, NextGame::any_server(place_id))
        });
    })
    .with_adjust(move |_, direction| expanded.set(place_id, direction > 0))
    .hint(tr!(
        "enter joins any server, right shows the servers you joined, left hides them"
    ))
}

fn server_row(place_id: u64, server: &JoinedServer) -> Row {
    let location = server
        .location
        .as_deref()
        .or(server.address.as_deref())
        .unwrap_or(tr!("unknown location"))
        .to_lowercase();
    let job_id = server.job_id.clone();
    Row::action(
        &format!("{SERVER_INDENT}{location}"),
        time_since(server.joined_at),
        None,
        move |state, notices| {
            join(state, notices, |state| {
                backend::play_game(state, NextGame::server(place_id, job_id.clone()));
            });
        },
    )
    .hint(tr!(
        "enter rejoins this server, roblox picks a new one if it has closed"
    ))
}

fn join(state: &AppState, notices: &Notices, start: impl FnOnce(&AppState)) {
    match launch_problem(state, Client::Player) {
        Some(problem) => notices.say(problem),
        None => start(state),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{ServerHistory, Session};
    use gtk::glib;

    fn state_with_history() -> AppState {
        let state: AppState = glib::Object::new();
        let server = |job_id: &str, location: Option<&str>| JoinedServer {
            job_id: job_id.to_owned(),
            address: None,
            location: location.map(str::to_owned),
            joined_at: 0,
        };
        let history = ServerHistory::default()
            .with_join(1, server("first", None))
            .with_join(2, server("second", Some("Chicago, Illinois, US")))
            .with_game_name(2, "Natural Disaster");
        state.set_server_history(history);
        state
    }

    fn labels(state: &AppState, expanded: &ExpandedGames) -> Vec<String> {
        rows(state, expanded)
            .into_iter()
            .map(|row| row.label)
            .collect()
    }

    #[test]
    fn an_empty_history_offers_nothing_to_select() {
        let state: AppState = glib::Object::new();
        let rows = rows(&state, &ExpandedGames::default());
        assert_eq!(rows.len(), 1);
        assert!(!rows[0].is_selectable());
    }

    #[test]
    fn a_game_shows_its_servers_only_while_expanded() {
        let state = state_with_history();
        let expanded = ExpandedGames::default();
        assert_eq!(
            labels(&state, &expanded),
            [
                "server history",
                "natural disaster",
                "place 1",
                "clear history"
            ]
        );

        let game = &rows(&state, &expanded)[1];
        let adjust = game.adjust.clone().unwrap();
        adjust(&state, 1);
        assert_eq!(labels(&state, &expanded)[2], "    chicago, illinois, us");
        adjust(&state, -1);
        assert_eq!(labels(&state, &expanded)[2], "place 1");
    }

    #[test]
    fn joining_is_refused_only_while_the_player_runs() {
        let state = state_with_history();
        let notices = Notices::default();
        let attempts = std::cell::Cell::new(0);
        let attempt = || join(&state, &notices, |_| attempts.set(attempts.get() + 1));

        state.set_session(Client::Studio, Session::Open);
        attempt();
        assert_eq!(attempts.get(), 1);
        assert_eq!(notices.current(), "");

        state.set_session(Client::Player, Session::Open);
        attempt();
        assert_eq!(attempts.get(), 1);
        assert_eq!(notices.current(), "roblox is already running.");
    }
}
