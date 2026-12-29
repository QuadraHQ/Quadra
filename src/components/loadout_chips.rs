use super::choices::{Arrows, Item, choices};
use super::icon::Symbol;
use super::motion::SHORT;
use super::preferences::{tab_with_symbol, with_tooltip};
use super::style::Look;
use crate::backend::loadouts;
use crate::quadra::{Message, act};
use crate::state::AppState;
use iced::Element;
use iced::widget::row;

const CHIP_GAP: f32 = 8.0;

pub fn loadout_chips<'a>(
    look: Look,
    names: Vec<String>,
    chosen: Option<&str>,
    is_pinned: bool,
    choose: Option<fn(&AppState, &str)>,
) -> Element<'a, Message> {
    let press = |name: &str| {
        let name = name.to_owned();
        choose.map(|choose| act(move |state| choose(state, &name)))
    };
    let at = names.iter().position(|name| Some(name.as_str()) == chosen);
    let items = names
        .iter()
        .enumerate()
        .map(|(position, name)| Item {
            path: vec![position],
            press: press(name),
        })
        .collect();
    let chips = names.iter().enumerate().map(|(position, name)| {
        let is_chosen = Some(position) == at;
        let symbol = if is_chosen && is_pinned {
            Symbol::Pinned
        } else {
            symbol_of(name)
        };
        let chip =
            tab_with_symbol(look, symbol, name.clone(), is_chosen).on_press_maybe(press(name));
        match loadouts::what_it_does(name) {
            Some(explanation) => with_tooltip(look, chip, explanation),
            None => chip.into(),
        }
    });
    let chips = row(chips).spacing(CHIP_GAP);
    let chips: Element<'a, Message> = if look.is_narrow {
        chips.wrap().vertical_spacing(CHIP_GAP).into()
    } else {
        chips.into()
    };
    choices(look, chips, items, at, Arrows::Move)
        .highlight_slides(SHORT)
        .into()
}

fn symbol_of(loadout: &str) -> Symbol {
    match loadout {
        "Competitive" => Symbol::Crosshair,
        "Balanced" => Symbol::Scales,
        "Pretty" => Symbol::Brush,
        _ => Symbol::User,
    }
}
