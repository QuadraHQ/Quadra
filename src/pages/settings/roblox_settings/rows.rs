use crate::backend;
use crate::components::choice_width::fit_to_widest_choice;
use crate::i18n::tr_noop;
use crate::state::{AppState, RobloxSetting, SettingValue};
use adw::prelude::*;
use gtk::glib;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub const PROPERTIES_THAT_DECIDE_ROWS: [&str; 2] = ["roblox-settings", "running"];
const PERCENT: f64 = 100.0;
const UNLISTED_LABEL: &str = tr_noop!("Other");

pub type Choices = &'static [(i64, &'static str)];

#[derive(Clone, Copy)]
pub struct NumberRange {
    pub lowest: f64,
    pub highest: f64,
    pub step: f64,
    pub digits: u32,
    pub shown_as: ShownAs,
}

#[derive(Clone, Copy)]
pub enum ShownAs {
    Integer,
    Decimal,
    Percentage,
}

impl NumberRange {
    fn shown(self, value: SettingValue) -> Option<f64> {
        let number = match (self.shown_as, value) {
            (ShownAs::Integer, SettingValue::Integer(number)) => number as f64,
            (ShownAs::Decimal, SettingValue::Decimal(number)) => number,
            (ShownAs::Percentage, SettingValue::Decimal(fraction)) => fraction * PERCENT,
            _ => return None,
        };
        let precision = 10f64.powi(self.digits as i32);
        Some((number * precision).round() / precision)
    }

    fn stored(self, shown: f64) -> SettingValue {
        match self.shown_as {
            ShownAs::Integer => SettingValue::Integer(shown.round() as i64),
            ShownAs::Decimal => SettingValue::Decimal(shown),
            ShownAs::Percentage => SettingValue::Decimal(shown / PERCENT),
        }
    }
}

pub fn toggle_row(
    state: &AppState,
    setting: RobloxSetting,
    title: &str,
    subtitle: &str,
) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder()
        .title(title)
        .subtitle(subtitle)
        .build();
    let is_showing_saved_value = Rc::new(Cell::new(false));

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_ROWS,
        glib::clone!(
            #[weak]
            row,
            #[strong]
            is_showing_saved_value,
            move |state| {
                let saved = state.roblox_settings().get(setting);
                row.set_sensitive(saved.is_some() && !state.running());
                if let Some(SettingValue::Toggle(active)) = saved {
                    is_showing_saved_value.set(true);
                    row.set_active(active);
                    is_showing_saved_value.set(false);
                }
            }
        ),
    );

    row.connect_active_notify(glib::clone!(
        #[strong]
        state,
        move |row| {
            if !is_showing_saved_value.get() {
                change(&state, setting, SettingValue::Toggle(row.is_active()));
            }
        }
    ));

    row
}

pub fn number_row(
    state: &AppState,
    setting: RobloxSetting,
    title: &str,
    subtitle: &str,
    range: NumberRange,
) -> adw::SpinRow {
    let row = adw::SpinRow::with_range(range.lowest, range.highest, range.step);
    row.set_title(title);
    row.set_subtitle(subtitle);
    row.set_digits(range.digits);
    let is_showing_saved_value = Rc::new(Cell::new(false));
    let shown_value = move |state: &AppState| {
        state
            .roblox_settings()
            .get(setting)
            .and_then(|value| range.shown(value))
    };

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_ROWS,
        glib::clone!(
            #[weak]
            row,
            #[strong]
            is_showing_saved_value,
            move |state| {
                let saved = shown_value(state);
                row.set_sensitive(saved.is_some() && !state.running());
                if let Some(saved) = saved {
                    is_showing_saved_value.set(true);
                    let adjustment = row.adjustment();
                    adjustment.set_lower(range.lowest.min(saved));
                    adjustment.set_upper(range.highest.max(saved));
                    row.set_value(saved);
                    is_showing_saved_value.set(false);
                }
            }
        ),
    );

    row.connect_value_notify(glib::clone!(
        #[strong]
        state,
        move |row| {
            let shown = row.value();
            let is_unchanged =
                shown_value(&state).is_none_or(|saved| (saved - shown).abs() <= f64::EPSILON);
            if is_showing_saved_value.get() || is_unchanged {
                return;
            }
            if shown < range.lowest {
                row.set_value(range.lowest);
            } else {
                change(&state, setting, range.stored(shown));
            }
        }
    ));

    row
}

pub fn choice_row(
    state: &AppState,
    setting: RobloxSetting,
    title: &str,
    subtitle: &str,
    choices: Choices,
) -> adw::ComboRow {
    let labels = gtk::StringList::new(&[]);
    let row = adw::ComboRow::builder()
        .title(title)
        .subtitle(subtitle)
        .model(&labels)
        .build();
    fit_to_widest_choice(&row);
    let offered: Rc<RefCell<Vec<i64>>> = Rc::default();
    let is_showing_saved_value = Rc::new(Cell::new(false));

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_ROWS,
        glib::clone!(
            #[weak]
            row,
            #[weak]
            labels,
            #[strong]
            offered,
            #[strong]
            is_showing_saved_value,
            move |state| {
                let saved = saved_number(state, setting);
                row.set_sensitive(saved.is_some() && !state.running());
                let Some(saved) = saved else {
                    return;
                };
                is_showing_saved_value.set(true);
                let values = offered_values(choices, saved);
                if *offered.borrow() != values {
                    let new_labels: Vec<String> = values
                        .iter()
                        .map(|&value| label_of(choices, value))
                        .collect();
                    let new_labels: Vec<&str> = new_labels.iter().map(String::as_str).collect();
                    offered.replace(values.clone());
                    labels.splice(0, labels.n_items(), &new_labels);
                }
                if let Some(position) = values.iter().position(|&value| value == saved) {
                    row.set_selected(position as u32);
                }
                is_showing_saved_value.set(false);
            }
        ),
    );

    row.connect_selected_notify(glib::clone!(
        #[strong]
        state,
        move |row| {
            if is_showing_saved_value.get() {
                return;
            }
            let chosen = offered.borrow().get(row.selected() as usize).copied();
            if let Some(chosen) = chosen {
                change(&state, setting, SettingValue::Integer(chosen));
            }
        }
    ));

    row
}

pub fn change(state: &AppState, setting: RobloxSetting, value: SettingValue) {
    if state.roblox_settings().get(setting) != Some(value) {
        backend::change_roblox_setting(state, setting, value);
    }
}

pub fn saved_number(state: &AppState, setting: RobloxSetting) -> Option<i64> {
    match state.roblox_settings().get(setting)? {
        SettingValue::Integer(number) => Some(number),
        SettingValue::Toggle(_) | SettingValue::Decimal(_) => None,
    }
}

fn offered_values(choices: Choices, saved: i64) -> Vec<i64> {
    let mut values: Vec<i64> = choices.iter().map(|&(value, _)| value).collect();
    if !values.contains(&saved) {
        values.push(saved);
    }
    values
}

fn label_of(choices: Choices, value: i64) -> String {
    choices
        .iter()
        .find(|&&(choice, _)| choice == value)
        .map_or_else(
            || format!("{} ({value})", crate::i18n::translate(UNLISTED_LABEL)),
            |&(_, label)| crate::i18n::translate(label).to_owned(),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHOICES: Choices = &[(1, "Medium"), (2, "Large")];

    #[test]
    fn offers_an_unlisted_saved_value_after_the_listed_ones() {
        assert_eq!(offered_values(CHOICES, 2), [1, 2]);
        assert_eq!(offered_values(CHOICES, 9), [1, 2, 9]);
        assert_eq!(label_of(CHOICES, 1), "Medium");
        assert_eq!(label_of(CHOICES, 9), "Other (9)");
    }
}
