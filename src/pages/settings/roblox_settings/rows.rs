use super::{Editing, RobloxMessage, message};
use crate::backend;
use crate::components::icon::Symbol;
use crate::components::preferences::{PreferenceRow, icon_button, preference_row, with_tooltip};
use crate::components::style::{self, Look};
use crate::pages::settings::bound_rows::switch;
use crate::quadra::{Message, act};
use crate::state::{AppState, RobloxSetting, RobloxSettings, SettingValue};
use iced::widget::{pick_list, row, text, text_input};
use iced::{Alignment, Element};
use std::borrow::Cow;
use std::fmt;

const PERCENT: f64 = 100.0;
const NUMBER_WIDTH: f32 = 76.0;

pub type Choices = &'static [(i64, &'static str)];

#[derive(Debug, Clone, Copy)]
pub struct NumberRange {
    pub lowest: f64,
    pub highest: f64,
    pub step: f64,
    pub digits: u32,
    pub shown_as: ShownAs,
}

#[derive(Debug, Clone, Copy)]
pub enum ShownAs {
    Integer,
    Decimal,
    Percentage,
}

impl NumberRange {
    fn rounded(self, number: f64) -> f64 {
        let precision = 10f64.powi(self.digits as i32);
        (number * precision).round() / precision
    }

    fn shown(self, value: SettingValue) -> Option<f64> {
        let number = match (self.shown_as, value) {
            (ShownAs::Integer, SettingValue::Integer(number)) => number as f64,
            (ShownAs::Decimal, SettingValue::Decimal(number)) => number,
            (ShownAs::Percentage, SettingValue::Decimal(fraction)) => fraction * PERCENT,
            _ => return None,
        };
        Some(self.rounded(number))
    }

    fn stored(self, shown: f64) -> SettingValue {
        match self.shown_as {
            ShownAs::Integer => SettingValue::Integer(shown.round() as i64),
            ShownAs::Decimal => SettingValue::Decimal(shown),
            ShownAs::Percentage => SettingValue::Decimal(shown / PERCENT),
        }
    }

    fn stepped(self, shown: f64, direction: f64) -> f64 {
        self.rounded(shown + direction * self.step)
            .clamp(self.lowest, self.highest)
    }

    pub fn typed(self, text: &str) -> Option<SettingValue> {
        let number: f64 = text.trim().parse().ok()?;
        (self.lowest..=self.highest)
            .contains(&number)
            .then(|| self.stored(self.rounded(number)))
    }
}

#[derive(Clone, Copy)]
pub struct Rows<'a> {
    pub look: Look,
    pub saved: &'a RobloxSettings,
    pub editing: &'a Editing,
    pub is_editable: bool,
}

impl Rows<'_> {
    pub fn toggle<'e>(self, setting: RobloxSetting, title: &'static str) -> PreferenceRow<'e> {
        let saved = match self.saved.get(setting) {
            Some(SettingValue::Toggle(on)) => Some(on),
            _ => None,
        };
        let enabled = self.is_editable && saved.is_some();
        preference_row(self.look, title)
            .suffix(switch(
                self.look,
                saved.unwrap_or_default(),
                enabled,
                move |on| act(move |state| change(state, setting, SettingValue::Toggle(on))),
            ))
            .enabled(enabled)
    }

    pub fn number<'e>(
        self,
        setting: RobloxSetting,
        title: &'static str,
        range: NumberRange,
    ) -> PreferenceRow<'e> {
        let look = self.look;
        let saved = self.saved.get(setting).and_then(|value| range.shown(value));
        let enabled = self.is_editable && saved.is_some();
        let shown = saved.map_or_else(String::new, |number| {
            format!("{number:.*}", range.digits as usize)
        });
        let step = |direction: f64| {
            saved.filter(|_| enabled).and_then(|saved| {
                let target = range.stepped(saved, direction);
                (target != saved)
                    .then(|| act(move |state| change(state, setting, range.stored(target))))
            })
        };

        let input = number_input(
            look,
            self.editing.text_for(setting).unwrap_or(&shown),
            !self.editing.is_invalid(setting),
        )
        .on_input_maybe(enabled.then_some(move |text| message(RobloxMessage::Typed(setting, text))))
        .on_submit_maybe(enabled.then(|| message(RobloxMessage::Entered(setting, range))));
        let explanation = if self.editing.is_invalid(setting) {
            "That number is out of range"
        } else {
            "Press Enter to apply"
        };
        let spinner = row![
            icon_button(look, Symbol::Remove, "Decrease", step(-1.0)),
            with_tooltip(look, input, explanation),
            icon_button(look, Symbol::Add, "Increase", step(1.0)),
        ]
        .spacing(2)
        .align_y(Alignment::Center);

        preference_row(look, title).suffix(spinner).enabled(enabled)
    }

    pub fn choice<'e>(
        self,
        setting: RobloxSetting,
        title: &'static str,
        choices: Choices,
    ) -> PreferenceRow<'e> {
        let look = self.look;
        let saved = self.saved_number(setting);
        let selected = saved.map(|saved| ValueChoice::of(choices, saved));
        let enabled = self.is_editable && saved.is_some();
        let picker: Element<'e, Message> = if enabled {
            picker(look, offered(choices, saved), selected, move |choice| {
                let value = SettingValue::Integer(choice.value);
                act(move |state| change(state, setting, value))
            })
        } else {
            disabled_choice(look, selected)
        };
        preference_row(look, title).suffix(picker).enabled(enabled)
    }

    pub fn saved_number(self, setting: RobloxSetting) -> Option<i64> {
        match self.saved.get(setting)? {
            SettingValue::Integer(number) => Some(number),
            SettingValue::Toggle(_) | SettingValue::Decimal(_) => None,
        }
    }
}

pub fn number_input<'e>(
    look: Look,
    shown: &str,
    is_valid: bool,
) -> iced::widget::TextInput<'e, Message> {
    text_input("", shown)
        .font(look.mono)
        .size(look.sized(13.0))
        .width(NUMBER_WIDTH)
        .align_x(Alignment::Center)
        .padding([6, 8])
        .style(style::input(look, is_valid))
}

pub fn picker<'e>(
    look: Look,
    offered: Vec<ValueChoice>,
    selected: Option<ValueChoice>,
    on_select: impl Fn(ValueChoice) -> Message + 'e,
) -> Element<'e, Message> {
    pick_list(offered, selected, on_select)
        .font(look.font)
        .text_size(look.sized(14.0))
        .style(style::choice(look))
        .menu_style(style::menu(look))
        .into()
}

pub fn disabled_choice<'e>(look: Look, selected: Option<ValueChoice>) -> Element<'e, Message> {
    text(selected.map(|choice| choice.label).unwrap_or_default())
        .font(look.font)
        .style(style::dimmed(look))
        .into()
}

pub fn change(state: &AppState, setting: RobloxSetting, value: SettingValue) {
    if state.roblox_settings().get(setting) != Some(value) {
        backend::change_roblox_setting(state, setting, value);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueChoice {
    pub value: i64,
    pub label: Cow<'static, str>,
}

impl fmt::Display for ValueChoice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.label)
    }
}

impl ValueChoice {
    fn of(choices: Choices, value: i64) -> Self {
        let label = choices
            .iter()
            .find(|&&(choice, _)| choice == value)
            .map_or_else(
                || Cow::Owned(format!("Other ({value})")),
                |&(_, label)| Cow::Borrowed(label),
            );
        Self { value, label }
    }
}

fn offered(choices: Choices, saved: Option<i64>) -> Vec<ValueChoice> {
    let unlisted = saved.filter(|saved| !choices.iter().any(|(value, _)| value == saved));
    choices
        .iter()
        .map(|&(value, _)| value)
        .chain(unlisted)
        .map(|value| ValueChoice::of(choices, value))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHOICES: Choices = &[(1, "Medium"), (2, "Large")];
    const VOLUME: NumberRange = NumberRange {
        lowest: 0.0,
        highest: 100.0,
        step: 10.0,
        digits: 0,
        shown_as: ShownAs::Percentage,
    };
    const SENSITIVITY: NumberRange = NumberRange {
        lowest: 0.01,
        highest: 4.0,
        step: 0.05,
        digits: 2,
        shown_as: ShownAs::Decimal,
    };

    #[test]
    fn offers_an_unlisted_saved_value_after_the_listed_ones() {
        let labels = |saved| -> Vec<String> {
            offered(CHOICES, saved)
                .iter()
                .map(ToString::to_string)
                .collect()
        };
        assert_eq!(labels(Some(2)), ["Medium", "Large"]);
        assert_eq!(labels(Some(9)), ["Medium", "Large", "Other (9)"]);
        assert_eq!(labels(None), ["Medium", "Large"]);
    }

    #[test]
    fn typed_numbers_are_stored_only_inside_the_range() {
        assert_eq!(VOLUME.typed(" 50 "), Some(SettingValue::Decimal(0.5)));
        assert_eq!(SENSITIVITY.typed("0.2"), Some(SettingValue::Decimal(0.2)));
        for text in ["", "101", "-1", "NaN", "inf", "loud"] {
            assert_eq!(VOLUME.typed(text), None, "{text}");
        }
        assert_eq!(SENSITIVITY.typed("0"), None);
    }

    #[test]
    fn stepping_stays_inside_the_range_without_drifting() {
        assert_eq!(SENSITIVITY.stepped(0.2, 1.0), 0.25);
        assert_eq!(SENSITIVITY.stepped(0.01, -1.0), 0.01);
        assert_eq!(VOLUME.stepped(95.0, 1.0), 100.0);
    }
}
