use super::tuning::fixed_row;
use crate::backend::loadouts::{self, Current};
use crate::backend::rosemary_tuning::LOADOUT_VARIABLES;
use crate::components::confirm_dialog::confirm_destruction;
use crate::components::cover::shown_name;
use crate::components::fields::{field, list};
use crate::components::focus::chooser;
use crate::components::icon::Symbol;
use crate::components::loadout_chips::loadout_chips;
use crate::components::motion::appears;
use crate::components::preferences::{
    PreferenceRow, body, caption, icon_button, preference_group, preference_row, push_button,
    searchable,
};
use crate::components::sizes::CONTROL_GAP;
use crate::components::style::{self, Emphasis, Look};
use crate::pages::settings::{Naming, Settings, SettingsMessage};
use crate::quadra::{Message, act};
use crate::state::{AppState, Client};
use iced::widget::{column, row, space};
use iced::{Alignment, Element, Length, Vector};

pub const NAME_FIELD: &str = "loadout-name";
const COMES_FROM: Vector = Vector::new(6.0, 0.0);
const SAME_AS_OTHERS: &str = "Same as other games";
const LOADOUT_LIST_WIDTH: f32 = 200.0;
const NAME_WIDTH: f32 = 180.0;

pub fn loadout_group<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
) -> Element<'a, Message> {
    let current = loadouts::current(state);
    let own = current
        .as_ref()
        .filter(|current| !loadouts::is_built_in(&current.name));
    let is_running = state.is_running(Client::Player);
    let names = loadouts::all(state)
        .into_iter()
        .map(|loadout| loadout.name)
        .collect();
    let chips = loadout_chips(
        look,
        names,
        current.as_ref().map(|current| current.name.as_str()),
        false,
        Some(loadouts::apply),
    );
    let actions = match &settings.naming {
        Some(naming) => name_loadout(settings, naming, look),
        None => row![]
            .push(
                current
                    .as_ref()
                    .is_none_or(|current| current.is_changed)
                    .then(|| changed(current.as_ref(), look)),
            )
            .push(own.map(|own| rename_and_remove(&own.name, look)))
            .spacing(CONTROL_GAP)
            .align_y(Alignment::Center)
            .into(),
    };
    let choosing: Element<'a, Message> = if look.is_narrow {
        column![chips, actions].spacing(CONTROL_GAP).into()
    } else {
        row![chips, space().width(Length::Fill), actions]
            .spacing(CONTROL_GAP)
            .align_y(Alignment::Center)
            .into()
    };

    preference_group(look)
        .filled()
        .title("Loadout")
        .description(if is_running {
            "Changes start with your next game."
        } else {
            "Saves your graphics and speed choices. Processor settings stay as they are."
        })
        .push(searchable(
            choosing,
            "Loadout Competitive Balanced Pretty save rename remove",
        ))
        .push_maybe(
            current
                .as_ref()
                .and_then(|current| loadouts::what_it_does(&current.name))
                .map(|does| caption(look, does)),
        )
        .push_maybe(
            settings
                .naming_problem
                .map(|problem| body(look, problem).style(style::colored(look.destructive))),
        )
        .push_maybe(game_row(state, current.as_ref(), look))
        .push_maybe(fixed_row(state, look, &LOADOUT_VARIABLES))
        .into()
}

fn changed<'a>(current: Option<&Current>, look: Look) -> Element<'a, Message> {
    let save_as_new = push_button(look, "Save as new", Emphasis::Normal)
        .on_press(Message::Settings(SettingsMessage::NameNewLoadout));
    let Some(current) = current else {
        return save_as_new.into();
    };
    let name = current.name.clone();
    let saved = name.clone();
    let save = (!loadouts::is_built_in(&name)).then(|| {
        push_button(look, "Save", Emphasis::Normal)
            .on_press(act(move |state| loadouts::save(state, &saved)))
    });
    row![
        body(look, format!("{name}, changed")).style(style::dimmed(look)),
        push_button(look, "Put back", Emphasis::Normal)
            .on_press(act(move |state| loadouts::apply(state, &name))),
    ]
    .push(save)
    .push(save_as_new)
    .spacing(CONTROL_GAP)
    .align_y(Alignment::Center)
    .into()
}

fn rename_and_remove<'a>(name: &str, look: Look) -> Element<'a, Message> {
    let removed = name.to_owned();
    row![
        push_button(look, "Rename", Emphasis::Normal).on_press(Message::Settings(
            SettingsMessage::RenameLoadout(name.to_owned())
        )),
        icon_button(
            look,
            Symbol::Trash,
            "Remove this loadout",
            Some(Message::Alert(confirm_destruction(
                format!("Remove the loadout {name}?"),
                "Your present settings stay as they are. Games that use it go back to them.",
                "Remove",
                act(move |state| loadouts::remove(state, &removed)),
            ))),
        ),
    ]
    .spacing(CONTROL_GAP)
    .align_y(Alignment::Center)
    .into()
}

fn name_loadout<'a>(settings: &'a Settings, naming: &Naming, look: Look) -> Element<'a, Message> {
    let placeholder = match naming {
        Naming::New => "Name",
        Naming::Rename(_) => "New name",
    };
    let has_name = !settings.typed_name.trim().is_empty();
    let is_valid = settings.naming_problem.is_none();
    let naming = row![
        field(look, placeholder, &settings.typed_name, is_valid)
            .id(NAME_FIELD)
            .width(look.sized(NAME_WIDTH))
            .on_input(|name| Message::Settings(SettingsMessage::NameTyped(name)))
            .on_submit(Message::Settings(SettingsMessage::SaveName)),
        push_button(look, "Save", Emphasis::Normal)
            .on_press_maybe(has_name.then_some(Message::Settings(SettingsMessage::SaveName))),
        push_button(look, "Cancel", Emphasis::Normal)
            .on_press(Message::Settings(SettingsMessage::CancelNaming)),
    ]
    .spacing(CONTROL_GAP)
    .align_y(Alignment::Center);
    appears(naming, COMES_FROM)
}

fn game_row<'a>(
    state: &AppState,
    current: Option<&Current>,
    look: Look,
) -> Option<PreferenceRow<'a>> {
    let game = state
        .shown_game()
        .filter(|game| game.universe_id.is_some())?;
    let own = loadouts::of_shown_game(state);
    let options: Vec<String> = std::iter::once(SAME_AS_OTHERS.to_owned())
        .chain(loadouts::all(state).into_iter().map(|loadout| loadout.name))
        .collect();
    let selected = own.clone().unwrap_or_else(|| SAME_AS_OTHERS.to_owned());
    let choose = |name: &String| {
        let name = (name != SAME_AS_OTHERS).then(|| name.clone());
        act(move |state| loadouts::set_for_shown_game(state, name.as_deref()))
    };
    let choices = list(
        look,
        options.clone(),
        Some(selected.clone()),
        look.sized(LOADOUT_LIST_WIDTH),
        move |name| choose(&name),
    );
    let explanation = match (&own, current) {
        (Some(own), Some(current)) if current.name != *own => {
            format!(
                "What you change below is for {}, not for this game",
                current.name
            )
        }
        (Some(_), None) => "What you change below is not for this game".to_owned(),
        (Some(_), Some(current)) if current.is_changed => {
            "Your changes don't reach this game until you save them".to_owned()
        }
        _ => "Used when you start it from Quadra".to_owned(),
    };
    Some(
        preference_row(look, format!("Loadout for {}", shown_name(&game)))
            .subtitle(explanation)
            .suffix(chooser(choices, &options, Some(&selected), choose)),
    )
}
