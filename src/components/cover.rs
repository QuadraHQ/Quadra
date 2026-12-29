use super::cover_picture::cover_picture;
use super::icon::{self, Symbol};
use super::one_line::one_line;
use super::outlined::outlined;
use super::preferences::with_tooltip;
use super::sizes::{BODY, READING_LINE, SMALL};
use super::style::{self, Emphasis, Look};
use crate::pages::games::time_since::{starting_a_line, time_since};
use crate::quadra::{Message, act};
use crate::state::{AppState, Game, JoinedServer, NextGame, Session};
use iced::font::Weight;
use iced::widget::{button, column, container, hover, text};
use iced::{Element, Font, Length};

pub const GAP: f32 = 14.0;
const NARROWEST: f32 = 178.0;
const NARROWEST_IN_SMALL_WINDOWS: f32 = 150.0;
const SMALL_WINDOW: f32 = 640.0;
const NAME_HEIGHT: f32 = 56.0;
const PICTURE_SHAPE: f32 = 9.0 / 16.0;
const NOTES_IN_ROUND_BRACKETS: [&str; 8] = [
    "upd", "new", "event", "beta", "alpha", "release", "season", "code",
];

pub fn covers_across(width: f32) -> usize {
    let narrowest = if width < SMALL_WINDOW {
        NARROWEST_IN_SMALL_WINDOWS
    } else {
        NARROWEST
    };
    (((width + GAP) / (narrowest + GAP)) as usize).max(1)
}

pub fn cover_width(width: f32, across: usize) -> f32 {
    ((width - GAP * (across - 1) as f32) / across as f32).floor()
}

pub fn cover_height(look: Look, width: f32) -> f32 {
    (width * PICTURE_SHAPE).round() + name_height(look)
}

fn name_height(look: Look) -> f32 {
    look.sized(NAME_HEIGHT)
}

pub fn cover<'a>(
    state: &AppState,
    look: Look,
    game: &Game,
    width: f32,
    is_chosen: bool,
    can_join: bool,
) -> Element<'a, Message> {
    let place_id = game.latest_place();
    let name = shown_name(game);
    let is_running = is_running(state, game);
    let subtitle = if is_running {
        "Playing now".to_owned()
    } else {
        when_and_where(game)
    };
    let picture_height = (width * PICTURE_SHAPE).round();
    let radius = look.radius;
    let art = state.game_art();
    let picture: Element<'a, Message> = match game.universe_id.and_then(|id| art.of(id)) {
        Some(art) => cover_picture(art.cover.clone(), picture_height, radius),
        None => letter_tile(look, &name, picture_height),
    };
    let labels = column![
        one_line(
            name,
            Font {
                weight: Weight::Semibold,
                ..look.font
            },
            look.sized(BODY),
            READING_LINE.into(),
        )
        .fills()
        .color(look.text),
        one_line(
            starting_a_line(&subtitle),
            Font {
                weight: if is_running {
                    Weight::Semibold
                } else {
                    look.font.weight
                },
                ..look.font
            },
            look.sized(SMALL),
            READING_LINE.into(),
        )
        .fills()
        .color(if is_running {
            look.accent_text
        } else {
            look.dimmed
        }),
    ];
    let card = button(column![
        picture,
        container(labels)
            .padding([8, 11])
            .height(name_height(look))
            .clip(true)
    ])
    .padding(0)
    .width(Length::Fill)
    .style(style::cover(look))
    .on_press(choose(place_id));

    let play = button(icon::sized(Symbol::PlayFilled, look.on_accent, 18.0))
        .padding(9)
        .style(style::emphasized(look, Emphasis::Suggested))
        .on_press_maybe(can_join.then(|| Message::PlayGame(NextGame::any_server(place_id))));
    let play_on_hover = container(with_tooltip(look, play, "Play"))
        .padding(iced::padding::right(9).bottom(name_height(look) + 9.0))
        .align_right(Length::Fill)
        .align_bottom(picture_height + name_height(look));

    let card: Element<'a, Message> = if can_join {
        hover(card, play_on_hover)
    } else {
        card.into()
    };
    outlined(look, container(card).width(width), is_chosen)
}

fn letter_tile<'a>(look: Look, name: &str, height: f32) -> Element<'a, Message> {
    let letter = name
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    container(
        text(letter)
            .font(Font {
                weight: Weight::Bold,
                ..look.font
            })
            .size(height * 0.45)
            .color(look.dimmed),
    )
    .center_x(Length::Fill)
    .center_y(height)
    .style(style::letter_tile(look))
    .into()
}

pub fn choose(place_id: u64) -> Message {
    act(move |state| state.set_shown_place_id(place_id))
}

pub fn is_running(state: &AppState, game: &Game) -> bool {
    state.player_session() == Session::Open
        && state.has_joined()
        && state
            .running_place()
            .is_some_and(|place_id| game.places.contains(&place_id))
}

pub fn shown_name(game: &Game) -> String {
    if game.name.is_empty() {
        format!("Place {}", game.latest_place())
    } else {
        tidy_name(&game.name)
    }
}

pub fn city_of(server: &JoinedServer) -> Option<&str> {
    let location = server.location.as_deref()?;
    let city = location.split(',').next()?.trim();
    (!city.is_empty()).then_some(city)
}

pub fn when_and_where(game: &Game) -> String {
    let Some((_, server)) = game.servers.first() else {
        return String::new();
    };
    let when = time_since(server.joined_at);
    match city_of(server) {
        Some(city) => format!("{when} in {city}"),
        None => when,
    }
}

pub fn tidy_name(name: &str) -> String {
    let without_notes = without_brackets(
        &without_brackets(name, '[', ']', |_| true),
        '(',
        ')',
        |note| {
            let note = note.to_lowercase();
            NOTES_IN_ROUND_BRACKETS
                .iter()
                .any(|word| note.contains(word))
        },
    );
    let letters: String = without_notes
        .chars()
        .filter(|&character| !is_pictogram(character))
        .collect();
    let tidy = letters
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|character: char| " -|:•~".contains(character))
        .to_owned();
    if tidy.chars().any(char::is_alphanumeric) {
        tidy
    } else {
        name.trim().to_owned()
    }
}

fn without_brackets(
    name: &str,
    opening: char,
    closing: char,
    is_dropped: impl Fn(&str) -> bool,
) -> String {
    let mut kept = String::with_capacity(name.len());
    let mut rest = name;
    while let Some((before, after)) = rest.split_once(opening) {
        let Some((inside, following)) = after.split_once(closing) else {
            break;
        };
        kept.push_str(before);
        if is_dropped(inside) {
            kept.push(' ');
        } else {
            kept.extend([opening]);
            kept.push_str(inside);
            kept.extend([closing]);
        }
        rest = following;
    }
    kept.push_str(rest);
    kept
}

fn is_pictogram(character: char) -> bool {
    matches!(
        character,
        '\u{1f000}'..='\u{1faff}'
            | '\u{2300}'..='\u{23ff}'
            | '\u{2600}'..='\u{27bf}'
            | '\u{2b00}'..='\u{2bff}'
            | '\u{fe0f}'
            | '\u{200d}'
            | '\u{20e3}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_shown_without_update_notes() {
        for (name, tidy) in [
            ("The Forge [🎄] ", "The Forge"),
            ("[UPD] Demonology 🕯️", "Demonology"),
            ("[❄️ XMAS] Grimwilds", "Grimwilds"),
            ("Tower (UPDATE 3) Defense", "Tower Defense"),
            ("Bee Swarm (Classic)", "Bee Swarm (Classic)"),
            ("Flex Your FPS And Ping!", "Flex Your FPS And Ping!"),
            ("Broken [bracket", "Broken [bracket"),
            ("東京 Tokyo", "東京 Tokyo"),
            ("[🎄]", "[🎄]"),
            ("🎄🎄", "🎄🎄"),
        ] {
            assert_eq!(tidy_name(name), tidy, "{name}");
        }
    }

    #[test]
    fn covers_fill_the_row_without_getting_too_narrow() {
        assert_eq!(covers_across(1060.0), 5);
        assert_eq!(covers_across(660.0), 3);
        assert_eq!(covers_across(328.0), 2);
        assert_eq!(covers_across(100.0), 1);
        for width in [660.0, 1060.0, 1800.0] {
            assert!(cover_width(width, covers_across(width)) >= NARROWEST);
        }
    }
}
