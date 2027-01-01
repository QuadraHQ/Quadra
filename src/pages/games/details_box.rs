use super::time_since::{moment_in_words, starting_a_line};
use crate::backend;
use crate::components::buttons::{quiet_button, symbol_button, text_button};
use crate::components::game_names::{city_of, is_running, shown_name, when_and_where};
use crate::components::play_action::can_join;
use crate::i18n::tr;
use crate::state::{AppState, Client, Game, JoinedServer, NextGame};
use adw::prelude::*;
use gtk::glib;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const NEWEST: usize = 5;

#[derive(Clone, PartialEq)]
struct Situation {
    game: Game,
    is_running: bool,
    can_join: bool,
    shows_all: bool,
}

#[derive(Clone)]
pub struct DetailsBox {
    pub widget: adw::Bin,
    shows_all: Rc<Cell<bool>>,
    shown: Rc<RefCell<Option<Situation>>>,
}

impl DetailsBox {
    pub fn new() -> Self {
        Self {
            widget: adw::Bin::new(),
            shows_all: Rc::default(),
            shown: Rc::default(),
        }
    }

    pub fn show(&self, state: &AppState, game: &Game) {
        let is_another_game = self
            .shown
            .borrow()
            .as_ref()
            .is_none_or(|shown| shown.game.id() != game.id());
        if is_another_game {
            self.shows_all.set(false);
        }
        let situation = Situation {
            game: game.clone(),
            is_running: is_running(state, game),
            can_join: can_join(state),
            shows_all: self.shows_all.get(),
        };
        if self.shown.borrow().as_ref() == Some(&situation) {
            return;
        }
        self.widget
            .set_child(Some(&self.details(state, &situation)));
        self.shown.replace(Some(situation));
    }

    fn details(&self, state: &AppState, situation: &Situation) -> gtk::Box {
        let game = &situation.game;
        let group = adw::PreferencesGroup::builder()
            .title(glib::markup_escape_text(&shown_name(game)))
            .description(glib::markup_escape_text(&if situation.is_running {
                tr!("Playing now").to_owned()
            } else {
                tr!("Played {when}", when = when_and_where(game))
            }))
            .header_suffix(&play_button(state, situation))
            .build();
        let count = game.servers.len();
        let shown = if situation.shows_all { count } else { NEWEST };
        for (place_id, server) in game.servers.iter().take(shown) {
            group.add(&server_row(state, *place_id, server, situation.can_join));
        }

        let details = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(10)
            .css_classes(["box", "filled"])
            .build();
        details.append(&group);
        if count > NEWEST {
            details.append(&self.show_all_button(state, count, situation.shows_all));
        }
        details.append(
            &gtk::Label::builder()
                .label(tr!("Roblox picks a new server if the old one has closed."))
                .css_classes(["dim-label", "small"])
                .xalign(0.0)
                .wrap(true)
                .build(),
        );
        details
    }

    fn show_all_button(&self, state: &AppState, count: usize, shows_all: bool) -> gtk::Button {
        let button = if shows_all {
            quiet_button(tr!("Show fewer"))
        } else {
            quiet_button(&tr!("Show all {count}", count = count))
        };
        let details = self.clone();
        button.connect_clicked(glib::clone!(
            #[strong]
            state,
            move |_| {
                details.shows_all.set(!shows_all);
                if let Some(game) = state.shown_game() {
                    details.show(&state, &game);
                }
            }
        ));
        button
    }
}

fn play_button(state: &AppState, situation: &Situation) -> gtk::Button {
    if situation.is_running {
        let stop = symbol_button("media-playback-stop-symbolic", tr!("Stop"));
        stop.connect_clicked(glib::clone!(
            #[strong]
            state,
            move |_| backend::stop(&state, Client::Player)
        ));
        return stop;
    }
    let play = symbol_button("media-playback-start-symbolic", tr!("Play"));
    play.add_css_class("suggested-action");
    play.set_sensitive(situation.can_join);
    let place_id = situation.game.latest_place();
    play.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| backend::play_game(&state, NextGame::any_server(place_id))
    ));
    play
}

fn server_row(
    state: &AppState,
    place_id: u64,
    server: &JoinedServer,
    can_join: bool,
) -> adw::ActionRow {
    let when = starting_a_line(&moment_in_words(server.joined_at));
    let row = adw::ActionRow::builder().use_markup(false).build();
    match city_of(server) {
        Some(city) => {
            row.set_title(city);
            row.set_subtitle(&when);
        }
        None => row.set_title(&when),
    }
    let rejoin = text_button(tr!("Rejoin"));
    rejoin.set_sensitive(can_join && state.can_choose_server() && !server.job_id.is_empty());
    let job_id = server.job_id.clone();
    rejoin.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| backend::play_game(&state, NextGame::server(place_id, job_id.clone()))
    ));
    row.add_suffix(&rejoin);
    row
}
