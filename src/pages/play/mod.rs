mod art;
mod art_layers;
mod letter_shadow;
pub mod loadout_strip;
pub mod moment;
mod play_button;
mod readable;
mod running_line;

use crate::backend;
use crate::components::choices::{Arrows, Item, choices};
use crate::components::cover::{self, cover, cover_height, cover_width, covers_across};
use crate::components::icon::{self, Symbol};
use crate::components::large_logo::large_logo;
use crate::components::motion::{SHORT, arrives, arrives_keeping_focus, key_of};
use crate::components::play_action::PlayAction;
use crate::components::preferences::{
    body, icon_button, in_segments, segment, symbol_button, with_tooltip,
};
use crate::components::sizes::{EDGE, ICON_GAP, NARROW_EDGE};
use crate::components::style::{self, Emphasis, Look};
use crate::pages::games::can_join;
use crate::quadra::{Message, act};
use crate::state::{AppState, Art as GameArtOf, Client, Game, PlayBackdrop};
use art::{Art, art_backdrop};
use iced::font::Weight;
use iced::widget::{Column, column, container, row, space, text};
use iced::{Alignment, Element, Font, Length, Size};
use letter_shadow::{Letters, letter_shadow};
use loadout_strip::loadout_strip;
use moment::{Happening, buttons, happening, kind_of_moment, moment_without_game};
use readable::{Behind, CornerSpot, readable};

const NARROW: f32 = 560.0;
const COVERS_FIT_FROM: f32 = 600.0;
const SMALLEST_NAME: f32 = 28.0;
const LARGEST_NAME: f32 = 60.0;
const WIDEST_NAME: f32 = 560.0;
const BUTTONS_RISE: f32 = 4.0;
const NAME_RISES: f32 = 8.0;
const ROOM_BELOW_LETTERS: f32 = 0.18;
const LETTER_WIDTH: f32 = 0.58;
const FILLED_SHARE_OF_TWO_LINES: f32 = 0.85;
const PROBLEM_PADDING: [f32; 2] = [7.0, 13.0];
const NARROW_GAP: f32 = 6.0;
const HERO_GAP: f32 = 14.0;
const ABOVE_COVERS: f32 = 24.0;
const BELOW_COVERS: f32 = 22.0;
const ROOM_WITHOUT_COVERS: f32 = 265.0;
const NAME_LINE: f32 = 1.0;

pub struct PageParts<'a> {
    pub header: Element<'a, Message>,
    pub content: Element<'a, Message>,
    pub backdrop: Option<Element<'a, Message>>,
}

pub fn play_page<'a>(state: &AppState, look: Look, window: Size, page: Size) -> PageParts<'a> {
    let client = state.selected_client();
    let game = (client == Client::Player)
        .then(|| state.shown_game())
        .flatten();
    let art = shown_art(state)
        .filter(|_| game.is_some() && state.play_backdrop() == PlayBackdrop::GameArt);
    let is_over_art = art.is_some();
    let header = header(state, look, page.width, game.is_some(), is_over_art);
    let Some(game) = game else {
        return PageParts {
            header,
            content: without_game(state, look, client, window, page.width),
            backdrop: plain_backdrop(state, look)
                .or_else(|| (page.width >= NARROW).then(|| large_logo(look))),
        };
    };
    let corner = CornerSpot::default();
    let behind = art.as_ref().map(|(_, art)| Behind {
        sample: art.sample.clone(),
        page,
        corner: corner.clone(),
    });
    let content = with_game(state, look, &game, window, page.width, is_over_art);
    PageParts {
        header,
        content: readable(look, content, behind),
        backdrop: match state.play_backdrop() {
            PlayBackdrop::GameArt => match art {
                Some((universe_id, art)) => Some(art_backdrop(Art {
                    game: universe_id,
                    picture: state.shown_art().of(universe_id).unwrap_or(art.cover),
                    corner,
                })),
                None => (page.width >= NARROW).then(|| large_logo(look)),
            },
            PlayBackdrop::Scene | PlayBackdrop::Plain => plain_backdrop(state, look),
        },
    }
}

fn shown_art(state: &AppState) -> Option<(u64, GameArtOf)> {
    let universe_id = state.shown_game()?.universe_id?;
    let art = state.game_art().of(universe_id)?.clone();
    Some((universe_id, art))
}

pub fn shows_game_art(state: &AppState) -> bool {
    state.play_backdrop() == PlayBackdrop::GameArt
        && state.selected_client() == Client::Player
        && shown_art(state).is_some()
}

pub fn covers_the_background(state: &AppState) -> bool {
    state.play_backdrop() == PlayBackdrop::Plain || shows_game_art(state)
}

fn plain_backdrop<'a>(state: &AppState, look: Look) -> Option<Element<'a, Message>> {
    (state.play_backdrop() == PlayBackdrop::Plain).then(|| {
        container(space())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::background(look.window))
            .into()
    })
}

fn header<'a>(
    state: &AppState,
    look: Look,
    width: f32,
    has_game: bool,
    is_over_art: bool,
) -> Element<'a, Message> {
    let is_narrow = !look.fits(width, NARROW);
    let look = Look { is_narrow, ..look };
    let selected = state.selected_client();
    let select = |client| act(move |state| state.set_selected_client(client));
    let clients = row(Client::ALL.map(|client| {
        segment(look, client.short_name(), client == selected)
            .on_press(select(client))
            .into()
    }));
    let items = Client::ALL.iter().enumerate();
    let items = items.map(|(position, &client)| Item::nth(position, select(client)));
    let chosen = Client::ALL.iter().position(|&client| client == selected);
    let clients = choices(
        look.inner(),
        clients,
        items.collect(),
        chosen,
        Arrows::Choose,
    )
    .highlight_slides(SHORT);
    let open_roblox = has_game.then(|| {
        let action = PlayAction::for_client(state, Client::Player);
        let open = (action == PlayAction::Play(Client::Player) && action.is_available(state))
            .then(|| act(backend::play));
        let button = if is_narrow {
            icon_button(look, Symbol::OpenOutside, "Open Roblox", open)
        } else {
            symbol_button(look, Symbol::OpenOutside, "Open Roblox", Emphasis::Flat)
                .on_press_maybe(open)
                .into()
        };
        if is_over_art {
            container(button).style(style::over_art(look)).into()
        } else {
            button
        }
    });
    row![in_segments(look, clients)]
        .push(open_roblox)
        .push(space().width(Length::Fill))
        .spacing(if is_narrow { NARROW_GAP } else { 16.0 })
        .align_y(Alignment::Center)
        .into()
}

fn without_game<'a>(
    state: &AppState,
    look: Look,
    client: Client,
    window: Size,
    width: f32,
) -> Element<'a, Message> {
    let name = hero_name(look, client.home_title().to_owned(), window, width, false);
    let room_below = if window.height >= COVERS_FIT_FROM {
        ROOM_WITHOUT_COVERS
    } else {
        BELOW_COVERS
    };
    let (happening, buttons) = moment_without_game(state, look, client);
    Column::new()
        .push(space().height(Length::Fill))
        .push(
            column![
                name,
                line(look, false, with_playtime(state, happening), false),
                buttons
            ]
            .spacing(HERO_GAP),
        )
        .push(space().height(room_below))
        .padding([0.0, padding_of(width)])
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn hero_name<'a>(
    look: Look,
    name: String,
    window: Size,
    width: f32,
    is_over_art: bool,
) -> container::Container<'a, Message> {
    let widest = (width * if width < NARROW { 0.92 } else { 0.68 }).min(look.sized(WIDEST_NAME));
    let size = size_on_two_lines(name_size_of(look, name_size(window)), &name, widest);
    let name = text(name)
        .size(size)
        .line_height(NAME_LINE)
        .wrapping(text::Wrapping::WordOrGlyph)
        .font(Font {
            weight: Weight::ExtraBold,
            ..look.font
        });
    container(letter_shadow(
        look,
        name,
        is_over_art.then_some(Letters::Name),
    ))
    .max_width(widest)
    .padding(iced::padding::bottom(size * ROOM_BELOW_LETTERS))
}

fn size_on_two_lines(size: f32, name: &str, widest: f32) -> f32 {
    let letters = name.chars().count().max(1) as f32;
    let longest_word = name
        .split_whitespace()
        .map(|word| word.chars().count())
        .max();
    let longest_word = longest_word.unwrap_or(1) as f32;
    let fits = (widest * FILLED_SHARE_OF_TWO_LINES * 2.0 / letters).min(widest / longest_word);
    size.min(fits / LETTER_WIDTH)
}

fn line<'a>(look: Look, warns: bool, content: String, is_over_art: bool) -> Element<'a, Message> {
    let said = body(look, content);
    if warns {
        let warning = row![
            icon::tinted(Symbol::Warning, look.warning),
            said.color(look.text)
        ]
        .spacing(ICON_GAP)
        .align_y(Alignment::Center);
        return if is_over_art {
            container(warning)
                .padding(PROBLEM_PADDING)
                .style(style::problem_over_art(look))
                .into()
        } else {
            warning.into()
        };
    }
    if !is_over_art {
        return said.into();
    }
    let said = said.font(Font {
        weight: Weight::Medium,
        ..look.font
    });
    letter_shadow(look, said, Some(Letters::Line))
}

fn with_playtime(state: &AppState, happening: String) -> String {
    let seconds = state.playtime_seconds();
    let is_shown =
        state.show_playtime() && seconds > 0 && state.selected_client() == Client::Player;
    if is_shown {
        let total = match (seconds / 3600, seconds / 60) {
            (0, 0 | 1) => "1 minute".to_owned(),
            (0, minutes) => format!("{minutes} minutes"),
            (1, _) => "1 hour".to_owned(),
            (hours, _) => format!("{hours} hours"),
        };
        format!("{happening}, {total} in total")
    } else {
        happening
    }
}

fn covers_fit(look: Look, height: f32) -> bool {
    let larger_text = (look.text_scale - 1.0).max(0.0);
    height >= COVERS_FIT_FROM * (1.0 + larger_text / 4.0)
}

fn padding_of(width: f32) -> f32 {
    if width < NARROW { NARROW_EDGE } else { EDGE }
}

fn name_size_of(look: Look, size: f32) -> f32 {
    size * (1.0 + (look.text_scale - 1.0) / 2.0)
}

fn name_size(window: Size) -> f32 {
    (window.width * 0.056)
        .min(window.height * 0.09)
        .clamp(SMALLEST_NAME, LARGEST_NAME)
}

fn with_game<'a>(
    state: &AppState,
    look: Look,
    game: &Game,
    window: Size,
    width: f32,
    is_over_art: bool,
) -> Element<'a, Message> {
    let padding = padding_of(width);
    let inner = width - padding * 2.0;
    let name = hero_name(look, cover::shown_name(game), window, width, is_over_art);
    let name = with_tooltip_of_full_name(look, name, game);

    let Happening {
        line: said,
        warns,
        is_idle,
    } = happening(state, game);
    let said = if is_idle {
        with_playtime(state, said)
    } else {
        said
    };
    let hero = column![
        arrives(
            column![name, line(look, warns, said, is_over_art)].spacing(HERO_GAP),
            key_of(game.id()),
            NAME_RISES,
        ),
        arrives_keeping_focus(
            buttons(state, look, game, is_over_art),
            key_of((game.id(), kind_of_moment(state, game))),
            BUTTONS_RISE,
        ),
    ]
    .spacing(HERO_GAP);
    let covers = (state.show_recent_games() && covers_fit(look, window.height))
        .then(|| recent_games(state, look, game, inner));
    let hero = Column::new()
        .push(space().height(Length::Fill))
        .push(hero)
        .push(covers)
        .spacing(ABOVE_COVERS)
        .padding(iced::padding::horizontal(padding).bottom(BELOW_COVERS))
        .height(Length::Fill);
    Column::new()
        .push(hero)
        .push(
            state
                .show_loadouts()
                .then(|| loadout_strip(state, look, width)),
        )
        .into()
}

fn with_tooltip_of_full_name<'a>(
    look: Look,
    name: container::Container<'a, Message>,
    game: &Game,
) -> Element<'a, Message> {
    if game.name.is_empty() || cover::shown_name(game) == game.name {
        name.into()
    } else {
        with_tooltip(look, name, game.name.clone())
    }
}

fn recent_games<'a>(
    state: &AppState,
    look: Look,
    shown: &Game,
    width: f32,
) -> Element<'a, Message> {
    let across = covers_across(width);
    let each = cover_width(width, across);
    let can_join = can_join(state);
    let games = shown_among(state.server_history().games(), shown, across);
    let covers = games
        .iter()
        .map(|game| cover(state, look, game, each, game.id() == shown.id(), can_join));
    let items = games
        .iter()
        .enumerate()
        .map(|(position, game)| Item::nth(position, cover::choose(game.latest_place())))
        .collect();
    let chosen = games.iter().position(|game| game.id() == shown.id());
    let covers = row(covers).spacing(cover::GAP);
    let covers = choices(look, covers, items, chosen, Arrows::Move);
    container(covers).height(cover_height(look, each)).into()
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
        assert_eq!(name_size(Size::new(360.0, 420.0)), SMALLEST_NAME);
        assert_eq!(name_size(Size::new(2560.0, 1440.0)), LARGEST_NAME);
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

    #[test]
    fn the_name_and_the_line_are_found_behind_the_text() {
        use iced::advanced::Layout;
        use iced::advanced::layout::Limits;
        use iced::advanced::renderer::Headless;
        use iced::advanced::widget::Tree;

        let state = AppState::default();
        let game = Game {
            universe_id: Some(1),
            name: "Grave/Digger".to_owned(),
            places: vec![1],
            servers: Vec::new(),
        };
        let window = Size::new(1200.0, 760.0);
        let headless = iced::Renderer::new(Font::DEFAULT, 14.0.into(), Some("tiny-skia"));
        let renderer = async_io::block_on(headless).unwrap();
        for is_over_art in [true, false] {
            let look = Look::fallback(true);
            let mut page = with_game(&state, look, &game, window, 1116.0, is_over_art);
            let mut tree = Tree::new(&page);
            let limits = Limits::new(Size::ZERO, Size::new(1116.0, 696.0));
            let node = page.as_widget_mut().layout(&mut tree, &renderer, &limits);
            let (name, line) = readable::texts_in(Layout::new(&node)).unwrap();
            assert!(name.height >= 40.0 && name.width > 200.0, "{name:?}");
            assert!(
                line.y >= name.y + name.height && line.height < 40.0,
                "{line:?}"
            );
        }
    }
}
