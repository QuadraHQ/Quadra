use crate::i18n::tr;
use crate::pages::games::time_since::time_since;
use crate::state::{AppState, Game, JoinedServer, Session};

const NOTES_IN_ROUND_BRACKETS: [&str; 8] = [
    "upd", "new", "event", "beta", "alpha", "release", "season", "code",
];

pub fn is_running(state: &AppState, game: &Game) -> bool {
    state.player_session() == Session::Open
        && state
            .running_place()
            .is_some_and(|running| running.has_joined && game.places.contains(&running.place_id))
}

pub fn running_game(state: &AppState) -> Option<Game> {
    let running = state.running_place()?;
    state
        .server_history()
        .games()
        .into_iter()
        .find(|game| game.places.contains(&running.place_id))
}

pub fn shown_name(game: &Game) -> String {
    if game.name.is_empty() {
        tr!("Place {id}", id = game.latest_place())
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
        Some(city) => tr!("{when} in {city}", when = when, city = city),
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
}
