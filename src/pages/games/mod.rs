mod join_by_link_row;
pub mod place_link;
mod region_row;
mod servers_group;
pub mod time_since;

use crate::backend;
use crate::components::boxes::{content_width, grid, whole};
use crate::components::choices::{Arrows, Item, choices, item_id};
use crate::components::confirm_dialog::confirm_destruction;
use crate::components::cover::{self, cover, cover_width, covers_across};
use crate::components::motion::{arrives, key_of};
use crate::components::preferences::{preference_group, preference_row, push_button};
use crate::components::style::{self, Emphasis, Look};
use crate::quadra::{Message, act};
use crate::state::{AppState, Client, Game, NextGame, Session};
use iced::advanced::widget::operation::Outcome;
use iced::advanced::widget::{Id, Operation};
use iced::widget::{Column, operation, row, scrollable};
use iced::{Element, Length, Rectangle, Task};
use join_by_link_row::join_by_link_row;
use region_row::preferred_region_row;
use servers_group::servers_group;

const SCROLLER: &str = "games";
const COVERS: &str = "covers";
const DETAILS_COME_DOWN: f32 = -6.0;

#[derive(Default)]
pub struct Games {
    link: String,
    link_problem: Option<&'static str>,
    regions_requested: bool,
    shows_all_servers: bool,
}

#[derive(Debug, Clone)]
pub enum GamesMessage {
    LinkChanged(String),
    JoinByLink,
    ToggleServers,
    Choose {
        cover: usize,
        place_id: u64,
    },
    Chosen {
        cover: usize,
        place_id: u64,
        at: f32,
    },
    Settle(f32),
}

impl Games {
    pub fn shown(&mut self, state: &AppState) {
        if !self.regions_requested {
            self.regions_requested = true;
            backend::load_regions(state);
        }
    }

    pub fn update(&mut self, state: &AppState, message: GamesMessage) -> Task<Message> {
        match message {
            GamesMessage::ToggleServers => self.shows_all_servers = !self.shows_all_servers,
            GamesMessage::Choose { cover, place_id } => {
                return place_of(cover).map(move |at| {
                    Message::Games(GamesMessage::Chosen {
                        cover,
                        place_id,
                        at,
                    })
                });
            }
            GamesMessage::Chosen {
                cover,
                place_id,
                at,
            } => {
                self.shows_all_servers = false;
                state.set_shown_place_id(place_id);
                return place_of(cover)
                    .map(move |now| Message::Games(GamesMessage::Settle(now - at)));
            }
            GamesMessage::Settle(moved) if moved != 0.0 => {
                return operation::scroll_by(
                    SCROLLER,
                    scrollable::AbsoluteOffset { x: 0.0, y: moved },
                );
            }
            GamesMessage::Settle(_) => {}
            GamesMessage::LinkChanged(link) => {
                self.link = link;
                self.link_problem = None;
            }
            GamesMessage::JoinByLink => match place_link::place_id_in(&self.link) {
                Ok(place_id) => {
                    self.link.clear();
                    self.link_problem = None;
                    return Task::done(Message::PlayGame(NextGame::any_server(place_id)));
                }
                Err(problem) => self.link_problem = Some(problem),
            },
        }
        Task::none()
    }

    pub fn view<'a>(&'a self, state: &AppState, look: Look, width: f32) -> Element<'a, Message> {
        let can_join = can_join(state);
        let joining_group = preference_group(look)
            .title("Join a game")
            .push(join_by_link_row(
                &self.link,
                self.link_problem,
                can_join,
                look,
            ))
            .push(preferred_region_row(state, look));
        let games = state.server_history().games();
        let mut parts = vec![whole(joining_group)];
        match state.shown_game() {
            Some(shown) => parts.extend([
                whole(self.covers(state, look, &games, &shown, can_join, width)),
                whole(
                    push_button(look, "Clear history", Emphasis::Normal)
                        .on_press(confirm_clearing()),
                ),
            ]),
            None => parts.push(whole(preference_group(look).push(
                preference_row(look, "No games yet").subtitle("Games you join will show up here."),
            ))),
        }
        scrollable(grid(look, width, parts, false))
            .id(SCROLLER)
            .height(Length::Fill)
            .style(style::scrollbar(look))
            .into()
    }

    fn covers<'a>(
        &self,
        state: &AppState,
        look: Look,
        games: &[Game],
        shown: &Game,
        can_join: bool,
        width: f32,
    ) -> Element<'a, Message> {
        let width = content_width(look, width);
        let across = covers_across(width);
        let each = cover_width(width, across);
        let chosen = games.iter().position(|game| game.id() == shown.id());
        let details_after = chosen.map_or(0, |chosen| chosen / across);
        let mut rows = Column::new().spacing(cover::GAP);
        for (position, games) in games.chunks(across).enumerate() {
            let covers = games
                .iter()
                .map(|game| cover(state, look, game, each, game.id() == shown.id(), can_join));
            rows = rows.push(row(covers).spacing(cover::GAP));
            if position == details_after {
                rows = rows.push(arrives(
                    servers_group(state, shown, can_join, self.shows_all_servers, look),
                    key_of(shown.id()),
                    DETAILS_COME_DOWN,
                ));
            }
        }
        let items = games.iter().enumerate().map(|(position, game)| {
            let row = position / across;
            let details_above = usize::from(row > details_after);
            Item {
                path: vec![row + details_above, position % across],
                press: Some(Message::Games(GamesMessage::Choose {
                    cover: position,
                    place_id: game.latest_place(),
                })),
            }
        });
        choices(look, rows, items.collect(), chosen, Arrows::Move)
            .across(across)
            .named(COVERS)
            .into()
    }
}

fn place_of(cover: usize) -> Task<f32> {
    struct PlaceOf {
        cover: Id,
        found: Option<f32>,
    }

    impl Operation<f32> for PlaceOf {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<f32>)) {
            operate(self);
        }

        fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
            if id == Some(&self.cover) {
                self.found = Some(bounds.y);
            }
        }

        fn finish(&self) -> Outcome<f32> {
            self.found.map_or(Outcome::None, Outcome::Some)
        }
    }

    iced::advanced::widget::operate(PlaceOf {
        cover: item_id(COVERS, cover),
        found: None,
    })
}

fn confirm_clearing() -> Message {
    Message::Alert(confirm_destruction(
        "Clear your game history?".to_owned(),
        "Quadra forgets the games and servers you joined, and their pictures.",
        "Clear",
        act(backend::forget_server_history),
    ))
}

pub fn can_join(state: &AppState) -> bool {
    let is_between_games = matches!(
        state.session(Client::Player),
        Session::Closed | Session::Open
    );
    state.can_start(Client::Player) && !state.busy() && is_between_games
}
