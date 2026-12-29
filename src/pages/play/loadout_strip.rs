use crate::backend::loadouts;
use crate::backend::rosemary_tuning::{
    LOADOUT_VARIABLES, count_fixed_by_variables, has_movable_variables,
};
use crate::components::boxes::page_padding;
use crate::components::cover::shown_name;
use crate::components::loadout_chips::loadout_chips;
use crate::components::preferences::{body, push_button, with_tooltip};
use crate::components::sizes::{BUTTON_SIDE, CONTROL_GAP, TAB};
use crate::components::style::{self, Emphasis, Look};
use crate::pages::settings::SettingsMessage;
use crate::quadra::Message;
use crate::state::{AppState, Client};
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::text::Wrapping;
use iced::widget::{container, row, scrollable};
use iced::{Alignment, Element, Length};

pub const HEIGHT: f32 = 52.0;
const NOTE_FITS_FROM: f32 = 640.0;

pub fn loadout_strip<'a>(state: &AppState, look: Look, width: f32) -> Element<'a, Message> {
    let games_own = loadouts::of_shown_game(state);
    let current = loadouts::current(state);
    let is_changed =
        games_own.is_none() && current.as_ref().is_some_and(|current| current.is_changed);
    let chosen = games_own.clone().or(current.map(|current| current.name));
    let names = loadouts::all(state)
        .into_iter()
        .map(|loadout| loadout.name)
        .collect();
    let variables = state.environment_variables();
    let is_fixed = count_fixed_by_variables(&variables, &LOADOUT_VARIABLES) > 0
        && has_movable_variables(&variables);
    let chips = loadout_chips(
        look,
        names,
        chosen.as_deref(),
        games_own.is_some(),
        (!is_fixed).then_some(loadouts::choose_on_play),
    );

    let small_button = |label, press| {
        push_button(look, label, Emphasis::Normal)
            .padding(look.inside(TAB, BUTTON_SIDE))
            .on_press(Message::Settings(press))
    };
    let action: Option<Element<'a, Message>> = if is_fixed {
        Some(with_tooltip(
            look,
            small_button("Turn loadouts on", SettingsMessage::MoveTuningVariables),
            "Environment variables fix some of these. Move them here to use loadouts",
        ))
    } else {
        is_changed.then(|| small_button("Save as new", SettingsMessage::NameNewLoadout).into())
    };
    let note = if state.is_running(Client::Player) {
        "Changes start with your next game".to_owned()
    } else if games_own.is_some() {
        let game = state.shown_game().as_ref().map(shown_name);
        format!("Always for {}", game.unwrap_or_default())
    } else {
        format!("Roblox {}", state.version_of(Client::Player))
    };
    let note = (look.fits(width, NOTE_FITS_FROM) && !is_fixed).then(|| {
        body(look, note)
            .wrapping(Wrapping::None)
            .style(style::dimmed(look))
    });

    let chips = scrollable(
        if is_fixed {
            row![].push(action).push(chips)
        } else {
            row![chips].push(action)
        }
        .spacing(CONTROL_GAP)
        .align_y(Alignment::Center),
    )
    .direction(Direction::Horizontal(Scrollbar::hidden()));
    container(
        row![container(chips).width(Length::Fill)]
            .push(note)
            .spacing(CONTROL_GAP)
            .align_y(Alignment::Center),
    )
    .padding([0.0, page_padding(width)])
    .center_y(HEIGHT)
    .width(Length::Fill)
    .style(style::bar(look))
    .into()
}
