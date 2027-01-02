use super::game_names::{is_running, shown_name, when_and_where};
use crate::backend;
use crate::components::play_action::can_join;
use crate::i18n::tr;
use crate::pages::games::time_since::starting_a_line;
use crate::state::{AppState, Game, NextGame};
use gtk::prelude::*;
use gtk::{glib, pango};
use std::cell::Cell;
use std::rc::Rc;

pub const NAME_HEIGHT: i32 = 56;

#[derive(Clone)]
pub struct Cover {
    pub widget: gtk::Overlay,
    card: gtk::Button,
    picture: gtk::Picture,
    letter: gtk::Label,
    name: gtk::Label,
    when: gtk::Label,
    labels: gtk::Box,
    play: gtk::Button,
    place_id: Rc<Cell<u64>>,
}

impl Cover {
    pub fn new(state: &AppState, choose: impl Fn(&gtk::Overlay, u64) + 'static) -> Self {
        let picture = gtk::Picture::builder()
            .content_fit(gtk::ContentFit::Cover)
            .can_shrink(true)
            .vexpand(true)
            .build();
        let letter = gtk::Label::builder()
            .css_classes(["letter-tile"])
            .vexpand(true)
            .build();
        let name = one_line("cover-name");
        let when = one_line("cover-when");
        let labels = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .margin_start(11)
            .margin_end(11)
            .margin_top(8)
            .margin_bottom(8)
            .build();
        labels.append(&name);
        labels.append(&when);
        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
        content.append(&picture);
        content.append(&letter);
        content.append(&labels);
        let card = gtk::Button::builder()
            .child(&content)
            .css_classes(["cover"])
            .overflow(gtk::Overflow::Hidden)
            .build();
        let play = gtk::Button::builder()
            .icon_name("media-playback-start-symbolic")
            .tooltip_text(tr!("Play"))
            .css_classes(["suggested-action", "play-on-cover"])
            .halign(gtk::Align::End)
            .valign(gtk::Align::End)
            .margin_end(9)
            .visible(false)
            .build();
        let widget = gtk::Overlay::builder().child(&card).build();
        widget.add_overlay(&play);

        let place_id = Rc::new(Cell::new(0));
        card.connect_clicked(glib::clone!(
            #[weak]
            widget,
            #[strong]
            place_id,
            move |_| choose(&widget, place_id.get())
        ));
        play.connect_clicked(glib::clone!(
            #[strong]
            state,
            #[strong]
            place_id,
            move |_| backend::play_game(&state, NextGame::any_server(place_id.get()))
        ));
        let pointer = gtk::EventControllerMotion::new();
        pointer.connect_enter(glib::clone!(
            #[weak]
            play,
            #[strong]
            state,
            move |_, _, _| play.set_visible(can_join(&state))
        ));
        pointer.connect_leave(glib::clone!(
            #[weak]
            play,
            move |_| play.set_visible(false)
        ));
        widget.add_controller(pointer);

        Self {
            widget,
            card,
            picture,
            letter,
            name,
            when,
            labels,
            play,
            place_id,
        }
    }

    pub fn show(&self, state: &AppState, game: &Game, is_chosen: bool) {
        self.place_id.set(game.latest_place());
        let name = shown_name(game);
        let is_running = is_running(state, game);
        let art = state.game_art();
        let art = game.universe_id.and_then(|universe_id| art.of(universe_id));
        self.picture.set_paintable(art.map(|art| &art.cover));
        self.picture.set_visible(art.is_some());
        self.letter.set_visible(art.is_none());
        self.letter.set_label(&first_letter(&name));
        self.when.set_label(&if is_running {
            tr!("Playing now").to_owned()
        } else {
            starting_a_line(&when_and_where(game))
        });
        set_class(&self.when, "accent", is_running);
        set_class(&self.card, "chosen", is_chosen);
        self.name.set_label(&name);
        self.card
            .set_tooltip_text((name != game.name && !game.name.is_empty()).then_some(&game.name));
        let height = name_height(state);
        self.labels.set_height_request(height - 16);
        self.play.set_margin_bottom(height + 9);
    }
}

pub fn name_height(state: &AppState) -> i32 {
    NAME_HEIGHT * state.text_size() as i32 / 100
}

fn one_line(class: &str) -> gtk::Label {
    gtk::Label::builder()
        .css_classes([class])
        .ellipsize(pango::EllipsizeMode::End)
        .xalign(0.0)
        .build()
}

fn first_letter(name: &str) -> String {
    name.chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string()
}

fn set_class(widget: &impl IsA<gtk::Widget>, class: &str, is_set: bool) {
    if is_set {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}
