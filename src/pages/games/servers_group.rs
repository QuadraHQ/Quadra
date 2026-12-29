use super::GamesMessage;
use super::time_since::{moment_in_words, starting_a_line};
use crate::backend;
use crate::components::cover::{city_of, is_running, shown_name, when_and_where};
use crate::components::icon::Symbol;
use crate::components::preferences::{
    PreferenceRow, caption, preference_group, preference_row, push_button, quiet_button,
    symbol_button,
};
use crate::components::style::{Emphasis, Look};
use crate::quadra::{Message, act};
use crate::state::{AppState, Client, Game, JoinedServer, NextGame};
use iced::Element;

const NEWEST: usize = 5;

pub fn servers_group<'a>(
    state: &AppState,
    game: &Game,
    can_join: bool,
    shows_all: bool,
    look: Look,
) -> Element<'a, Message> {
    let is_playing = is_running(state, game);
    let place_id = game.latest_place();
    let play = if is_playing {
        symbol_button(look, Symbol::Stop, "Stop", Emphasis::Normal)
            .on_press(act(|state| backend::stop(state, Client::Player)))
    } else {
        symbol_button(look, Symbol::PlayFilled, "Play", Emphasis::Suggested)
            .on_press_maybe(can_join.then(|| Message::PlayGame(NextGame::any_server(place_id))))
    };
    let count = game.servers.len();
    let shown = if shows_all { count } else { count.min(NEWEST) };
    let rows = game.servers[..shown]
        .iter()
        .map(|(place_id, server)| server_row(look, *place_id, server, can_join));
    let more = (count > NEWEST).then(|| {
        let label = if shows_all {
            "Show fewer".to_owned()
        } else {
            format!("Show all {count}")
        };
        quiet_button(look, None, label).on_press(Message::Games(GamesMessage::ToggleServers))
    });
    preference_group(look)
        .filled()
        .title(shown_name(game))
        .description(if is_playing {
            "Playing now".to_owned()
        } else {
            format!("Played {}", when_and_where(game))
        })
        .header_suffix(play)
        .extend(rows)
        .push_maybe(more)
        .push_plain(caption(
            look,
            "Roblox picks a new server if the old one has closed.",
        ))
        .into()
}

fn server_row<'a>(
    look: Look,
    place_id: u64,
    server: &JoinedServer,
    can_join: bool,
) -> PreferenceRow<'a> {
    let when = starting_a_line(&moment_in_words(server.joined_at));
    let row = match city_of(server) {
        Some(city) => preference_row(look, city.to_owned()).subtitle(when),
        None => preference_row(look, when),
    };
    let job_id = server.job_id.clone();
    let can_rejoin = can_join && !job_id.is_empty();
    row.suffix(
        push_button(look, "Rejoin", Emphasis::Normal).on_press_maybe(
            can_rejoin.then(|| Message::PlayGame(NextGame::server(place_id, job_id))),
        ),
    )
}
