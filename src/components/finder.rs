use super::focus;
use super::icon::{self, Symbol};
use super::one_line::one_line;
use super::preferences::body;
use super::sizes::{BODY, CONTROL, CONTROL_GAP, LARGE, LIST_RIGHT, TINY};
use super::style::{self, Look};
use crate::quadra::Message;
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{
    Column, button, center_x, column, container, mouse_area, opaque, row, scrollable, text,
    text_input,
};
use iced::{Alignment, Element, Event, Length, Task, event, window};

const FIELD: &str = "finder";
const RESULTS: &str = "finder-results";
const WIDTH: f32 = 620.0;
const SIDE: f32 = 20.0;
const LARGE_LINE: f32 = 24.0;
const SEARCH_ICON: f32 = 16.0;
const TALLEST_RESULTS: f32 = 440.0;
const FROM_TOP: f32 = 110.0;
const MOST_RESULTS: usize = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Games,
    Loadouts,
    Settings,
    Themes,
    Actions,
    Places,
}

impl Group {
    fn title(self) -> &'static str {
        match self {
            Self::Games => "Games",
            Self::Loadouts => "Loadouts",
            Self::Settings => "Settings",
            Self::Themes => "Themes",
            Self::Actions => "Actions",
            Self::Places => "Places",
        }
    }

    fn most_results(self) -> usize {
        match self {
            Self::Settings => 5,
            Self::Games | Self::Loadouts => 3,
            Self::Themes | Self::Actions | Self::Places => 2,
        }
    }

    fn shows_before_typing(self) -> bool {
        matches!(self, Self::Games | Self::Loadouts | Self::Places)
    }
}

#[derive(Debug, Clone)]
pub struct Entry {
    group: Group,
    label: String,
    detail: String,
    words: String,
    choose: Message,
}

impl Entry {
    pub fn new(group: Group, label: impl Into<String>, choose: Message) -> Self {
        let label = label.into();
        Self {
            group,
            words: format!("{} {label}", group.title()).to_lowercase(),
            label,
            detail: match group {
                Group::Loadouts | Group::Themes => "Use".to_owned(),
                _ => String::new(),
            },
            choose,
        }
    }

    pub fn group(&self) -> Group {
        self.group
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    pub fn also_found_by(mut self, words: &str) -> Self {
        self.words.push(' ');
        self.words.push_str(&words.to_lowercase());
        self
    }
}

#[derive(Debug, Clone)]
pub enum FinderMessage {
    Open,
    Close,
    Typed(String),
    Up,
    Down,
    Choose(usize),
    ChooseSelected,
}

pub struct Finder {
    entries: Vec<Entry>,
    query: String,
    results: Vec<usize>,
    selected: usize,
}

impl Finder {
    pub fn new(entries: Vec<Entry>) -> Self {
        let mut finder = Self {
            entries,
            query: String::new(),
            results: Vec::new(),
            selected: 0,
        };
        finder.find();
        finder
    }

    pub fn focus() -> Task<Message> {
        iced::widget::operation::focus(FIELD)
    }

    pub fn show_selected<T: Send + 'static>(&self) -> Task<T> {
        let last = self.results.len().saturating_sub(1).max(1);
        iced::widget::operation::snap_to(
            RESULTS,
            scrollable::RelativeOffset {
                x: 0.0,
                y: self.selected as f32 / last as f32,
            },
        )
    }

    pub fn typed(&mut self, query: String) {
        self.query = query;
        self.selected = 0;
        self.find();
    }

    pub fn select_next(&mut self) {
        if !self.results.is_empty() {
            self.selected = (self.selected + 1) % self.results.len();
        }
    }

    pub fn select_previous(&mut self) {
        if !self.results.is_empty() {
            self.selected = (self.selected + self.results.len() - 1) % self.results.len();
        }
    }

    pub fn chosen(&self, position: usize) -> Option<Message> {
        let entry = *self.results.get(position)?;
        Some(self.entries[entry].choose.clone())
    }

    pub fn selected(&self) -> Option<Message> {
        self.chosen(self.selected)
    }

    fn find(&mut self) {
        let query = self.query.to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        let mut found: Vec<usize> = (0..self.entries.len())
            .filter(|&position| {
                let entry = &self.entries[position];
                if words.is_empty() {
                    entry.group.shows_before_typing()
                } else {
                    words.iter().all(|word| entry.words.contains(word))
                }
            })
            .collect();
        found.sort_by_key(|&position| {
            let entry = &self.entries[position];
            let label = entry.label.to_lowercase();
            let is_in_label = words.iter().all(|word| label.contains(word));
            (entry.group as usize, !is_in_label)
        });
        let mut group = None;
        let mut shown_of_group = 0;
        found.retain(|&position| {
            let next = self.entries[position].group;
            if group != Some(next) {
                group = Some(next);
                shown_of_group = 0;
            }
            shown_of_group += 1;
            shown_of_group <= next.most_results() || (words.is_empty() && next == Group::Places)
        });
        if !words.is_empty() {
            found.truncate(MOST_RESULTS);
        }
        self.results = found;
    }

    pub fn view(&self, look: Look) -> Element<'_, Message> {
        let line = look.sized(LARGE_LINE);
        let field = text_input("Search games, settings and actions", &self.query)
            .id(FIELD)
            .font(look.font)
            .size(look.sized(LARGE))
            .line_height(iced::widget::text::LineHeight::Absolute(line.into()))
            .padding([17.0, SIDE])
            .style(style::finder_field(look))
            .on_input(|query| Message::Finder(FinderMessage::Typed(query)));

        let mut results = Column::new();
        let mut group = None;
        for (position, &entry) in self.results.iter().enumerate() {
            let entry = &self.entries[entry];
            if group != Some(entry.group) {
                group = Some(entry.group);
                results = results.push(group_title(entry.group, look));
            }
            results = results.push(result_row(entry, position, position == self.selected, look));
        }
        if self.results.is_empty() {
            let nothing = "Nothing matches. Try a game, a setting or an action.";
            results = results.push(
                container(body(look, nothing).style(style::dimmed(look))).padding([9.0, SIDE]),
            );
        }
        let results = container(
            scrollable(results.padding(iced::padding::bottom(8)))
                .id(RESULTS)
                .style(style::scrollbar(look))
                .width(Length::Fill),
        )
        .max_height(TALLEST_RESULTS);
        let panel = container(column![field, results])
            .max_width(WIDTH)
            .clip(true)
            .style(style::finder_panel(look));
        let shade = container(center_x(opaque(panel)))
            .padding(iced::padding::top(FROM_TOP).horizontal(16).bottom(16))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(style::finder_shade(look));
        opaque(mouse_area(shade).on_press(Message::Finder(FinderMessage::Close)))
    }
}

fn group_title<'a>(group: Group, look: Look) -> Element<'a, Message> {
    let title = text(group.title())
        .size(look.sized(TINY))
        .font(iced::Font {
            weight: iced::font::Weight::Semibold,
            ..look.font
        })
        .color(look.dimmed);
    container(title)
        .padding(iced::padding::top(8).left(SIDE).bottom(2))
        .into()
}

fn result_row<'a>(
    entry: &'a Entry,
    position: usize,
    is_selected: bool,
    look: Look,
) -> Element<'a, Message> {
    let label = one_line(&*entry.label, look.font, look.sized(BODY), look.line())
        .color(look.text)
        .fills();
    let detail = text(entry.detail.as_str())
        .font(look.font)
        .size(look.sized(BODY))
        .line_height(look.line())
        .color(if is_selected { look.text } else { look.dimmed })
        .wrapping(text::Wrapping::None);
    button(
        row![label, detail]
            .spacing(CONTROL_GAP)
            .align_y(Alignment::Center),
    )
    .padding([9.0, SIDE])
    .width(Length::Fill)
    .style(style::finder_result(look, is_selected))
    .on_press(Message::Finder(FinderMessage::Choose(position)))
    .into()
}

pub fn search_button<'a>(look: Look, fits_label: bool) -> Element<'a, Message> {
    let label = fits_label.then(|| {
        text("Search")
            .font(look.font)
            .size(look.sized(BODY))
            .line_height(look.line())
    });
    let content = row![icon::sized(Symbol::Search, look.dimmed, SEARCH_ICON)]
        .push(label)
        .spacing(CONTROL_GAP)
        .align_y(Alignment::Center);
    focus::button(content)
        .padding(look.inside(CONTROL, LIST_RIGHT))
        .style(style::search(look))
        .on_press(Message::Finder(FinderMessage::Open))
        .into()
}

pub fn opening_keys(event: Event, _: event::Status, _: window::Id) -> Option<Message> {
    match event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Character(key),
            modifiers,
            ..
        }) if modifiers.command() && matches!(key.as_str(), "k" | "f") => {
            Some(Message::Finder(FinderMessage::Open))
        }
        _ => None,
    }
}

pub fn moving_keys(event: Event, _: event::Status, _: window::Id) -> Option<Message> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(key),
        repeat,
        ..
    }) = event
    else {
        return None;
    };
    let message = match key {
        Named::ArrowUp => FinderMessage::Up,
        Named::ArrowDown => FinderMessage::Down,
        Named::Enter if !repeat => FinderMessage::ChooseSelected,
        Named::Escape => FinderMessage::Close,
        _ => return None,
    };
    Some(Message::Finder(message))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finder(query: &str) -> Finder {
        let entry = |group, label: &str| Entry::new(group, label, Message::Ignored);
        let mut entries = vec![
            entry(Group::Settings, "Late warp").also_found_by("mouse movement"),
            entry(Group::Settings, "Video memory (MB)").also_found_by("warp"),
            entry(Group::Themes, "Wave"),
            entry(Group::Actions, "Open Roblox"),
            entry(Group::Places, "Tune"),
        ];
        for number in 0..12 {
            entries.push(entry(Group::Games, &format!("Warp Racers {number}")));
        }
        let mut finder = Finder::new(entries);
        finder.typed(query.to_owned());
        finder
    }

    fn labels(finder: &Finder) -> Vec<&str> {
        finder
            .results
            .iter()
            .map(|&entry| finder.entries[entry].label.as_str())
            .collect()
    }

    #[test]
    fn words_match_in_any_order() {
        assert_eq!(labels(&finder("warp late")), ["Late warp"]);
        assert_eq!(labels(&finder("MOUSE late")), ["Late warp"]);
    }

    #[test]
    fn games_come_first_and_titles_before_descriptions() {
        let finder = finder("warp");
        assert_eq!(
            labels(&finder),
            [
                "Warp Racers 0",
                "Warp Racers 1",
                "Warp Racers 2",
                "Late warp",
                "Video memory (MB)"
            ]
        );
    }

    #[test]
    fn nothing_found_chooses_nothing() {
        let mut finder = finder("nothing like this");
        assert!(finder.selected().is_none());
        finder.select_next();
        finder.select_previous();
        assert!(finder.selected().is_none());
    }

    #[test]
    fn before_typing_there_are_games_and_places() {
        let finder = finder("");
        assert_eq!(
            labels(&finder),
            ["Warp Racers 0", "Warp Racers 1", "Warp Racers 2", "Tune"]
        );
    }

    #[test]
    fn moving_past_the_end_starts_over() {
        let mut finder = finder("warp");
        finder.select_previous();
        assert_eq!(finder.selected, 4);
        finder.select_next();
        assert_eq!(finder.selected, 0);
    }
}
