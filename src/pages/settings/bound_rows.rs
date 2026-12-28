use crate::components::icon::Symbol;
use crate::components::preferences::{PreferenceRow, icon_button, preference_row};
use crate::components::style::{self, Look};
use crate::components::switch::switch as animated_switch;
use crate::quadra::{Message, act};
use crate::state::{AppState, Choice};
use iced::widget::{pick_list, row, text, text_input};
use iced::{Alignment, Element, Length};
use std::fmt;
use std::ops::RangeInclusive;

const TYPED_NUMBER_WIDTH: f32 = 76.0;
const LONGEST_FITTING_NAME: usize = 32;
const LONG_NAMES_WIDTH: f32 = 280.0;
const NOTHING_CHOSEN_LABEL: &str = "None";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Labeled<T>(pub T);

impl<T: Choice> fmt::Display for Labeled<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0.label())
    }
}

pub fn switch<'a>(
    look: Look,
    value: bool,
    enabled: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message> {
    animated_switch(
        look,
        value,
        enabled.then(|| Box::new(on_toggle) as Box<dyn Fn(bool) -> Message + 'a>),
    )
}

pub fn switch_row<'a>(
    look: Look,
    title: &'a str,
    value: bool,
    set: fn(&AppState, bool),
) -> PreferenceRow<'a> {
    switch_row_when(look, title, value, set, true)
}

pub fn switch_row_when<'a>(
    look: Look,
    title: &'a str,
    value: bool,
    set: fn(&AppState, bool),
    enabled: bool,
) -> PreferenceRow<'a> {
    preference_row(look, title)
        .suffix(switch(look, value, enabled, move |on| {
            act(move |state| set(state, on))
        }))
        .enabled(enabled)
}

pub fn choice<'a, T>(
    look: Look,
    value: T,
    enabled: bool,
    on_select: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message>
where
    T: Choice + fmt::Debug + Send + Sync,
{
    let options: Vec<Labeled<T>> = T::ALL.iter().copied().map(Labeled).collect();
    let picker = pick_list(options, Some(Labeled(value)), move |Labeled(choice)| {
        on_select(choice)
    })
    .font(look.font)
    .text_size(look.sized(14.0))
    .style(style::choice(look))
    .menu_style(style::menu(look));
    if enabled {
        picker.into()
    } else {
        text(value.label())
            .font(look.font)
            .style(style::dimmed(look))
            .into()
    }
}

pub fn choice_row<'a, T>(
    look: Look,
    title: &'a str,
    value: T,
    set: fn(&AppState, T),
) -> PreferenceRow<'a>
where
    T: Choice + fmt::Debug + Send + Sync,
{
    choice_row_when(look, title, value, set, true)
}

pub fn choice_row_when<'a, T>(
    look: Look,
    title: &'a str,
    value: T,
    set: fn(&AppState, T),
    enabled: bool,
) -> PreferenceRow<'a>
where
    T: Choice + fmt::Debug + Send + Sync,
{
    preference_row(look, title)
        .suffix(choice(look, value, enabled, move |chosen| {
            act(move |state| set(state, chosen))
        }))
        .enabled(enabled)
}

pub struct SpinRange {
    pub values: RangeInclusive<u32>,
    pub step: u32,
}

pub fn spin_row<'a>(
    look: Look,
    title: &'a str,
    value: u32,
    range: SpinRange,
    set: fn(&AppState, u32),
    enabled: bool,
) -> PreferenceRow<'a> {
    let (lowest, highest) = (*range.values.start(), *range.values.end());
    let lower = value.saturating_sub(range.step).max(lowest);
    let higher = value.saturating_add(range.step).min(highest);
    let change_to = move |target: u32| {
        (enabled && target != value).then(|| act(move |state| set(state, target)))
    };

    let spinner = row![
        icon_button(look, Symbol::Remove, "Decrease", change_to(lower)),
        text(value.to_string())
            .font(look.mono)
            .size(look.sized(13.0))
            .width(44)
            .center(),
        icon_button(look, Symbol::Add, "Increase", change_to(higher)),
    ]
    .spacing(2)
    .align_y(Alignment::Center);

    preference_row(look, title).suffix(spinner).enabled(enabled)
}

pub fn typed_spin_row<'a>(
    look: Look,
    title: &'a str,
    value: u32,
    maximum: u32,
    step: u32,
    set: fn(&AppState, u32),
    enabled: bool,
) -> PreferenceRow<'a> {
    let change_to = move |target: u32| {
        (enabled && target != value).then(|| act(move |state| set(state, target)))
    };
    let input = text_input("0", &value.to_string())
        .font(look.mono)
        .size(look.sized(13.0))
        .width(TYPED_NUMBER_WIDTH)
        .align_x(Alignment::Center)
        .padding([6, 8])
        .style(style::input(look, true))
        .on_input_maybe(enabled.then_some(move |typed: String| {
            let typed = typed.trim();
            let number = if typed.is_empty() {
                Some(0)
            } else {
                typed.parse().ok().filter(|number| *number <= maximum)
            };
            number.and_then(change_to).unwrap_or(Message::Ignored)
        }));
    let spinner = row![
        icon_button(
            look,
            Symbol::Remove,
            "Decrease",
            change_to(value.saturating_sub(step))
        ),
        input,
        icon_button(
            look,
            Symbol::Add,
            "Increase",
            change_to(value.saturating_add(step).min(maximum))
        ),
    ]
    .spacing(2)
    .align_y(Alignment::Center);

    preference_row(look, title).suffix(spinner).enabled(enabled)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum NamedEntry {
    Name(String),
    NothingChosen,
    Action(&'static str),
}

impl fmt::Display for NamedEntry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Name(name) => name,
            Self::NothingChosen => NOTHING_CHOSEN_LABEL,
            Self::Action(label) => label,
        })
    }
}

pub struct ChoiceAction {
    pub label: &'static str,
    pub message: Message,
}

pub fn named_choice_row<'a>(
    look: Look,
    title: &'a str,
    names: Vec<String>,
    chosen: String,
    set: fn(&AppState, String),
    action: Option<ChoiceAction>,
    enabled: bool,
) -> PreferenceRow<'a> {
    if !enabled {
        let shown = text(chosen).font(look.font).style(style::dimmed(look));
        return preference_row(look, title).suffix(shown).enabled(false);
    }

    let has_action = action.is_some();
    let mut entries: Vec<NamedEntry> = names.into_iter().map(NamedEntry::Name).collect();
    if has_action && entries.is_empty() {
        entries.push(NamedEntry::NothingChosen);
    }
    let action_message = action.map(|action| {
        entries.push(NamedEntry::Action(action.label));
        action.message
    });

    let has_long_entry = entries
        .iter()
        .any(|entry| entry.to_string().chars().count() > LONGEST_FITTING_NAME);
    let selected = entries
        .iter()
        .find(|entry| matches!(entry, NamedEntry::Name(name) if *name == chosen))
        .or_else(|| {
            entries
                .iter()
                .find(|entry| **entry == NamedEntry::NothingChosen)
        })
        .cloned();

    let picker = pick_list(entries, selected, move |entry| match entry {
        NamedEntry::Name(name) => act(move |state| set(state, name.clone())),
        NamedEntry::Action(_) => action_message.clone().unwrap_or(Message::Ignored),
        NamedEntry::NothingChosen => Message::Ignored,
    })
    .width(if has_long_entry {
        Length::Fixed(LONG_NAMES_WIDTH)
    } else {
        Length::Shrink
    })
    .font(look.font)
    .text_size(look.sized(14.0))
    .style(style::choice(look))
    .menu_style(style::menu(look));

    preference_row(look, title).suffix(picker)
}

pub fn keep_named_choice_valid(
    state: &AppState,
    options_property: &'static str,
    names: fn(&AppState) -> Vec<String>,
    chosen: fn(&AppState) -> String,
    set: fn(&AppState, String),
) {
    state.follow_properties(&[options_property], move |state| {
        let names = names(state);
        if let Some(first_name) = names.first()
            && !names.contains(&chosen(state))
        {
            set(state, first_name.clone());
        }
    });
}
