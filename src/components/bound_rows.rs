use crate::components::choice_width::fit_to_widest_choice;
use crate::i18n::tr_noop;
use crate::state::{AppState, Choice};
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::ops::RangeInclusive;
use std::rc::Rc;

pub const FIELD_WIDTH: i32 = 140;
const VALUE_WIDTH: i32 = 46;
const SLIDER_WIDTH: i32 = 146;
const WHEEL_STEP: f64 = 60.0;

pub fn choice_row<T>(state: &AppState, property: &str, title: &str) -> adw::ComboRow
where
    T: Choice + glib::value::ValueType + Into<glib::Value>,
{
    let row = adw::ComboRow::builder()
        .title(title)
        .model(&gtk::StringList::new(&T::labels()))
        .build();
    fit_to_widest_choice(&row);

    state
        .bind_property(property, &row, "selected")
        .transform_to(|_, choice: T| Some(choice.position()))
        .transform_from(|_, position: u32| T::at_position(position))
        .bidirectional()
        .sync_create()
        .build();

    row
}

pub fn switch_row(state: &AppState, property: &str, title: &str) -> adw::SwitchRow {
    let row = adw::SwitchRow::builder().title(title).build();

    state
        .bind_property(property, &row, "active")
        .bidirectional()
        .sync_create()
        .build();

    row
}

pub fn number_row(
    state: &AppState,
    property: &str,
    title: &str,
    range: RangeInclusive<u32>,
    step: u32,
) -> adw::SpinRow {
    let row = adw::SpinRow::with_range(
        f64::from(*range.start()),
        f64::from(*range.end()),
        f64::from(step),
    );
    row.set_title(title);
    show_as_plain_field(row.upcast_ref());

    state
        .bind_property(property, &row, "value")
        .transform_to(|_, number: u32| Some(f64::from(number)))
        .transform_from(|_, value: f64| Some(value.round() as u32))
        .bidirectional()
        .sync_create()
        .build();

    row
}

pub fn show_as_plain_field(widget: &gtk::Widget) {
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Some(field) = current.downcast_ref::<gtk::SpinButton>() {
            field.set_halign(gtk::Align::End);
            field.set_width_request(FIELD_WIDTH);
            field.set_alignment(0.0);
            hide_buttons_of(field);
        }
        show_as_plain_field(&current);
        child = current.next_sibling();
    }
}

fn hide_buttons_of(field: &gtk::SpinButton) {
    let mut child = field.first_child();
    while let Some(current) = child {
        current.set_visible(!current.is::<gtk::Button>());
        child = current.next_sibling();
    }
}

#[derive(Clone)]
pub struct Steps {
    pub range: RangeInclusive<u32>,
    pub step: u32,
    pub unit: &'static str,
}

impl Steps {
    fn ends(&self) -> (f64, f64) {
        (f64::from(*self.range.start()), f64::from(*self.range.end()))
    }

    fn nearest_to(&self, value: f64) -> u32 {
        let (lowest, highest) = self.ends();
        let step = f64::from(self.step);
        let stepped = ((value - lowest) / step).round() * step + lowest;
        stepped.clamp(lowest, highest) as u32
    }
}

pub fn slider_row(state: &AppState, property: &str, title: &str, steps: Steps) -> adw::ActionRow {
    let (lowest, highest) = steps.ends();
    let step = f64::from(steps.step);
    let adjustment = gtk::Adjustment::new(lowest, lowest, highest, step, step, 0.0);
    let unit = steps.unit;
    let scale = gtk::Scale::builder()
        .adjustment(&adjustment)
        .valign(gtk::Align::Center)
        .width_request(SLIDER_WIDTH)
        .build();
    ignore_wheel(&scale);
    let shown = gtk::Label::builder()
        .css_classes(["dim-label"])
        .width_request(VALUE_WIDTH)
        .xalign(1.0)
        .build();
    let row = adw::ActionRow::builder()
        .title(title)
        .activatable_widget(&scale)
        .build();
    row.add_suffix(&scale);
    row.add_suffix(&shown);

    state
        .bind_property(property, &adjustment, "value")
        .transform_to(|_, number: u32| Some(f64::from(number)))
        .transform_from(move |_, value: f64| Some(steps.nearest_to(value)))
        .bidirectional()
        .sync_create()
        .build();
    state
        .bind_property(property, &shown, "label")
        .transform_to(move |_, number: u32| Some(format!("{number}{unit}")))
        .sync_create()
        .build();

    row
}

fn ignore_wheel(scale: &gtk::Scale) {
    let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
    wheel.connect_scroll(|wheel, _, down| {
        let scroller = wheel
            .widget()
            .and_then(|scale| scale.ancestor(gtk::ScrolledWindow::static_type()))
            .and_downcast::<gtk::ScrolledWindow>();
        if let Some(scroller) = scroller {
            let position = scroller.vadjustment();
            position.set_value(position.value() + down * WHEEL_STEP);
        }
        glib::Propagation::Stop
    });
    scale.add_controller(wheel);
}

pub fn segments_row<T>(state: &AppState, property: &'static str, title: &str) -> adw::ActionRow
where
    T: Choice + PartialEq + glib::value::ValueType + Into<glib::Value>,
{
    let segments = segments(
        T::ALL,
        glib::clone!(
            #[strong]
            state,
            move |choice: T| {
                if state.property::<T>(property) != choice {
                    state.set_property(property, choice);
                }
            }
        ),
    );
    state.follow_properties(
        &[property],
        glib::clone!(
            #[weak]
            segments,
            move |state| show_segment(&segments, state.property::<T>(property))
        ),
    );
    let row = adw::ActionRow::builder().title(title).build();
    row.add_suffix(&segments);
    row
}

pub fn segments<T: Choice + 'static>(
    choices: &'static [T],
    choose: impl Fn(T) + Clone + 'static,
) -> gtk::Box {
    let segments = gtk::Box::builder()
        .css_classes(["segments"])
        .valign(gtk::Align::Center)
        .build();
    let mut first: Option<gtk::ToggleButton> = None;
    for &choice in choices {
        let segment = gtk::ToggleButton::with_label(choice.label());
        segment.set_group(first.as_ref());
        first.get_or_insert_with(|| segment.clone());
        let choose = choose.clone();
        segment.connect_toggled(move |segment| {
            if segment.is_active() {
                choose(choice);
            }
        });
        segments.append(&segment);
    }
    segments
}

pub fn show_segment<T: Choice>(segments: &gtk::Box, choice: T) {
    let segment = segments
        .observe_children()
        .item(choice.position())
        .and_downcast::<gtk::ToggleButton>();
    if let Some(segment) = segment {
        segment.set_active(true);
    }
}

pub fn explain(row: &impl IsA<adw::ActionRow>, subtitle: &str, details: &str) {
    let row = row.as_ref();
    row.set_subtitle(subtitle);
    row.set_tooltip_text((!details.is_empty()).then_some(details));
}

pub fn show_when<T: glib::value::ValueType>(
    widget: &impl IsA<gtk::Widget>,
    state: &AppState,
    property: &str,
    is_shown: impl Fn(T) -> bool + Send + Sync + 'static,
) {
    state
        .bind_property(property, widget, "visible")
        .transform_to(move |_, value: T| Some(is_shown(value)))
        .sync_create()
        .build();
}

const NOTHING_CHOSEN_LABEL: &str = tr_noop!("None");

pub type LabelOfName = fn(&AppState, &str) -> String;

#[derive(Clone, Copy)]
struct NamedChoices {
    selected_property: &'static str,
    options_property: &'static str,
    label_of: LabelOfName,
    action_label: Option<&'static str>,
}

pub struct ChoiceAction {
    pub label: &'static str,
    pub perform: Box<dyn Fn(&adw::ComboRow)>,
}

enum ChoiceEntry<'a> {
    Name(&'a str),
    NothingChosen,
    Action,
}

fn choice_entries(names: &[String], has_action: bool) -> Vec<ChoiceEntry<'_>> {
    let mut entries: Vec<ChoiceEntry> = names.iter().map(|name| ChoiceEntry::Name(name)).collect();
    if has_action {
        if entries.is_empty() {
            entries.push(ChoiceEntry::NothingChosen);
        }
        entries.push(ChoiceEntry::Action);
    }
    entries
}

pub fn named_choice_row(
    state: &AppState,
    selected_property: &'static str,
    options_property: &'static str,
    title: &str,
    label_of: LabelOfName,
    action: Option<ChoiceAction>,
) -> adw::ComboRow {
    let options = gtk::StringList::new(&[]);
    let row = adw::ComboRow::builder()
        .title(title)
        .model(&options)
        .build();
    fit_to_widest_choice(&row);
    let is_updating_row = Rc::new(Cell::new(false));
    let choices = NamedChoices {
        selected_property,
        options_property,
        label_of,
        action_label: action.as_ref().map(|action| action.label),
    };

    show_choices(&row, &options, state, choices, &is_updating_row);

    row.connect_selected_notify(glib::clone!(
        #[weak]
        state,
        #[strong]
        is_updating_row,
        move |row| {
            if is_updating_row.get() {
                return;
            }
            let names = state.property::<Vec<String>>(options_property);
            let entries = choice_entries(&names, action.is_some());

            match (entries.get(row.selected() as usize), &action) {
                (Some(ChoiceEntry::Name(name)), _) => state.set_property(selected_property, *name),
                (Some(ChoiceEntry::Action), Some(action)) => {
                    let current_choice = state.property::<String>(selected_property);
                    select_choice(row, &entries, &current_choice, &is_updating_row);
                    (action.perform)(row);
                }
                _ => {}
            }
        }
    ));

    state.connect_notify_local(
        Some(selected_property),
        glib::clone!(
            #[weak]
            row,
            #[strong]
            is_updating_row,
            move |state, _| select_choice(
                &row,
                &choice_entries(
                    &state.property::<Vec<String>>(options_property),
                    choices.action_label.is_some()
                ),
                &state.property::<String>(selected_property),
                &is_updating_row
            )
        ),
    );

    state.connect_notify_local(
        Some(options_property),
        glib::clone!(
            #[weak]
            row,
            #[weak]
            options,
            #[strong]
            is_updating_row,
            move |state, _| show_choices(&row, &options, state, choices, &is_updating_row)
        ),
    );

    row
}

fn show_choices(
    row: &adw::ComboRow,
    options: &gtk::StringList,
    state: &AppState,
    choices: NamedChoices,
    is_updating_row: &Cell<bool>,
) {
    let NamedChoices {
        selected_property,
        options_property,
        label_of,
        action_label,
    } = choices;
    let names = state.property::<Vec<String>>(options_property);
    let saved_choice = state.property::<String>(selected_property);
    let entries = choice_entries(&names, action_label.is_some());

    let labels: Vec<String> = entries
        .iter()
        .map(|entry| match entry {
            ChoiceEntry::Name(name) => label_of(state, name),
            ChoiceEntry::NothingChosen => crate::i18n::translate(NOTHING_CHOSEN_LABEL).to_owned(),
            ChoiceEntry::Action => action_label.unwrap_or_default().to_owned(),
        })
        .collect();
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    is_updating_row.set(true);
    options.splice(0, options.n_items(), &labels);
    is_updating_row.set(false);

    if names.contains(&saved_choice) {
        select_choice(row, &entries, &saved_choice, is_updating_row);
    } else if let Some(first_name) = names.first() {
        select_choice(row, &entries, first_name, is_updating_row);
        state.set_property(selected_property, first_name);
    } else {
        select_choice(row, &entries, &saved_choice, is_updating_row);
    }
}

fn select_choice(
    row: &adw::ComboRow,
    entries: &[ChoiceEntry],
    choice: &str,
    is_updating_row: &Cell<bool>,
) {
    let chosen_name_position = entries
        .iter()
        .position(|entry| matches!(entry, ChoiceEntry::Name(name) if *name == choice));
    let nothing_chosen_position = entries
        .iter()
        .position(|entry| matches!(entry, ChoiceEntry::NothingChosen));
    let position = chosen_name_position
        .or(nothing_chosen_position)
        .map_or(gtk::INVALID_LIST_POSITION, |position| position as u32);

    is_updating_row.set(true);
    row.set_selected(position);
    is_updating_row.set(false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slider_reaches_its_highest_value_and_never_passes_it() {
        let steps = Steps {
            range: 0..=10,
            step: 4,
            unit: "",
        };
        for (value, kept) in [(0.0, 0), (5.0, 4), (9.0, 8), (10.0, 10)] {
            assert_eq!(steps.nearest_to(value), kept, "{value}");
        }
    }
}
