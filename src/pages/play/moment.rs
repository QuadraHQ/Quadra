use super::play_button::{big_button, play_button};
use super::running_line::under_running_line;
use crate::backend::{self, playing};
use crate::components::cover::{city_of, is_running, shown_name, when_and_where};
use crate::components::focus::Button;
use crate::components::icon::Symbol;
use crate::components::preferences::{body, push_button, symbol_button};
use crate::components::roblox_status::status_text;
use crate::components::sizes::{CONTROL_GAP, MAIN_BUTTON};
use crate::components::style::{self, Emphasis, Look};
use crate::pages::games::can_join;
use crate::quadra::{Message, act};
use crate::state::{AppState, Client, Game, NextGame, Session, StartFailure};
use iced::widget::{Row, container, progress_bar, row, stack};
use iced::{Alignment, Element, Length};

const PROGRESS_WIDTH: f32 = 260.0;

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

pub fn kind_of_moment(state: &AppState, game: &Game) -> std::mem::Discriminant<Moment> {
    std::mem::discriminant(&moment_of(state, game))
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
            } else if state.running_place().is_some_and(is_this) {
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
            .filter(|problem| problem.place_id.is_some_and(is_this))
            .map_or(Moment::Idle, |problem| Moment::Failed(problem.failure)),
    }
}

fn running_game(state: &AppState) -> Option<Game> {
    let place_id = state.running_place()?;
    state
        .server_history()
        .games()
        .into_iter()
        .find(|game| game.places.contains(&place_id))
}

fn what_happens(state: &AppState, game: &Game, moment: &Moment) -> String {
    match moment {
        Moment::NotInstalled if state.busy() => status_text(state, Client::Player),
        Moment::NotInstalled => "Quadra downloads Roblox, then you can play.".to_owned(),
        Moment::Idle if state.busy() => status_text(state, Client::Player),
        Moment::Idle => format!("Played {}", when_and_where(game)),
        Moment::Opening if state.busy() => status_text(state, Client::Player),
        Moment::Opening => "Joining a server".to_owned(),
        Moment::Playing => match state.minutes_played() {
            0 => "Playing now".to_owned(),
            minutes => format!("Playing now, {minutes} min"),
        },
        Moment::PlayingAnother(Some(other)) => format!("{} is running", shown_name(other)),
        Moment::PlayingAnother(None) => "Roblox is running".to_owned(),
        Moment::Asked { .. } => match running_game(state) {
            Some(running) if running.id() == game.id() => {
                format!("Leave {} and join it again?", shown_name(game))
            }
            Some(running) => format!(
                "Leave {} and play {}?",
                shown_name(&running),
                shown_name(game)
            ),
            None => format!("Close Roblox and play {}?", shown_name(game)),
        },
        Moment::Stopping => "Closing Roblox".to_owned(),
        Moment::Failed(failure) => failure.explanation(),
    }
}

pub struct Happening {
    pub line: String,
    pub warns: bool,
    pub is_idle: bool,
}

pub fn happening(state: &AppState, game: &Game) -> Happening {
    let moment = moment_of(state, game);
    Happening {
        line: what_happens(state, game, &moment),
        warns: matches!(moment, Moment::Failed(_)),
        is_idle: moment == Moment::Idle && !state.busy(),
    }
}

pub fn moment_without_game<'a>(
    state: &AppState,
    look: Look,
    client: Client,
) -> (String, Element<'a, Message>) {
    let is_new = client == Client::Player && !state.roblox_installed();
    let line = if is_new && !state.busy() {
        "Quadra downloads Roblox, then you can play.".to_owned()
    } else if client == Client::Player && !state.busy() && state.session(client) == Session::Closed
    {
        "Open Roblox and play something. Your games show up here.".to_owned()
    } else {
        status_text(state, client)
    };
    let is_downloading = state.busy() && state.task_progress() > 0.0;
    let button = if is_downloading {
        download_progress(state, look)
    } else {
        play_button(state, look, client)
    };
    (line, button)
}

fn download_progress<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let share = state.task_progress() as f32;
    let filled = progress_bar(0.0..=1.0, share)
        .length(PROGRESS_WIDTH)
        .girth(look.sized(MAIN_BUTTON))
        .style(style::download(look));
    let percent = body(look, format!("{:.0}%", share * 100.0)).color(look.text);
    stack![filled, container(percent).center(Length::Fill),].into()
}

pub fn buttons<'a>(
    state: &AppState,
    look: Look,
    game: &Game,
    is_over_art: bool,
) -> Element<'a, Message> {
    let place_id = game.latest_place();
    let can_join = can_join(state);
    let start = can_join.then(|| Message::PlayGame(NextGame::any_server(place_id)));
    let grounded = |button: Button<'a>| {
        container(button).style(move |theme| {
            if is_over_art {
                style::over_art(look)(theme)
            } else {
                container::Style::default()
            }
        })
    };
    let quiet = |symbol, label: &str, press: Option<Message>| {
        grounded(
            symbol_button(look, symbol, label.to_owned(), Emphasis::Normal).on_press_maybe(press),
        )
    };
    let plain = |label: String, press: Option<Message>| {
        grounded(push_button(look, label, Emphasis::Normal).on_press_maybe(press))
    };
    let main = |symbol, label, emphasis, press| {
        under_running_line(
            look,
            big_button(look, symbol, label, emphasis, press),
            false,
        )
    };
    let try_again = || {
        main(
            Symbol::Undo,
            "Try again",
            Emphasis::Suggested,
            start.clone(),
        )
    };

    let buttons: Row<'a, Message> = match moment_of(state, game) {
        Moment::NotInstalled if state.busy() && state.task_progress() > 0.0 => {
            row![download_progress(state, look)]
        }
        Moment::NotInstalled => row![play_button(state, look, Client::Player)],
        Moment::Idle if !state.can_start(Client::Player) => {
            row![play_button(state, look, Client::Player)]
        }
        Moment::Idle => row![main(Symbol::PlayFilled, "Play", Emphasis::Suggested, start)].push(
            rejoin(game, can_join).map(|(label, press)| quiet(Symbol::Rejoin, &label, press)),
        ),
        Moment::Opening => row![
            under_running_line(
                look,
                big_button(
                    look,
                    Symbol::PlayFilled,
                    "Opening…",
                    Emphasis::Waiting,
                    None
                ),
                true
            ),
            quiet(
                Symbol::Clear,
                "Cancel",
                Some(if state.can_cancel_start() {
                    act(playing::cancel_start)
                } else {
                    Message::Ignored
                })
            ),
        ],
        Moment::Playing => row![main(
            Symbol::Stop,
            "Stop",
            Emphasis::Outlined,
            Some(act(|state| backend::stop(state, Client::Player)))
        )],
        Moment::Stopping => row![main(Symbol::Stop, "Stopping…", Emphasis::Waiting, None)],
        Moment::PlayingAnother(other) => {
            let back = other.map(|other| {
                let place_id = other.latest_place();
                plain(
                    format!("Back to {}", shown_name(&other)),
                    Some(act(move |state| state.set_shown_place_id(place_id))),
                )
            });
            let stop = back.is_none().then(|| {
                let stop = act(|state| backend::stop(state, Client::Player));
                quiet(Symbol::Stop, "Stop", Some(stop))
            });
            row![main(
                Symbol::PlayFilled,
                "Switch to this game",
                Emphasis::Suggested,
                start
            )]
            .push(back)
            .push(stop)
        }
        Moment::Asked { is_answerable } => {
            let is_same = running_game(state).is_some_and(|running| running.id() == game.id());
            row![
                plain(
                    "Stay".to_owned(),
                    Some(if is_answerable {
                        Message::StayInGame
                    } else {
                        Message::Ignored
                    })
                ),
                main(
                    Symbol::PlayFilled,
                    if is_same { "Rejoin" } else { "Leave and play" },
                    Emphasis::Suggested,
                    can_join.then(|| {
                        if is_answerable {
                            act(playing::leave_and_play)
                        } else {
                            Message::Ignored
                        }
                    })
                ),
            ]
        }
        Moment::Failed(StartFailure::Offline) => row![try_again()],
        Moment::Failed(StartFailure::Crashed | StartFailure::Failed(_)) => row![
            try_again(),
            quiet(
                Symbol::Terminal,
                "Show logs",
                Some(Message::ShowLogs(Client::Player))
            ),
        ],
    };
    buttons
        .spacing(CONTROL_GAP)
        .align_y(Alignment::Center)
        .wrap()
        .into()
}

fn rejoin(game: &Game, can_join: bool) -> Option<(String, Option<Message>)> {
    let (place_id, server) = game.servers.first()?;
    if server.job_id.is_empty() {
        return None;
    }
    let label = match city_of(server) {
        Some(city) => format!("Rejoin {city}"),
        None => "Rejoin last server".to_owned(),
    };
    let (place_id, job_id) = (*place_id, server.job_id.clone());
    let press = can_join.then(|| Message::PlayGame(NextGame::server(place_id, job_id)));
    Some((label, press))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{JoinedServer, LeavingQuestion, ServerHistory, StartProblem};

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
        state.set_can_play(true);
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

    fn says(state: &AppState, game: &Game) -> String {
        what_happens(state, game, &moment_of(state, game))
    }

    #[test]
    fn a_running_game_is_known_by_any_of_its_places() {
        let (state, forge, shrine) = state_with_two_games();
        state.set_player_session(Session::Open);
        state.set_has_joined(true);
        state.set_running_place(1);
        assert_eq!(moment_of(&state, &forge), Moment::Playing);
        state.set_running_place(2);
        assert_eq!(moment_of(&state, &forge), Moment::Playing);
        assert_eq!(says(&state, &shrine), "The Forge is running");
        state.set_minutes_played(24u32);
        assert_eq!(says(&state, &forge), "Playing now, 24 min");
        state.set_running_place(None);
        assert_eq!(says(&state, &forge), "Roblox is running");
    }

    #[test]
    fn the_question_is_only_shown_with_its_own_game() {
        let (state, forge, shrine) = state_with_two_games();
        state.set_player_session(Session::Open);
        state.set_has_joined(true);
        state.set_running_place(1);
        state.set_leaving_question(LeavingQuestion {
            next: NextGame {
                place_id: 3,
                job_id: None,
            },
            is_answerable: true,
        });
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
        state.set_start_problem(StartProblem {
            place_id: Some(2),
            failure: StartFailure::Offline,
        });
        assert_eq!(
            says(&state, &forge),
            "Couldn't join. You seem to be offline."
        );
        assert_eq!(moment_of(&state, &shrine), Moment::Idle);
    }

    #[test]
    fn rejoining_names_the_place_and_needs_a_server() {
        let label = |job_id, location| {
            let game = ServerHistory::default()
                .with_join(1, server(job_id, location))
                .games()
                .remove(0);
            rejoin(&game, true).map(|(label, _)| label)
        };
        assert_eq!(
            label("a", Some("Frankfurt, Hesse, DE")).as_deref(),
            Some("Rejoin Frankfurt")
        );
        assert_eq!(label("a", None).as_deref(), Some("Rejoin last server"));
        assert_eq!(label("", None), None);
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
        state.set_running_place(1);
        assert_eq!(moment_of(&state, &forge), Moment::Opening);
        state.set_has_joined(true);
        assert_eq!(moment_of(&state, &forge), Moment::Playing);
    }
}
