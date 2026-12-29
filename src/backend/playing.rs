use crate::main_loop::{idle_once, timeout_once};
use crate::state::{
    AppState, Client, LeavingQuestion, NextGame, Session, StartFailure, StartProblem,
};
use std::cell::Cell;
use std::time::Duration;

const DEAD_AFTER_ASKING: Duration = Duration::from_millis(500);
const MINUTE: Duration = Duration::from_secs(60);

thread_local! {
    static COUNTED_GAME: Cell<u64> = const { Cell::new(0) };
}

pub fn initialize(state: &AppState) {
    state.connect_property_notify("player-session", session_changed);
    state.connect_property_notify("busy", start_the_next_game);
    state.connect_property_notify("shown-place-id", stay);
}

fn session_changed(state: &AppState) {
    match state.player_session() {
        Session::Open => start_counting(state),
        Session::Closed => {
            left_game(state);
            state.set_leaving_question(None);
            start_the_next_game(state);
        }
        Session::Opening | Session::Stopping => {}
    }
}

fn start_the_next_game(state: &AppState) {
    let state = state.clone();
    idle_once(move || {
        if state.busy() || state.player_session() != Session::Closed {
            return;
        }
        if let Some(next) = state.next_game() {
            state.set_next_game(None);
            super::start_game(&state, next);
        }
    });
}

pub fn joined_game(state: &AppState, place_id: u64) {
    let was_in_it = state.has_joined()
        && state.running_place().is_some_and(|running| {
            let history = state.server_history();
            running == place_id
                || history
                    .universe_of(running)
                    .is_some_and(|universe| history.universe_of(place_id) == Some(universe))
        });
    state.set_running_place(place_id);
    state.set_has_joined(true);
    if !was_in_it {
        start_counting(state);
    }
}

pub fn left_game(state: &AppState) {
    state.set_has_joined(false);
    state.set_running_place(None);
}

fn start_counting(state: &AppState) {
    let game = COUNTED_GAME.get() + 1;
    COUNTED_GAME.set(game);
    state.set_minutes_played(0u32);
    count_minutes(state.clone(), game, 1);
}

fn count_minutes(state: AppState, game: u64, minutes: u32) {
    timeout_once(MINUTE, move || {
        if COUNTED_GAME.get() == game && state.player_session() == Session::Open {
            state.set_minutes_played(minutes);
            count_minutes(state, game, minutes + 1);
        }
    });
}

pub fn start_began(state: &AppState, place_id: Option<u64>) {
    state.set_start_problem(None);
    state.set_has_joined(false);
    state.set_running_place(place_id);
    state.set_starting_player(true);
    state.set_can_cancel_start(false);
    let state = state.clone();
    timeout_once(DEAD_AFTER_ASKING, move || state.set_can_cancel_start(true));
}

pub fn start_or_ask(state: &AppState, next: NextGame) {
    if state.player_session() == Session::Open {
        ask(state, next);
    } else {
        super::start_game(state, next);
    }
}

fn ask(state: &AppState, next: NextGame) {
    let question = |is_answerable| LeavingQuestion {
        next: next.clone(),
        is_answerable,
    };
    state.set_leaving_question(question(false));
    let (asked, answerable) = (question(false), question(true));
    let state = state.clone();
    timeout_once(DEAD_AFTER_ASKING, move || {
        if state.leaving_question() == Some(asked) {
            state.set_leaving_question(answerable);
        }
    });
}

pub fn is_shown(state: &AppState, place_id: u64) -> bool {
    state.selected_client() == Client::Player
        && state
            .shown_game()
            .is_some_and(|game| game.places.contains(&place_id))
}

pub fn stay(state: &AppState) {
    state.set_leaving_question(None);
}

pub fn leave_and_play(state: &AppState) {
    let Some(question) = state
        .leaving_question()
        .filter(|question| question.is_answerable)
    else {
        return;
    };
    state.set_leaving_question(None);
    leave_for(state, question.next);
}

pub fn leave_for(state: &AppState, next: NextGame) {
    state.set_next_game(next);
    if state.player_session() == Session::Open {
        super::stop(state, Client::Player);
    } else {
        start_the_next_game(state);
    }
}

pub fn cancel_start(state: &AppState) {
    if state.starting_player() {
        state.set_starting_player(false);
        left_game(state);
    } else {
        super::stop(state, Client::Player);
    }
}

pub fn start_failed(state: &AppState, error: &anyhow::Error) {
    let failure = if is_offline(error) {
        StartFailure::Offline
    } else {
        StartFailure::Failed(format!("{error:#}"))
    };
    eprintln!("Couldn't start Roblox: {error:#}");
    report(state, failure);
}

pub fn crashed(state: &AppState) {
    report(state, StartFailure::Crashed);
}

fn report(state: &AppState, failure: StartFailure) {
    state.set_start_problem(StartProblem {
        place_id: state.running_place(),
        failure,
    });
    left_game(state);
}

pub fn is_offline(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| {
        matches!(
            cause.downcast_ref::<ureq::Error>(),
            Some(ureq::Error::HostNotFound | ureq::Error::ConnectionFailed | ureq::Error::Io(_))
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;

    fn playing(place_id: u64) -> AppState {
        let state = AppState::default();
        state.connect_property_notify("player-session", |state| {
            if state.player_session() == Session::Closed {
                state.set_running_place(None);
                state.set_leaving_question(None);
            }
        });
        state.set_player_session(Session::Open);
        state.set_running_place(place_id);
        state
    }

    fn next(place_id: u64) -> NextGame {
        NextGame {
            place_id,
            job_id: None,
        }
    }

    #[test]
    fn starting_a_game_while_another_runs_asks_first() {
        let state = playing(1);
        start_or_ask(&state, next(2));
        let question = state.leaving_question().unwrap();
        assert_eq!(question.next, next(2));
        assert_eq!(state.player_session(), Session::Open);
    }

    #[test]
    fn a_double_click_cannot_leave_a_game() {
        let state = playing(1);
        start_or_ask(&state, next(2));
        leave_and_play(&state);
        assert_eq!(state.player_session(), Session::Open);
        assert!(state.leaving_question().is_some());
        stay(&state);
        assert!(state.leaving_question().is_none());
    }

    #[test]
    fn choosing_another_game_asks_anew() {
        let state = playing(1);
        start_or_ask(&state, next(2));
        state.set_leaving_question(LeavingQuestion {
            next: next(2),
            is_answerable: true,
        });
        start_or_ask(&state, next(3));
        let question = state.leaving_question().unwrap();
        assert_eq!(question.next, next(3));
        assert!(!question.is_answerable);
    }

    #[test]
    fn a_failed_start_belongs_to_its_game_and_says_why() {
        let state = playing(7);
        let offline = Err::<(), _>(ureq::Error::HostNotFound)
            .context("Couldn't look for updates")
            .unwrap_err();
        start_failed(&state, &offline);
        let problem = state.start_problem().unwrap();
        assert_eq!(problem.place_id, Some(7));
        assert_eq!(problem.failure, StartFailure::Offline);

        start_failed(&state, &anyhow::anyhow!("The runner is broken"));
        assert_eq!(
            state.start_problem().unwrap().failure,
            StartFailure::Failed("The runner is broken".to_owned())
        );
    }

    #[test]
    fn leaving_a_game_inside_roblox_is_noticed() {
        let state = playing(1);
        joined_game(&state, 1);
        state.set_minutes_played(40u32);
        joined_game(&state, 1);
        assert_eq!(state.minutes_played(), 40);
        left_game(&state);
        assert_eq!(state.running_place(), None);
        joined_game(&state, 2);
        assert_eq!(
            (state.running_place(), state.minutes_played()),
            (Some(2), 0)
        );
    }

    #[test]
    fn a_game_waits_until_the_other_has_closed_and_nothing_else_is_going_on() {
        let state = playing(1);
        state.set_busy(true);
        leave_for(&state, next(2));
        assert_eq!(state.next_game(), Some(next(2)));
        assert_eq!(state.player_session(), Session::Stopping);
    }
}
