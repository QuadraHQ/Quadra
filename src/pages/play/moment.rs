use crate::components::game_names::{is_running, running_game, shown_name, when_and_where};
use crate::components::roblox_status::status_text;
use crate::i18n::tr;
use crate::state::{AppState, Client, Game, Session, StartFailure};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Moment {
    NotInstalled,
    Idle,
    Opening,
    Playing,
    PlayingAnother(Option<Game>),
    Asked { is_answerable: bool },
    Stopping,
    Failed(StartFailure),
}

pub fn moment_of(state: &AppState, game: &Game) -> Moment {
    let is_this = |place_id: u64| game.places.contains(&place_id);
    match state.player_session() {
        Session::Open => {
            let question = state.leaving_question();
            if let Some(question) = question.filter(|question| is_this(question.next.place_id)) {
                return Moment::Asked {
                    is_answerable: question.is_answerable,
                };
            }
            if is_running(state, game) {
                Moment::Playing
            } else if state
                .running_place()
                .is_some_and(|running| is_this(running.place_id))
            {
                Moment::Opening
            } else {
                Moment::PlayingAnother(running_game(state))
            }
        }
        Session::Opening => Moment::Opening,
        Session::Stopping => Moment::Stopping,
        Session::Closed if state.starting_player() => Moment::Opening,
        Session::Closed if !state.roblox_installed() => Moment::NotInstalled,
        Session::Closed => state
            .start_problem()
            .filter(|problem| is_this(problem.place_id))
            .map_or(Moment::Idle, |problem| Moment::Failed(problem.failure)),
    }
}

pub fn what_happens(state: &AppState, game: &Game, moment: &Moment) -> String {
    match moment {
        Moment::NotInstalled | Moment::Idle | Moment::Opening if state.busy() => {
            status_text(state, Client::Player)
        }
        Moment::NotInstalled => tr!("Quadra downloads Roblox, then you can play.").to_owned(),
        Moment::Idle => with_playtime(state, tr!("Played {when}", when = when_and_where(game))),
        Moment::Opening => tr!("Joining a server").to_owned(),
        Moment::Playing => match state.minutes_played() {
            0 => tr!("Playing now").to_owned(),
            minutes => tr!("Playing now, {minutes} min", minutes = minutes),
        },
        Moment::PlayingAnother(Some(other)) => {
            tr!("{game} is running", game = shown_name(other))
        }
        Moment::PlayingAnother(None) => tr!("Roblox is running").to_owned(),
        Moment::Asked { .. } => match running_game(state) {
            Some(running) if running.id() == game.id() => {
                tr!("Leave {game} and join it again?", game = shown_name(game))
            }
            Some(running) => tr!(
                "Leave {running} and play {game}?",
                running = shown_name(&running),
                game = shown_name(game)
            ),
            None => tr!("Close Roblox and play {game}?", game = shown_name(game)),
        },
        Moment::Stopping => tr!("Closing Roblox").to_owned(),
        Moment::Failed(failure) => failure.explanation(),
    }
}

pub fn what_happens_without_game(state: &AppState, client: Client) -> String {
    let is_quiet = !state.busy() && state.session(client) == Session::Closed;
    if client == Client::Player && is_quiet {
        if !state.roblox_installed() {
            return tr!("Quadra downloads Roblox, then you can play.").to_owned();
        }
        let happening = if state.server_history().0.is_empty() {
            tr!("Open Roblox and play something. Your games show up here.")
        } else {
            tr!("Ready to play")
        };
        return with_playtime(state, happening.to_owned());
    }
    status_text(state, client)
}

fn with_playtime(state: &AppState, happening: String) -> String {
    let seconds = state.playtime_seconds();
    if !state.show_playtime() || seconds == 0 {
        return happening;
    }
    let total = match (seconds / 3600, seconds / 60) {
        (0, 0 | 1) => tr!("1 minute in total").to_owned(),
        (0, minutes) => tr!("{minutes} minutes in total", minutes = minutes),
        (1, _) => tr!("1 hour in total").to_owned(),
        (hours, _) => tr!("{hours} hours in total", hours = hours),
    };
    let happening = happening.trim_end_matches('.');
    format!("{happening}, {total}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{
        JoinedServer, LeavingQuestion, NextGame, RunningPlace, ServerHistory, StartProblem,
    };

    fn server(job_id: &str, location: Option<&str>) -> JoinedServer {
        JoinedServer {
            job_id: job_id.to_owned(),
            address: None,
            location: location.map(str::to_owned),
            joined_at: 0,
        }
    }

    fn state_with_two_games() -> (AppState, Game, Game) {
        let state = AppState::default();
        state.set_roblox_installed(true);
        state.pretend_roblox_can_be_played();
        state.set_server_history(
            ServerHistory::default()
                .with_join(1, server("a", Some("Frankfurt, Hesse, DE")))
                .with_join(2, server("b", None))
                .with_join(3, server("c", None))
                .with_game_name(1, "The Forge")
                .with_game_name(3, "Shrine")
                .with_universe(1, 10)
                .with_universe(2, 10),
        );
        let mut games = state.server_history().games();
        let forge = games.pop().unwrap();
        let shrine = games.remove(0);
        (state, forge, shrine)
    }

    fn runs(state: &AppState, place_id: u64, has_joined: bool) {
        state.set_running_place(Some(RunningPlace {
            place_id,
            has_joined,
        }));
    }

    fn says(state: &AppState, game: &Game) -> String {
        what_happens(state, game, &moment_of(state, game))
    }

    #[test]
    fn a_running_game_is_known_by_any_of_its_places() {
        let (state, forge, shrine) = state_with_two_games();
        state.set_player_session(Session::Open);
        runs(&state, 1, true);
        assert_eq!(moment_of(&state, &forge), Moment::Playing);
        runs(&state, 2, true);
        assert_eq!(moment_of(&state, &forge), Moment::Playing);
        assert_eq!(says(&state, &shrine), "The Forge is running");
        state.set_minutes_played(24u32);
        assert_eq!(says(&state, &forge), "Playing now, 24 min");
        state.set_running_place(None::<RunningPlace>);
        assert_eq!(says(&state, &forge), "Roblox is running");
    }

    #[test]
    fn the_question_is_only_shown_with_its_own_game() {
        let (state, forge, shrine) = state_with_two_games();
        state.set_player_session(Session::Open);
        runs(&state, 1, true);
        state.set_leaving_question(Some(LeavingQuestion {
            next: NextGame::any_server(3),
            is_answerable: true,
        }));
        assert_eq!(says(&state, &shrine), "Leave The Forge and play Shrine?");
        assert_eq!(moment_of(&state, &forge), Moment::Playing);
    }

    #[test]
    fn a_click_is_answered_before_anything_is_fetched() {
        let (state, forge, _) = state_with_two_games();
        assert_eq!(moment_of(&state, &forge), Moment::Idle);
        state.set_starting_player(true);
        assert_eq!(moment_of(&state, &forge), Moment::Opening);
    }

    #[test]
    fn a_problem_is_shown_only_with_the_game_it_happened_to() {
        let (state, forge, shrine) = state_with_two_games();
        state.set_start_problem(Some(StartProblem {
            place_id: 2,
            failure: StartFailure::Offline,
        }));
        assert_eq!(
            says(&state, &forge),
            "Couldn't join. You seem to be offline."
        );
        assert_eq!(moment_of(&state, &shrine), Moment::Idle);
    }

    #[test]
    fn without_roblox_the_page_says_what_installing_does() {
        let (state, forge, _) = state_with_two_games();
        state.set_roblox_installed(false);
        assert_eq!(moment_of(&state, &forge), Moment::NotInstalled);
        assert!(says(&state, &forge).starts_with("Quadra downloads Roblox"));
    }

    #[test]
    fn a_game_counts_as_joined_only_once_roblox_says_so() {
        let (state, forge, _) = state_with_two_games();
        state.set_player_session(Session::Open);
        runs(&state, 1, false);
        assert_eq!(moment_of(&state, &forge), Moment::Opening);
        runs(&state, 1, true);
        assert_eq!(moment_of(&state, &forge), Moment::Playing);
    }
}
