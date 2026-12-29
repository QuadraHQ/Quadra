use crate::components::choices::{Arrows, Item, choices};
use crate::components::fields::{field, list};
use crate::components::focus::{self, chooser};
use crate::components::motion::SHORT;
use crate::components::preferences::{PreferenceRow, in_segments, preference_row, segment};
use crate::components::sizes::{BODY, CONTROL, FIELD_WIDTH, LONG_FIELD_WIDTH};
use crate::components::slider::{SliderActions, slider};
use crate::components::style::{self, Look};
use crate::components::switch::switch as animated_switch;
use crate::quadra::{Message, act};
use crate::state::{AppState, Choice, EditedNumber};
use iced::widget::{row, text};
use iced::{Alignment, Element, Length};
use std::fmt;
use std::ops::RangeInclusive;
use std::rc::Rc;

const SLIDER_NUMBER_WIDTH: f32 = 42.0;
const SLIDER_NUMBER_SIDE: f32 = 6.0;
pub const TYPED_NUMBER: &str = "typed-number";
const LONGEST_FITTING_NAME: usize = 32;
const SHORTEST_NAME_WIDER_THAN_A_FIELD: usize = 12;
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

fn width_of_choice<'a>(look: Look, labels: impl Iterator<Item = &'a str>) -> Length {
    let longest = labels
        .map(|label| label.chars().count())
        .max()
        .unwrap_or_default();
    if longest > LONGEST_FITTING_NAME {
        Length::Fixed(look.sized(LONG_FIELD_WIDTH))
    } else if longest < SHORTEST_NAME_WIDER_THAN_A_FIELD {
        Length::Fixed(look.sized(FIELD_WIDTH))
    } else {
        Length::Shrink
    }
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
    let on_select = Rc::new(on_select);
    let select = on_select.clone();
    let list = list(
        look,
        options.clone(),
        Some(Labeled(value)),
        width_of_choice(look, T::ALL.iter().map(|choice| choice.label())),
        move |Labeled(choice)| select(choice),
    );
    let picker = chooser(list, &options, Some(&Labeled(value)), |Labeled(choice)| {
        on_select(*choice)
    });
    if enabled {
        picker
    } else {
        text(value.label())
            .size(look.sized(BODY))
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
    pub unit: &'static str,
}

pub fn slider_row<'a>(
    state: &AppState,
    look: Look,
    title: &'static str,
    value: u32,
    range: SpinRange,
    set: fn(&AppState, u32),
    enabled: bool,
) -> PreferenceRow<'a> {
    let values = range.values;
    let in_range = {
        let values = values.clone();
        move |typed: &str| {
            let number = typed.trim().parse().ok();
            number.filter(|number| values.contains(number))
        }
    };
    let edited = state.edited_number();
    let (shown, typed) = match &edited {
        EditedNumber::Dragged(edited, dragged) if edited == title => (*dragged, None),
        EditedNumber::Typed(edited, typed)
            if enabled
                && edited == title
                && in_range(typed).is_none_or(|number| number == value) =>
        {
            (value, Some(typed.as_str()))
        }
        _ => (value, None),
    };
    let actions = enabled.then(|| SliderActions {
        on_drag: Box::new(move |value| {
            act(move |state| {
                state.set_edited_number(EditedNumber::Dragged(title.to_owned(), value));
            })
        }),
        on_release: Box::new(move |value| {
            act(move |state| {
                state.set_edited_number(EditedNumber::None);
                set(state, value);
            })
        }),
    });
    let width = look.sized(SLIDER_NUMBER_WIDTH);
    let number: Element<'a, Message> = match typed {
        Some(typed) => {
            let is_valid = in_range(typed).is_some();
            field(look, "", typed, is_valid)
                .id(TYPED_NUMBER)
                .width(width)
                .align_x(Alignment::End)
                .padding(look.inside(CONTROL, SLIDER_NUMBER_SIDE))
                .on_input(move |typed| {
                    let number = in_range(&typed);
                    act(move |state| {
                        let typed = typed.clone();
                        state.set_edited_number(EditedNumber::Typed(title.to_owned(), typed));
                        if let Some(number) = number {
                            set(state, number);
                        }
                    })
                })
                .on_submit(act(|state| state.set_edited_number(EditedNumber::None)))
                .into()
        }
        None => focus::button(
            text(shown_number(shown, range.unit))
                .font(look.font)
                .size(look.sized(BODY))
                .line_height(look.line())
                .wrapping(text::Wrapping::None)
                .width(Length::Fill)
                .align_x(Alignment::End),
        )
        .padding(look.inside(CONTROL, 0.0))
        .width(width)
        .style(style::quiet(look))
        .on_press_maybe(enabled.then(|| Message::TypeNumber(title, value)))
        .into(),
    };
    preference_row(look, title)
        .suffix(slider(look, shown, values, range.step, actions))
        .suffix(number)
        .controls_below(look.is_narrow)
        .enabled(enabled)
}

fn shown_number(number: u32, unit: &str) -> String {
    match number {
        0 => "Off".to_owned(),
        number => format!("{number}{unit}"),
    }
}

pub fn segments<'a, T>(
    look: Look,
    value: T,
    enabled: bool,
    set: fn(&AppState, T),
) -> Element<'a, Message>
where
    T: Choice + Send + Sync,
{
    let press = |choice| act(move |state| set(state, choice));
    let items = T::ALL.iter().enumerate().map(|(position, &choice)| Item {
        path: vec![position],
        press: enabled.then(|| press(choice)),
    });
    let chosen = T::ALL.iter().position(|&choice| choice == value);
    let segments = row(T::ALL.iter().map(|&choice| {
        segment(look, choice.label(), choice == value)
            .on_press_maybe(enabled.then(|| press(choice)))
            .into()
    }));
    let segments = choices(
        look.inner(),
        segments,
        items.collect(),
        chosen,
        Arrows::Choose,
    )
    .highlight_slides(SHORT);
    in_segments(look, segments)
}

pub fn segments_row<'a, T>(
    look: Look,
    title: &'a str,
    value: T,
    set: fn(&AppState, T),
) -> PreferenceRow<'a>
where
    T: Choice + Send + Sync,
{
    preference_row(look, title).suffix(segments(look, value, true, set))
}

pub fn number_field<'a>(
    look: Look,
    value: u32,
    maximum: u32,
    set: fn(&AppState, u32),
    enabled: bool,
) -> Element<'a, Message> {
    let number = field(look, "0", &value.to_string(), true)
        .width(look.sized(FIELD_WIDTH))
        .on_input_maybe(enabled.then_some(move |typed: String| {
            let typed = typed.trim();
            let number = if typed.is_empty() {
                Some(0)
            } else {
                typed.parse().ok().filter(|number| *number <= maximum)
            };
            match number {
                Some(number) => act(move |state| set(state, number)),
                None => Message::Ignored,
            }
        }));
    focus::inert_when(!enabled, number)
}

pub fn number_row<'a>(
    look: Look,
    title: &'a str,
    value: u32,
    maximum: u32,
    set: fn(&AppState, u32),
    enabled: bool,
) -> PreferenceRow<'a> {
    preference_row(look, title)
        .suffix(number_field(look, value, maximum, set, enabled))
        .enabled(enabled)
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
        let shown = text(chosen)
            .size(look.sized(BODY))
            .font(look.font)
            .style(style::dimmed(look));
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

    let labels: Vec<String> = entries.iter().map(NamedEntry::to_string).collect();
    let width = width_of_choice(look, labels.iter().map(String::as_str));
    let selected = entries
        .iter()
        .find(|entry| matches!(entry, NamedEntry::Name(name) if *name == chosen))
        .or_else(|| {
            entries
                .iter()
                .find(|entry| **entry == NamedEntry::NothingChosen)
        })
        .cloned();

    let choose = move |entry: &NamedEntry| match entry {
        NamedEntry::Name(name) => {
            let name = name.clone();
            act(move |state| set(state, name.clone()))
        }
        NamedEntry::Action(_) => action_message.clone().unwrap_or(Message::Ignored),
        NamedEntry::NothingChosen => Message::Ignored,
    };
    let select = choose.clone();
    let list = list(
        look,
        entries.clone(),
        selected.clone(),
        width,
        move |entry| select(&entry),
    );
    let names: Vec<NamedEntry> = entries
        .into_iter()
        .filter(|entry| matches!(entry, NamedEntry::Name(_)))
        .collect();
    let picker = chooser(list, &names, selected.as_ref(), choose);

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_say_their_unit_and_nothing_is_off() {
        assert_eq!(shown_number(60, "%"), "60%");
        assert_eq!(shown_number(3, " ms"), "3 ms");
        assert_eq!(shown_number(0, "%"), "Off");
    }
}
