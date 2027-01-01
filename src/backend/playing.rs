use crate::state::{
    AppState, Client, LeavingQuestion, NextGame, RunningPlace, Session, StartFailure, StartProblem,
};
use gtk::glib;
use std::cell::Cell;
use std::thread::LocalKey;
use std::time::Duration;

const DEAD_AFTER_ASKING: Duration = Duration::from_millis(500);
const CLOSE_AFTER_LEAVING_DELAY: Duration = Duration::from_secs(2);
const MINUTE: Duration = Duration::from_secs(60);

thread_local! {
    static COUNTED_GAME: Cell<u64> = const { Cell::new(0) };
    static STARTED_GAME: Cell<u64> = const { Cell::new(0) };
    static ASKED_QUESTION: Cell<u64> = const { Cell::new(0) };
    static PENDING_CLOSE: Cell<Option<glib::SourceId>> = const { Cell::new(None) };
}

pub fn initialize(state: &AppState) {
    state.connect_properties_notify(&["player-session"], session_changed);
    state.connect_properties_notify(&["busy"], start_the_next_game);
    stay_when_another_game_is_shown(state);
}

fn stay_when_another_game_is_shown(state: &AppState) {
    state.connect_properties_notify(&["shown-place-id"], stay);
}

fn session_changed(state: &AppState) {
    match state.player_session() {
        Session::Open => start_counting(state),
        Session::Closed => {
            cancel_pending_close();
            left_game(state);
            state.set_leaving_question(None::<LeavingQuestion>);
            start_the_next_game(state);
        }
        Session::Opening | Session::Stopping => {}
    }
}

fn start_the_next_game(state: &AppState) {
    let state = state.clone();
    glib::idle_add_local_once(move || {
        if state.busy() || state.player_session() != Session::Closed {
            return;
        }
        if let Some(next) = state.next_game() {
            state.set_next_game(None::<NextGame>);
            super::start_game(&state, next);
        }
    });
}

pub fn joined_game(state: &AppState, place_id: u64) {
    cancel_pending_close();
    let was_in_it = state.running_place().is_some_and(|running| {
        let history = state.server_history();
        let is_same_game = running.place_id == place_id
            || history
                .universe_of(running.place_id)
                .is_some_and(|universe| history.universe_of(place_id) == Some(universe));
        running.has_joined && is_same_game
    });
    state.set_running_place(Some(RunningPlace {
        place_id,
        has_joined: true,
    }));
    if !was_in_it {
        start_counting(state);
    }
}

pub fn left_game(state: &AppState) {
    state.set_running_place(None::<RunningPlace>);
}

pub fn returned_to_app(state: &AppState) {
    left_game(state);
    cancel_pending_close();
    if !state.close_after_leaving() {
        return;
    }
    let state = state.clone();
    let close = glib::timeout_add_local_once(CLOSE_AFTER_LEAVING_DELAY, move || {
        PENDING_CLOSE.take();
        if state.close_after_leaving() {
            super::stop(&state, Client::Player);
        }
    });
    PENDING_CLOSE.set(Some(close));
}

pub fn entering_game() {
    cancel_pending_close();
}

fn cancel_pending_close() {
    if let Some(close) = PENDING_CLOSE.take() {
        close.remove();
    }
}

fn next_number(counter: &'static LocalKey<Cell<u64>>) -> u64 {
    let number = counter.get() + 1;
    counter.set(number);
    number
}

fn start_counting(state: &AppState) {
    let game = next_number(&COUNTED_GAME);
    state.set_minutes_played(0u32);
    count_minutes(state.clone(), game, 1);
}

fn count_minutes(state: AppState, game: u64, minutes: u32) {
    glib::timeout_add_local_once(MINUTE, move || {
        if COUNTED_GAME.get() == game && state.player_session() == Session::Open {
            state.set_minutes_played(minutes);
            count_minutes(state, game, minutes + 1);
        }
    });
}

pub fn start_began(state: &AppState, place_id: Option<u64>) {
    state.set_start_problem(None::<StartProblem>);
    state.set_running_place(place_id.map(|place_id| RunningPlace {
        place_id,
        has_joined: false,
    }));
    state.set_starting_player(true);
    state.set_can_cancel_start(false);
    let start = next_number(&STARTED_GAME);
    let state = state.clone();
    glib::timeout_add_local_once(DEAD_AFTER_ASKING, move || allow_cancelling(&state, start));
}

fn allow_cancelling(state: &AppState, start: u64) {
    if STARTED_GAME.get() == start {
        state.set_can_cancel_start(true);
    }
}

pub fn start_or_ask(state: &AppState, next: NextGame) {
    if state.player_session() == Session::Open {
        ask(state, next);
    } else {
        super::start_game(state, next);
    }
}

fn ask(state: &AppState, next: NextGame) {
    state.set_leaving_question(Some(LeavingQuestion {
        next,
        is_answerable: false,
    }));
    let asked = next_number(&ASKED_QUESTION);
    let state = state.clone();
    glib::timeout_add_local_once(DEAD_AFTER_ASKING, move || allow_answering(&state, asked));
}

fn allow_answering(state: &AppState, asked: u64) {
    if ASKED_QUESTION.get() != asked {
        return;
    }
    if let Some(question) = state.leaving_question() {
        state.set_leaving_question(Some(LeavingQuestion {
            is_answerable: true,
            ..question
        }));
    }
}

pub fn stay(state: &AppState) {
    state.set_leaving_question(None::<LeavingQuestion>);
}

pub fn leave_and_play(state: &AppState) {
    let Some(question) = state
        .leaving_question()
        .filter(|question| question.is_answerable)
    else {
        return;
    };
    state.set_leaving_question(None::<LeavingQuestion>);
    leave_for(state, question.next);
}

pub fn leave_for(state: &AppState, next: NextGame) {
    state.set_next_game(Some(next));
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
    report(state, failure);
}

pub fn crashed(state: &AppState) {
    if state.running_place().is_some() {
        report(state, StartFailure::Crashed);
    }
}

fn report(state: &AppState, failure: StartFailure) {
    match state.running_place() {
        Some(running) => state.set_start_problem(Some(StartProblem {
            place_id: running.place_id,
            failure,
        })),
        None => state.report_error(&failure.explanation()),
    }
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
    use crate::state::{JoinedServer, ServerHistory};
    use anyhow::Context;
    use std::sync::{Mutex, MutexGuard, PoisonError};

    static MAIN_CONTEXT: Mutex<()> = Mutex::new(());

    fn own_main_context() -> MutexGuard<'static, ()> {
        MAIN_CONTEXT.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn playing(place_id: u64) -> AppState {
        let state = AppState::default();
        state.connect_properties_notify(&["player-session"], |state| {
            if state.player_session() == Session::Closed {
                left_game(state);
                state.set_leaving_question(None::<LeavingQuestion>);
            }
        });
        state.set_player_session(Session::Open);
        state.set_running_place(Some(RunningPlace {
            place_id,
            has_joined: false,
        }));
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
        let _main_context = own_main_context();
        let state = playing(1);
        start_or_ask(&state, next(2));
        let question = state.leaving_question().unwrap();
        assert_eq!(question.next, next(2));
        assert_eq!(state.player_session(), Session::Open);
    }

    #[test]
    fn a_question_shows_its_game_even_if_the_recent_games_were_closed() {
        let _main_context = own_main_context();
        let state = playing(1);
        let server = JoinedServer {
            job_id: "a".to_owned(),
            address: None,
            location: None,
            joined_at: 0,
        };
        state.set_server_history(ServerHistory::default().with_join(2, server));
        stay_when_another_game_is_shown(&state);
        assert_eq!(state.picked_game(), None);
        crate::backend::play_game(&state, next(2));
        assert_eq!(state.picked_game().unwrap().latest_place(), 2);
        assert!(state.leaving_question().is_some());
        state.open_recent_games(false);
        assert_eq!(state.picked_game(), None);
        assert!(state.leaving_question().is_none());
    }

    #[test]
    fn a_double_click_cannot_leave_a_game() {
        let _main_context = own_main_context();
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
        let _main_context = own_main_context();
        let state = playing(1);
        start_or_ask(&state, next(2));
        state.set_leaving_question(Some(LeavingQuestion {
            next: next(2),
            is_answerable: true,
        }));
        start_or_ask(&state, next(3));
        let question = state.leaving_question().unwrap();
        assert_eq!(question.next, next(3));
        assert!(!question.is_answerable);
    }

    #[test]
    fn asking_again_about_the_same_game_waits_anew() {
        let _main_context = own_main_context();
        let state = playing(1);
        let is_answerable = || state.leaving_question().unwrap().is_answerable;
        start_or_ask(&state, next(2));
        let first = ASKED_QUESTION.get();
        start_or_ask(&state, next(2));
        allow_answering(&state, first);
        assert!(!is_answerable());
        allow_answering(&state, ASKED_QUESTION.get());
        assert!(is_answerable());
    }

    #[test]
    fn starting_again_waits_anew_before_it_can_be_cancelled() {
        let _main_context = own_main_context();
        let state = AppState::default();
        start_began(&state, Some(1));
        let first = STARTED_GAME.get();
        start_began(&state, Some(1));
        allow_cancelling(&state, first);
        assert!(!state.can_cancel_start());
        allow_cancelling(&state, STARTED_GAME.get());
        assert!(state.can_cancel_start());
    }

    #[test]
    fn a_failed_start_belongs_to_its_game_and_says_why() {
        let _main_context = own_main_context();
        let state = playing(7);
        let offline = Err::<(), _>(ureq::Error::HostNotFound)
            .context("Couldn't look for updates")
            .unwrap_err();
        start_failed(&state, &offline);
        let problem = state.start_problem().unwrap();
        assert_eq!(problem.place_id, 7);
        assert_eq!(problem.failure, StartFailure::Offline);

        let state = playing(7);
        start_failed(&state, &anyhow::anyhow!("The runner is broken"));
        assert_eq!(
            state.start_problem().unwrap().failure,
            StartFailure::Failed("The runner is broken".to_owned())
        );
    }

    #[test]
    fn leaving_a_game_inside_roblox_is_noticed() {
        let _main_context = own_main_context();
        let state = playing(1);
        joined_game(&state, 1);
        state.set_minutes_played(40u32);
        joined_game(&state, 1);
        assert_eq!(state.minutes_played(), 40);
        left_game(&state);
        assert_eq!(state.running_place(), None);
        joined_game(&state, 2);
        let running = RunningPlace {
            place_id: 2,
            has_joined: true,
        };
        assert_eq!(
            (state.running_place(), state.minutes_played()),
            (Some(running), 0)
        );
    }

    fn will_close() -> bool {
        let pending = PENDING_CLOSE.take();
        let is_pending = pending.is_some();
        PENDING_CLOSE.set(pending);
        is_pending
    }

    #[test]
    fn leaving_a_game_closes_roblox_only_when_asked_to() {
        let _main_context = own_main_context();
        let state = playing(1);
        returned_to_app(&state);
        assert!(!will_close());

        state.set_close_after_leaving(true);
        returned_to_app(&state);
        assert!(will_close());
        assert_eq!(state.player_session(), Session::Open);
        cancel_pending_close();
    }

    #[test]
    fn going_to_another_game_keeps_roblox_open() {
        let _main_context = own_main_context();
        let state = playing(1);
        state.set_close_after_leaving(true);
        left_game(&state);
        assert!(!will_close());

        returned_to_app(&state);
        entering_game();
        assert!(!will_close());

        returned_to_app(&state);
        joined_game(&state, 2);
        assert!(!will_close());
    }

    #[test]
    fn a_game_waits_until_the_other_has_closed_and_nothing_else_is_going_on() {
        let _main_context = own_main_context();
        let state = playing(1);
        state.set_busy(true);
        leave_for(&state, next(2));
        assert_eq!(state.next_game(), Some(next(2)));
        assert_eq!(state.player_session(), Session::Stopping);
    }
}
