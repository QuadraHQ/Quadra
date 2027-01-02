use crate::backend;
use crate::i18n::tr;
use crate::state::{AppState, Choice};
use gtk::glib;
use gtk::prelude::*;
use std::cell::RefCell;
use std::ops::RangeInclusive;
use std::rc::Rc;

pub type Adjust = Rc<dyn Fn(&AppState, i32)>;
pub type Apply = Rc<dyn Fn(&AppState, &Notices, &str) -> Result<(), String>>;
pub type Perform = Rc<dyn Fn(&AppState, &Notices)>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandToRun {
    pub reason: String,
    pub command: String,
}

#[derive(Clone, Default)]
pub struct Notices {
    text: Rc<RefCell<String>>,
    command_to_run: Rc<RefCell<Option<CommandToRun>>>,
}

impl Notices {
    pub fn say(&self, text: impl Into<String>) {
        self.text.replace(text.into());
    }

    pub fn current(&self) -> String {
        self.text.borrow().clone()
    }

    pub fn clear(&self) {
        self.text.borrow_mut().clear();
    }

    pub fn show_command(&self, command_to_run: CommandToRun) {
        self.command_to_run.replace(Some(command_to_run));
    }

    pub fn take_command(&self) -> Option<CommandToRun> {
        self.command_to_run.take()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    PlayerEnvironment,
    StudioEnvironment,
    PlayerFlags,
    StudioFlags,
}

#[derive(Clone)]
pub struct Edit {
    pub prompt: String,
    pub initial: String,
    pub apply: Apply,
}

#[derive(Clone)]
pub struct Run {
    pub confirm: Option<String>,
    pub perform: Perform,
}

#[derive(Clone)]
pub struct Row {
    pub label: String,
    pub value: String,
    pub hint: String,
    pub enabled: bool,
    pub header: bool,
    pub adjust: Option<Adjust>,
    pub after_adjusting: Option<Perform>,
    pub edit: Option<Edit>,
    pub open: Option<Page>,
    pub run: Option<Run>,
    pub removal: Option<Run>,
}

impl Row {
    fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            hint: String::new(),
            enabled: true,
            header: false,
            adjust: None,
            after_adjusting: None,
            edit: None,
            open: None,
            run: None,
            removal: None,
        }
    }

    pub fn header(label: &str) -> Self {
        Self {
            header: true,
            ..Self::new(label, "")
        }
    }

    pub fn info(label: &str, value: impl Into<String>) -> Self {
        Self::new(label, value)
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn disabled_when(mut self, condition: bool) -> Self {
        self.enabled &= !condition;
        self
    }

    pub fn adjustable(
        label: &str,
        value: impl Into<String>,
        adjust: impl Fn(&AppState, i32) + 'static,
    ) -> Self {
        Self {
            adjust: Some(Rc::new(adjust)),
            ..Self::new(label, value)
        }
    }

    pub fn editable(
        label: &str,
        value: impl Into<String>,
        prompt: &str,
        initial: impl Into<String>,
        apply: impl Fn(&AppState, &Notices, &str) -> Result<(), String> + 'static,
    ) -> Self {
        Self {
            edit: Some(Edit {
                prompt: prompt.to_owned(),
                initial: initial.into(),
                apply: Rc::new(apply),
            }),
            ..Self::new(label, value)
        }
    }

    pub fn with_edit(
        mut self,
        prompt: &str,
        initial: impl Into<String>,
        apply: impl Fn(&AppState, &Notices, &str) -> Result<(), String> + 'static,
    ) -> Self {
        self.edit = Some(Edit {
            prompt: prompt.to_owned(),
            initial: initial.into(),
            apply: Rc::new(apply),
        });
        self
    }

    pub fn action(
        label: &str,
        value: impl Into<String>,
        confirm: Option<&str>,
        perform: impl Fn(&AppState, &Notices) + 'static,
    ) -> Self {
        Self {
            run: Some(Run {
                confirm: confirm.map(str::to_owned),
                perform: Rc::new(perform),
            }),
            ..Self::new(label, value)
        }
    }

    pub fn removable(
        mut self,
        confirm: String,
        perform: impl Fn(&AppState, &Notices) + 'static,
    ) -> Self {
        self.removal = Some(Run {
            confirm: Some(confirm),
            perform: Rc::new(perform),
        });
        self
    }

    pub fn with_adjust(mut self, adjust: impl Fn(&AppState, i32) + 'static) -> Self {
        self.adjust = Some(Rc::new(adjust));
        self
    }

    pub fn after_adjusting(mut self, perform: impl Fn(&AppState, &Notices) + 'static) -> Self {
        self.after_adjusting = Some(Rc::new(perform));
        self
    }

    pub fn page(label: &str, value: impl Into<String>, page: Page) -> Self {
        Self {
            open: Some(page),
            ..Self::new(label, value)
        }
    }

    pub fn is_selectable(&self) -> bool {
        !self.header
            && (self.adjust.is_some()
                || self.edit.is_some()
                || self.open.is_some()
                || self.run.is_some())
    }
}

#[derive(Clone, Default)]
pub struct Selection {
    index: usize,
    label: String,
}

impl Selection {
    pub fn at(rows: &[Row], index: usize) -> Self {
        Self {
            index,
            label: rows
                .get(index)
                .map(|row| row.label.clone())
                .unwrap_or_default(),
        }
    }

    pub fn index_in(&self, rows: &[Row]) -> usize {
        let is_selected_row = |row: &Row| row.is_selectable() && row.label == self.label;
        if rows.get(self.index).is_some_and(is_selected_row) {
            return self.index;
        }
        rows.iter().position(is_selected_row).unwrap_or(self.index)
    }
}

pub fn cycled_index(length: usize, current: Option<usize>, direction: i32) -> usize {
    if length == 0 {
        return 0;
    }
    let current = current.unwrap_or(0) as i64;
    (current + i64::from(direction)).rem_euclid(length as i64) as usize
}

pub fn next_selectable(rows: &[Row], from: usize, direction: i32) -> usize {
    let length = rows.len();
    let mut index = from.min(length.saturating_sub(1));
    for _ in 0..length {
        index = cycled_index(length, Some(index), direction);
        if rows[index].is_selectable() {
            return index;
        }
    }
    from
}

pub fn first_selectable(rows: &[Row]) -> usize {
    rows.iter().position(Row::is_selectable).unwrap_or(0)
}

pub fn stepped(value: u32, direction: i32, step: u32, range: &RangeInclusive<u32>) -> u32 {
    let moved = i64::from(value) + i64::from(direction) * i64::from(step);
    moved.clamp(i64::from(*range.start()), i64::from(*range.end())) as u32
}

pub fn parse_in_range(text: &str, range: &RangeInclusive<u32>) -> Result<u32, String> {
    let number: u32 = text
        .trim()
        .parse()
        .map_err(|_| tr!("enter a whole number").to_owned())?;
    if range.contains(&number) {
        Ok(number)
    } else {
        Err(tr!(
            "enter a number from {start} to {end}",
            start = range.start(),
            end = range.end()
        ))
    }
}

pub fn toggle(state: &AppState, label: &str, property: &'static str) -> Row {
    let value = if state.property::<bool>(property) {
        tr!("on")
    } else {
        tr!("off")
    };
    Row::adjustable(label, value, move |state, _| {
        state.set_property(property, !state.property::<bool>(property));
    })
}

pub fn choice<T>(state: &AppState, label: &str, property: &'static str) -> Row
where
    T: Choice + glib::value::ValueType + Into<glib::Value>,
{
    let value = state.property::<T>(property).label().to_lowercase();
    Row::adjustable(label, value, move |state, direction| {
        let current = state.property::<T>(property);
        let position = T::ALL.iter().position(|choice| *choice == current);
        let next = T::ALL[cycled_index(T::ALL.len(), position, direction)];
        state.set_property(property, next);
    })
}

pub fn pick(
    state: &AppState,
    label: &str,
    property: &'static str,
    options_property: &'static str,
) -> Row {
    let value = crate::i18n::built_in(&state.property::<String>(property)).to_lowercase();
    Row::adjustable(label, value, move |state, direction| {
        let options = state.property::<Vec<String>>(options_property);
        let current = state.property::<String>(property);
        let position = options.iter().position(|option| *option == current);
        if let Some(next) = options.get(cycled_index(options.len(), position, direction)) {
            state.set_property(property, next);
        }
    })
}

pub fn pick_runner(
    state: &AppState,
    label: &str,
    property: &'static str,
    options_property: &'static str,
) -> Row {
    let selected = state.property::<String>(property);
    Row {
        value: backend::runner_label(state, &selected).to_lowercase(),
        ..pick(state, label, property, options_property)
    }
}

pub struct Count {
    pub range: RangeInclusive<u32>,
    pub step: u32,
    pub zero_means: &'static str,
    pub suffix: &'static str,
}

pub fn number(state: &AppState, label: &str, property: &'static str, count: Count) -> Row {
    let current = state.property::<u32>(property);
    let value = match current {
        0 if !count.zero_means.is_empty() => count.zero_means.to_owned(),
        value => format!("{value}{}", count.suffix),
    };
    let range = count.range.clone();
    let step = count.step;
    let prompt = format!("{label} ({}-{})", range.start(), range.end());
    Row::adjustable(label, value, move |state, direction| {
        let value = state.property::<u32>(property);
        state.set_property(property, stepped(value, direction, step, &range));
    })
    .with_edit(&prompt, current.to_string(), move |state, _, text| {
        let number = parse_in_range(text, &count.range)?;
        state.set_property(property, number);
        Ok(())
    })
}

pub fn path(state: &AppState, label: &str, property: &'static str) -> Row {
    let current = state.property::<String>(property);
    let value = if current.is_empty() {
        tr!("none").to_owned()
    } else {
        current.clone()
    };
    let prompt = tr!("{label} (a path, empty to clear)", label = label);
    Row::editable(label, value, &prompt, current, move |state, _, text| {
        let text = text.trim();
        if !text.is_empty() && !std::path::Path::new(text).exists() {
            return Err(tr!("that path doesn't exist").to_owned());
        }
        state.set_property(property, text.to_owned());
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Renderer, TuiAccent};

    fn state() -> AppState {
        glib::Object::new()
    }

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

    #[test]
    fn typed_numbers_must_be_whole_and_in_range() {
        assert_eq!(parse_in_range(" 150 ", &(25..=300)), Ok(150));
        assert!(parse_in_range("24", &(25..=300)).is_err());
        assert!(parse_in_range("1.5", &(25..=300)).is_err());
        assert!(parse_in_range("fast", &(25..=300)).is_err());
    }

    #[test]
    fn selection_skips_headers_and_wraps() {
        let rows = vec![
            Row::header("a"),
            Row::adjustable("one", "", |_, _| {}),
            Row::info("note", ""),
            Row::header("b"),
            Row::adjustable("two", "", |_, _| {}),
        ];
        assert_eq!(first_selectable(&rows), 1);
        assert_eq!(next_selectable(&rows, 1, 1), 4);
        assert_eq!(next_selectable(&rows, 4, 1), 1);
        assert_eq!(next_selectable(&rows, 1, -1), 4);
    }

    #[test]
    fn a_selection_stays_on_its_row_when_rows_above_it_come_and_go() {
        let action = |label: &str| Row::action(label, "", None, |_, _| {});
        let before = [
            Row::header("a"),
            action("install"),
            action("one"),
            action("two"),
        ];
        let selection = Selection::at(&before, 2);

        let without_install = [Row::header("a"), action("one"), action("two")];
        assert_eq!(selection.index_in(&without_install), 1);

        let with_more = [
            action("new"),
            Row::header("one"),
            action("zero"),
            action("one"),
        ];
        assert_eq!(selection.index_in(&with_more), 3);

        let without_the_row = [Row::header("a"), action("install"), action("two")];
        assert_eq!(selection.index_in(&without_the_row), 2);
    }

    #[test]
    fn a_toggle_row_flips_its_property() {
        let state = state();
        let row = toggle(&state, "mangohud overlay", "mangohud");
        assert_eq!(row.value, "off");
        (row.adjust.unwrap())(&state, 1);
        assert!(state.property::<bool>("mangohud"));
        assert_eq!(toggle(&state, "mangohud overlay", "mangohud").value, "on");
    }

    #[test]
    fn a_choice_row_cycles_through_the_choices() {
        let state = state();
        let row = choice::<Renderer>(&state, "renderer", "renderer");
        let adjust = row.adjust.unwrap();
        adjust(&state, 1);
        assert_eq!(state.property::<Renderer>("renderer"), Renderer::OpenGl);
        adjust(&state, 1);
        assert_eq!(state.property::<Renderer>("renderer"), Renderer::Metal);
        adjust(&state, -1);
        assert_eq!(state.property::<Renderer>("renderer"), Renderer::OpenGl);
        let accent = choice::<TuiAccent>(&state, "accent", "tui-accent");
        assert_eq!(accent.value, "quadra");
    }

    #[test]
    fn a_pick_row_cycles_through_the_options_property() {
        let state = state();
        state.set_property(
            "available-runners",
            vec!["Quadra".to_owned(), "Butter".to_owned()],
        );
        state.set_property("runner", "Quadra");
        let row = pick(&state, "runner", "runner", "available-runners");
        (row.adjust.unwrap())(&state, 1);
        assert_eq!(state.property::<String>("runner"), "Butter");
        assert_eq!(
            pick(&state, "runner", "runner", "available-runners").value,
            "butter"
        );
    }

    #[test]
    fn a_number_row_steps_and_accepts_typed_values() {
        let state = state();
        let count = || Count {
            range: 25..=300,
            step: 25,
            zero_means: "",
            suffix: "%",
        };
        state.set_property("tui-animation-speed", 100u32);
        let row = number(&state, "speed", "tui-animation-speed", count());
        assert_eq!(row.value, "100%");
        (row.adjust.clone().unwrap())(&state, 1);
        assert_eq!(state.property::<u32>("tui-animation-speed"), 125);

        let edit = row.edit.unwrap();
        assert!((edit.apply)(&state, &Notices::default(), "400").is_err());
        (edit.apply)(&state, &Notices::default(), "250").unwrap();
        assert_eq!(state.property::<u32>("tui-animation-speed"), 250);
    }

    #[test]
    fn a_path_row_rejects_missing_paths_and_clears_with_empty_text() {
        let state = state();
        let row = path(&state, "custom font", "custom-font");
        let apply = row.edit.unwrap().apply;
        assert!(apply(&state, &Notices::default(), "/definitely/not/here.ttf").is_err());
        apply(&state, &Notices::default(), "/").unwrap();
        assert_eq!(state.property::<String>("custom-font"), "/");
        apply(&state, &Notices::default(), "  ").unwrap();
        assert_eq!(state.property::<String>("custom-font"), "");
    }
}
