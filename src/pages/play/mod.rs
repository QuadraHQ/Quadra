mod art;
mod header;
mod hero_buttons;
mod loadout_strip;
mod moment;
mod readable;

use crate::components::cover_grid::{CoverGrid, covers_across};
use crate::components::game_names::shown_name;
use crate::components::look::{Look, PROPERTIES_THAT_DECIDE_LOOK};
use crate::components::measured::Measured;
use crate::components::play_action::PROPERTIES_THAT_DECIDE_PLAY_ACTION;
use crate::components::roblox_status::PROPERTIES_THAT_DECIDE_STATUS;
use crate::components::tabs::PageParts;
use crate::state::{AppState, Art, Client, Game, PlayBackdrop};
use art::GameArtBackdrop;
use gtk::prelude::*;
use gtk::{glib, pango};
use hero_buttons::HeroButtons;
use loadout_strip::loadout_strip;
use moment::{Moment, moment_of, what_happens, what_happens_without_game};
use readable::{Behind, readable_inks};
use std::cell::Cell;
use std::rc::Rc;

const NARROW: i32 = 560;
const COVERS_FIT_FROM: i32 = 600;
const SMALLEST_NAME: f64 = 28.0;
const LARGEST_NAME: f64 = 60.0;
const WIDEST_NAME: f64 = 560.0;
const LETTER_WIDTH: f64 = 0.58;
const FILLED_SHARE_OF_TWO_LINES: f64 = 0.85;
const HERO_GAP: i32 = 14;
const ABOVE_COVERS: i32 = 24;
const BELOW_COVERS: i32 = 22;
const ROOM_WITHOUT_COVERS: i32 = 265;
const EDGE: i32 = 28;
const NARROW_EDGE: i32 = 16;
const TITLE_BAR_HEIGHT: i32 = 64;
const SIDE_BAR_WIDTH: i32 = 84;
const PROPERTIES_THAT_DECIDE_HERO: [&str; 12] = [
    "server-history",
    "shown-place-id",
    "running-place",
    "minutes-played",
    "leaving-question",
    "start-problem",
    "starting-player",
    "can-cancel-start",
    "playtime-seconds",
    "show-playtime",
    "show-recent-games",
    "show-loadouts",
];
pub const PROPERTIES_THAT_DECIDE_BACKDROP: [&str; 6] = [
    "play-backdrop",
    "game-art",
    "shown-art",
    "shown-place-id",
    "server-history",
    "selected-client",
];

pub struct PlayPage {
    pub parts: PageParts,
    pub backdrop: gtk::Widget,
}

struct Play {
    state: AppState,
    art: GameArtBackdrop,
    plain: gtk::Box,
    hero: gtk::Box,
    name: gtk::Label,
    line: gtk::Label,
    warning: gtk::Image,
    said: gtk::Box,
    buttons: HeroButtons,
    covers: CoverGrid,
    strip: gtk::Box,
    size: Cell<(i32, i32)>,
}

pub fn play_page(state: &AppState) -> PlayPage {
    let play = Rc::new(Play::new(state));

    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.append(&play.hero);
    content.append(&play.strip);
    let measured = Measured::new(
        &content,
        glib::clone!(
            #[strong]
            play,
            move |width, height| {
                play.size.set((width, height));
                play.show();
            }
        ),
    );

    let backdrop = gtk::Overlay::builder()
        .child(&play.art)
        .can_target(false)
        .build();
    backdrop.add_overlay(&play.plain);

    let decided_by: Vec<&str> = PROPERTIES_THAT_DECIDE_HERO
        .into_iter()
        .chain(PROPERTIES_THAT_DECIDE_STATUS)
        .chain(PROPERTIES_THAT_DECIDE_PLAY_ACTION)
        .chain(PROPERTIES_THAT_DECIDE_BACKDROP)
        .chain(PROPERTIES_THAT_DECIDE_LOOK)
        .collect();
    let decided_by = without_repeats(decided_by);
    state.follow_properties(&decided_by, move |_| play.show());

    PlayPage {
        parts: PageParts {
            header: header::header(state).upcast(),
            content: measured.upcast(),
        },
        backdrop: backdrop.upcast(),
    }
}

fn without_repeats(mut properties: Vec<&str>) -> Vec<&str> {
    properties.sort_unstable();
    properties.dedup();
    properties
}

pub fn shown_art(state: &AppState) -> Option<(u64, Art)> {
    if state.play_backdrop() != PlayBackdrop::GameArt || state.selected_client() != Client::Player {
        return None;
    }
    let universe_id = state.shown_game()?.universe_id?;
    Some((universe_id, state.game_art().of(universe_id)?.clone()))
}

pub fn covers_the_background(state: &AppState) -> bool {
    state.play_backdrop() == PlayBackdrop::Plain || shown_art(state).is_some()
}

impl Play {
    fn new(state: &AppState) -> Self {
        let name = gtk::Label::builder()
            .css_classes(["hero-name"])
            .xalign(0.0)
            .halign(gtk::Align::Start)
            .wrap(true)
            .wrap_mode(pango::WrapMode::WordChar)
            .natural_wrap_mode(gtk::NaturalWrapMode::Word)
            .lines(2)
            .ellipsize(pango::EllipsizeMode::End)
            .build();
        let line = gtk::Label::builder()
            .css_classes(["hero-line"])
            .xalign(0.0)
            .wrap(true)
            .build();
        let warning = gtk::Image::builder()
            .icon_name("quadra-warning-symbolic")
            .pixel_size(18)
            .css_classes(["warning"])
            .build();
        let said = gtk::Box::builder()
            .spacing(8)
            .halign(gtk::Align::Start)
            .build();
        said.append(&warning);
        said.append(&line);

        let buttons = HeroButtons::new();
        let covers = CoverGrid::new();
        covers.set_margin_top(ABOVE_COVERS - HERO_GAP);
        let hero = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(HERO_GAP)
            .vexpand(true)
            .valign(gtk::Align::End)
            .build();
        hero.append(&name);
        hero.append(&said);
        hero.append(&buttons.widget);
        hero.append(&covers);

        Self {
            state: state.clone(),
            art: GameArtBackdrop::new(),
            plain: gtk::Box::builder().css_classes(["theme-backdrop"]).build(),
            hero,
            name,
            line,
            warning,
            said,
            buttons,
            covers,
            strip: loadout_strip(state),
            size: Cell::new((800, 600)),
        }
    }

    fn show(&self) {
        let state = &self.state;
        let game = (state.selected_client() == Client::Player)
            .then(|| state.shown_game())
            .flatten();
        let art = shown_art(state);
        let (width, height) = self.size.get();
        let edge = if width < NARROW { NARROW_EDGE } else { EDGE };
        self.hero.set_margin_start(edge);
        self.hero.set_margin_end(edge);

        let covers_fit = height + TITLE_BAR_HEIGHT >= COVERS_FIT_FROM;
        self.show_words(game.as_ref(), art.is_some(), width, height);
        self.buttons.show(state, game.as_ref());
        self.show_covers(
            game.as_ref()
                .filter(|_| covers_fit && state.show_recent_games()),
            width - 2 * edge,
        );
        self.strip
            .set_visible(game.is_some() && state.show_loadouts());
        self.hero
            .set_margin_bottom(if game.is_none() && covers_fit {
                ROOM_WITHOUT_COVERS
            } else {
                BELOW_COVERS
            });
        self.show_backdrop(art);
    }

    fn show_words(&self, game: Option<&Game>, is_over_art: bool, width: i32, height: i32) {
        let state = &self.state;
        let name = match game {
            Some(game) => shown_name(game),
            None => state.selected_client().home_title().to_owned(),
        };
        let share = if width < NARROW { 0.92 } else { 0.68 };
        let scale = f64::from(state.text_size()) / 100.0;
        let widest = (f64::from(width) * share).min(WIDEST_NAME * scale);
        let window = (width + SIDE_BAR_WIDTH, height + TITLE_BAR_HEIGHT);
        let size = name_size(window) * (1.0 + (scale - 1.0) / 2.0);
        let size = size_on_two_lines(size, &name, widest);
        self.name.set_label(&name);
        self.name.set_attributes(Some(&hero_attributes(size)));
        self.name
            .set_max_width_chars((widest / (size * LETTER_WIDTH)).round().max(1.0) as i32);

        let moment = game.map(|game| moment_of(state, game));
        let said = match (game, &moment) {
            (Some(game), Some(moment)) => what_happens(state, game, moment),
            _ => what_happens_without_game(state, state.selected_client()),
        };
        let warns = matches!(moment, Some(Moment::Failed(_)));
        self.line.set_label(&said);
        self.warning.set_visible(warns);
        self.said.set_css_classes(if warns && is_over_art {
            &["problem-on-picture"]
        } else {
            &[]
        });
    }

    fn show_covers(&self, shown: Option<&Game>, width: i32) {
        self.covers.set_visible(shown.is_some());
        let Some(shown) = shown else {
            return;
        };
        let games = shown_among(
            self.state.server_history().games(),
            shown,
            covers_across(width),
        );
        let state = self.state.clone();
        self.covers
            .show(&self.state, &games, Some(shown.id()), move |_, place_id| {
                state.set_shown_place_id(place_id);
            });
    }

    fn show_backdrop(&self, art: Option<(u64, Art)>) {
        self.plain
            .set_visible(self.state.play_backdrop() == PlayBackdrop::Plain);
        self.art.set_visible(art.is_some());
        let look = Look::of(&self.state);
        for label in [&self.name, &self.line] {
            if art.is_some() {
                label.add_css_class("on-picture");
            } else {
                label.remove_css_class("on-picture");
            }
        }
        let Some((universe_id, art)) = art else {
            return;
        };
        let large = self
            .state
            .shown_art()
            .filter(|shown| shown.universe_id == universe_id)
            .map(|shown| shown.picture);
        self.art
            .show(universe_id, large.as_ref().unwrap_or(&art.cover));

        let bounds = |label: &gtk::Label| label.compute_bounds(&self.art);
        if let (Some(name), Some(line)) = (bounds(&self.name), bounds(&self.line)) {
            let behind = Behind {
                sample: &art.sample,
                page: (self.art.width() as f32, self.art.height() as f32),
                name,
                line,
            };
            self.art
                .set_corner(Some(readable_inks(&behind, &look).shade));
        }
    }
}

fn hero_attributes(size: f64) -> pango::AttrList {
    let attributes = pango::AttrList::new();
    attributes.insert(pango::AttrSize::new_size_absolute(
        (size * f64::from(pango::SCALE)) as i32,
    ));
    attributes.insert(pango::AttrInt::new_weight(pango::Weight::Ultrabold));
    attributes.insert(pango::AttrFloat::new_line_height(1.0));
    attributes
}

fn name_size((width, height): (i32, i32)) -> f64 {
    (f64::from(width) * 0.056)
        .min(f64::from(height) * 0.09)
        .clamp(SMALLEST_NAME, LARGEST_NAME)
}

fn size_on_two_lines(size: f64, name: &str, widest: f64) -> f64 {
    let letters = name.chars().count().max(1) as f64;
    let longest_word = name
        .split_whitespace()
        .map(|word| word.chars().count())
        .max()
        .unwrap_or(1) as f64;
    let fits = (widest * FILLED_SHARE_OF_TWO_LINES * 2.0 / letters).min(widest / longest_word);
    size.min(fits / LETTER_WIDTH)
}

fn shown_among(mut games: Vec<Game>, shown: &Game, across: usize) -> Vec<Game> {
    let position = games.iter().position(|game| game.id() == shown.id());
    if let Some(position) = position.filter(|&position| position >= across) {
        games.swap(position, across - 1);
    }
    games.truncate(across);
    games
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_fit_small_and_large_windows() {
        assert_eq!(name_size((360, 420)), SMALLEST_NAME);
        assert_eq!(name_size((2560, 1440)), LARGEST_NAME);
    }

    #[test]
    fn the_shown_game_is_always_among_the_covers() {
        let game = |place_id| Game {
            universe_id: None,
            name: String::new(),
            places: vec![place_id],
            servers: Vec::new(),
        };
        let games: Vec<Game> = (1..=8).map(game).collect();
        let places = |shown| -> Vec<u64> {
            shown_among(games.clone(), &game(shown), 5)
                .iter()
                .map(Game::latest_place)
                .collect()
        };
        assert_eq!(places(2), [1, 2, 3, 4, 5]);
        assert_eq!(places(7), [1, 2, 3, 4, 7]);
    }

    #[test]
    fn long_names_get_smaller_instead_of_being_cut() {
        assert_eq!(size_on_two_lines(60.0, "Grave/Digger", 560.0), 60.0);
        let long = "The Extremely Long Name of a Very Popular Experience";
        let size = size_on_two_lines(60.0, long, 560.0);
        assert!(size < 40.0 && size > 24.0);
        assert!(size_on_two_lines(60.0, "Supercalifragilistic", 330.0) < 30.0);
    }
}
