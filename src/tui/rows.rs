use crate::state::{AppState, Choice};
use gtk::glib;
use gtk::prelude::*;
use std::ops::RangeInclusive;

type Reader = Box<dyn Fn(&AppState) -> String>;
type Changer = Box<dyn Fn(&AppState, i32)>;

pub struct Row {
    pub label: &'static str,
    value: Reader,
    change: Changer,
}

impl Row {
    pub fn value(&self, state: &AppState) -> String {
        (self.value)(state)
    }

    pub fn change(&self, state: &AppState, direction: i32) {
        (self.change)(state, direction);
    }
}

pub fn cycled_index(length: usize, current: Option<usize>, direction: i32) -> usize {
    if length == 0 {
        return 0;
    }
    let current = current.unwrap_or(0) as i64;
    (current + i64::from(direction)).rem_euclid(length as i64) as usize
}

pub fn stepped(value: u32, direction: i32, step: u32, range: &RangeInclusive<u32>) -> u32 {
    let moved = i64::from(value) + i64::from(direction) * i64::from(step);
    moved.clamp(i64::from(*range.start()), i64::from(*range.end())) as u32
}

pub fn toggle(label: &'static str, property: &'static str) -> Row {
    Row {
        label,
        value: Box::new(move |state| {
            if state.property::<bool>(property) {
                "on"
            } else {
                "off"
            }
            .to_owned()
        }),
        change: Box::new(move |state, _| {
            state.set_property(property, !state.property::<bool>(property));
        }),
    }
}

pub fn choice<T>(label: &'static str, property: &'static str) -> Row
where
    T: Choice + glib::value::ValueType + Into<glib::Value>,
{
    Row {
        label,
        value: Box::new(move |state| state.property::<T>(property).label().to_lowercase()),
        change: Box::new(move |state, direction| {
            let current = state.property::<T>(property);
            let position = T::ALL.iter().position(|choice| *choice == current);
            let next = T::ALL[cycled_index(T::ALL.len(), position, direction)];
            state.set_property(property, next);
        }),
    }
}

pub fn pick(label: &'static str, property: &'static str, options_property: &'static str) -> Row {
    Row {
        label,
        value: Box::new(move |state| state.property::<String>(property).to_lowercase()),
        change: Box::new(move |state, direction| {
            let options = state.property::<Vec<String>>(options_property);
            let current = state.property::<String>(property);
            let position = options.iter().position(|option| *option == current);
            if let Some(next) = options.get(cycled_index(options.len(), position, direction)) {
                state.set_property(property, next);
            }
        }),
    }
}

pub fn number(
    label: &'static str,
    property: &'static str,
    range: RangeInclusive<u32>,
    step: u32,
    zero_means: &'static str,
    suffix: &'static str,
) -> Row {
    let range_for_change = range.clone();
    Row {
        label,
        value: Box::new(move |state| match state.property::<u32>(property) {
            0 if !zero_means.is_empty() => zero_means.to_owned(),
            value => format!("{value}{suffix}"),
        }),
        change: Box::new(move |state, direction| {
            let value = state.property::<u32>(property);
            state.set_property(property, stepped(value, direction, step, &range_for_change));
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycling_wraps_around_both_ends() {
        assert_eq!(cycled_index(3, Some(2), 1), 0);
        assert_eq!(cycled_index(3, Some(0), -1), 2);
        assert_eq!(cycled_index(3, Some(1), 1), 2);
    }

    #[test]
    fn cycling_an_unknown_value_starts_from_the_first_option() {
        assert_eq!(cycled_index(3, None, 1), 1);
        assert_eq!(cycled_index(0, None, 1), 0);
    }

    #[test]
    fn stepping_stays_inside_the_range() {
        assert_eq!(stepped(100, 1, 25, &(25..=300)), 125);
        assert_eq!(stepped(25, -1, 25, &(25..=300)), 25);
        assert_eq!(stepped(300, 1, 25, &(25..=300)), 300);
    }
}
