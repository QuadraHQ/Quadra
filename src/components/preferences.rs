use super::focus::{Button, button};
use super::icon::{self, Symbol};
use super::level::beside_or_below;
use super::motion::fading_ink;
use super::sizes::{
    BODY, BOX_TITLE, BUTTON_SIDE, CONTROL, CONTROL_GAP, ICON_GAP, PAGE_TITLE, READING_LINE,
    ROW_GAP, SEGMENT_SIDE, SEGMENTS_PADDING, SMALL, TAB, TAB_SIDE, TINY,
};
use super::style::{self, Emphasis, Look};
use crate::quadra::{Message, Page};
use iced::font::Weight;
use iced::widget::text::{IntoFragment, Wrapping};
use iced::widget::{Column, Row, Text, column, container, row, space, stack, text, tooltip};
use iced::{Alignment, Element, Length, Padding, Size};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};

const BOX_PADDING: [f32; 2] = [18.0, 20.0];
const NARROWEST_TEXT: f32 = 120.0;
const NARROW_SEGMENT_SIDE: f32 = 9.0;
const TAB_ICON: f32 = 16.0;
const WIDEST_TOOLTIP: f32 = 360.0;
const BELOW_HEADER: f32 = 6.0;

pub struct ListedRow {
    pub group: String,
    pub title: Option<String>,
    pub words: String,
}

#[derive(Default)]
struct Listing {
    without_group: Vec<(Option<String>, String)>,
    rows: Vec<ListedRow>,
}

thread_local! {
    static SEARCHED_WORDS: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
    static LAST_ROW_FOUND: Cell<Option<bool>> = const { Cell::new(None) };
    static LISTED: RefCell<Option<Listing>> = const { RefCell::new(None) };
    static ANYTHING_FOUND: Cell<bool> = const { Cell::new(false) };
}

pub fn searching<T>(query: &str, build: impl FnOnce() -> T) -> (T, bool) {
    let words = query.split_whitespace().map(str::to_lowercase).collect();
    SEARCHED_WORDS.set(Some(words));
    ANYTHING_FOUND.set(false);
    let built = build();
    SEARCHED_WORDS.set(None);
    LAST_ROW_FOUND.set(None);
    (built, ANYTHING_FOUND.take())
}

pub fn listed_rows<T>(build: impl FnOnce() -> T) -> Vec<ListedRow> {
    LISTED.set(Some(Listing::default()));
    build();
    let mut listing = LISTED.take().unwrap_or_default();
    listing.close_group("");
    listing.rows
}

pub fn is_listing() -> bool {
    LISTED.with_borrow(Option::is_some)
}

impl Listing {
    fn close_group(&mut self, group: &str) {
        let rows = self.without_group.drain(..);
        self.rows.extend(rows.map(|(title, words)| ListedRow {
            group: group.to_owned(),
            title,
            words,
        }));
    }
}

fn list_row(title: Option<&str>, words: &str) {
    LISTED.with_borrow_mut(|listed| {
        if let Some(listing) = listed {
            let title = title.map(str::to_owned);
            listing.without_group.push((title, words.to_owned()));
        }
    });
}

fn list_group(title: &str) {
    LISTED.with_borrow_mut(|listed| {
        if let Some(listing) = listed {
            listing.close_group(title);
        }
    });
}

pub fn is_searching() -> bool {
    SEARCHED_WORDS.with_borrow(Option::is_some)
}

fn is_found_in(text: &str) -> bool {
    let text = text.to_lowercase();
    SEARCHED_WORDS.with_borrow(|words| {
        words
            .as_ref()
            .is_none_or(|words| words.iter().all(|word| text.contains(word.as_str())))
    })
}

pub fn searchable<'a>(
    content: impl Into<Element<'a, Message>>,
    words: &str,
) -> Element<'a, Message> {
    list_row(None, words);
    if is_searching() {
        LAST_ROW_FOUND.set(Some(is_found_in(words)));
    }
    content.into()
}

pub fn body<'a>(look: Look, content: impl IntoFragment<'a>) -> Text<'a> {
    text(content)
        .font(look.font)
        .size(look.sized(BODY))
        .line_height(READING_LINE)
        .wrapping(Wrapping::WordOrGlyph)
}

pub fn caption<'a>(look: Look, content: impl IntoFragment<'a>) -> Text<'a> {
    text(content)
        .font(look.font)
        .size(look.sized(SMALL))
        .line_height(READING_LINE)
        .wrapping(Wrapping::WordOrGlyph)
        .style(style::dimmed(look))
}

pub fn title<'a>(look: Look, content: impl IntoFragment<'a>, size: f32) -> Text<'a> {
    text(content).size(look.sized(size)).font(iced::Font {
        weight: iced::font::Weight::Bold,
        ..look.font
    })
}

pub fn page_title<'a>(look: Look, page: Page) -> Element<'a, Message> {
    title(look, page.title(), PAGE_TITLE)
        .wrapping(Wrapping::None)
        .into()
}

fn control_label<'a>(look: Look, label: impl IntoFragment<'a>) -> Text<'a> {
    text(label)
        .font(look.font)
        .size(look.sized(BODY))
        .line_height(look.line())
        .wrapping(Wrapping::None)
}

fn choosable<'a>(
    look: Look,
    symbol: Option<Symbol>,
    label: impl IntoFragment<'a>,
    is_chosen: bool,
    padding: Padding,
) -> iced::widget::Button<'a, Message> {
    let label = label.into_fragment();
    let in_weight = |label, weight| {
        control_label(look, label).font(iced::Font {
            weight,
            ..look.font
        })
    };
    let weight = if is_chosen {
        Weight::Semibold
    } else {
        look.font.weight
    };
    let keeps_its_width =
        in_weight(label.clone(), Weight::Semibold).color(iced::Color::TRANSPARENT);
    let shown = container(in_weight(label, weight)).center_x(Length::Fill);
    let label = fading_ink(
        stack![keeps_its_width, shown],
        (look.dimmed, look.text),
        is_chosen,
    );
    let symbol = symbol.map(|symbol| {
        let color = if is_chosen { look.text } else { look.dimmed };
        icon::sized(symbol, color, TAB_ICON)
    });
    let content = row![]
        .push(symbol)
        .push(label)
        .spacing(ICON_GAP)
        .align_y(Alignment::Center);
    iced::widget::button(content)
        .padding(padding)
        .style(style::tab_in_group(look, is_chosen))
}

pub fn tab<'a>(
    look: Look,
    label: impl IntoFragment<'a>,
    is_chosen: bool,
) -> iced::widget::Button<'a, Message> {
    choosable(look, None, label, is_chosen, look.inside(TAB, TAB_SIDE))
}

pub fn tab_with_symbol<'a>(
    look: Look,
    symbol: Symbol,
    label: impl IntoFragment<'a>,
    is_chosen: bool,
) -> iced::widget::Button<'a, Message> {
    let padding = look.inside(TAB, TAB_SIDE);
    choosable(look, Some(symbol), label, is_chosen, padding)
}

pub fn segment<'a>(
    look: Look,
    label: impl IntoFragment<'a>,
    is_chosen: bool,
) -> iced::widget::Button<'a, Message> {
    let height = CONTROL - SEGMENTS_PADDING * 2.0;
    choosable(
        look.inner(),
        None,
        label,
        is_chosen,
        look.inside(
            height,
            if look.is_narrow {
                NARROW_SEGMENT_SIDE
            } else {
                SEGMENT_SIDE
            },
        ),
    )
}

pub fn in_segments<'a>(
    look: Look,
    segments: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    container(segments)
        .padding(SEGMENTS_PADDING)
        .style(style::segments(look))
        .into()
}

pub fn quiet_button<'a>(
    look: Look,
    symbol: Option<Symbol>,
    label: impl IntoFragment<'a>,
) -> Button<'a> {
    let symbol = symbol.map(|symbol| icon::sized(symbol, look.dimmed, TINY));
    let content = row![]
        .push(symbol)
        .push(control_label(look, label))
        .spacing(ICON_GAP)
        .align_y(Alignment::Center);
    button(content)
        .padding(look.inside(CONTROL, 0.0))
        .style(style::quiet(look))
}

fn button_label<'a>(look: Look, label: impl IntoFragment<'a>, emphasis: Emphasis) -> Text<'a> {
    let label = control_label(look, label);
    if emphasis == Emphasis::Suggested {
        label.font(iced::Font {
            weight: iced::font::Weight::Semibold,
            ..look.font
        })
    } else {
        label
    }
}

pub fn push_button<'a>(look: Look, label: impl IntoFragment<'a>, emphasis: Emphasis) -> Button<'a> {
    button(button_label(look, label, emphasis))
        .padding(look.inside(CONTROL, BUTTON_SIDE))
        .style(style::emphasized(look, emphasis))
}

pub fn wide_button<'a>(look: Look, label: impl IntoFragment<'a>, emphasis: Emphasis) -> Button<'a> {
    let label = button_label(look, label, emphasis);
    button(label.width(Length::Fill).center())
        .padding(look.inside(CONTROL, BUTTON_SIDE))
        .width(Length::Fill)
        .style(style::emphasized(look, emphasis))
}

pub fn symbol_button<'a>(
    look: Look,
    symbol: Symbol,
    label: impl IntoFragment<'a>,
    emphasis: Emphasis,
) -> Button<'a> {
    let color = match emphasis {
        Emphasis::Suggested => look.on_accent,
        Emphasis::Destructive => look.destructive,
        Emphasis::Normal | Emphasis::Outlined | Emphasis::Waiting | Emphasis::Flat => look.text,
    };
    let content = row![
        icon::tinted(symbol, color),
        button_label(look, label, emphasis)
    ]
    .spacing(ICON_GAP)
    .align_y(Alignment::Center);
    button(content)
        .padding(look.inside(CONTROL, BUTTON_SIDE))
        .style(style::emphasized(look, emphasis))
}

pub fn icon_button<'a>(
    look: Look,
    symbol: Symbol,
    explanation: &'a str,
    on_press: Option<Message>,
) -> Element<'a, Message> {
    let button = button(icon::symbol(symbol, look))
        .padding(look.around_icon())
        .style(style::emphasized(look, Emphasis::Flat))
        .on_press_maybe(on_press);
    with_tooltip(look, button, explanation)
}

pub fn with_tooltip<'a>(
    look: Look,
    content: impl Into<Element<'a, Message>>,
    explanation: impl IntoFragment<'a>,
) -> Element<'a, Message> {
    tooltip(
        content,
        container(caption(look, explanation).style(move |_| text::Style {
            color: Some(look.text),
        }))
        .max_width(WIDEST_TOOLTIP)
        .padding([4, 8])
        .style(style::tooltip(look)),
        tooltip::Position::Top,
    )
    .gap(4)
    .into()
}

pub struct PreferenceRow<'a> {
    look: Look,
    title_length: usize,
    words: String,
    title: Text<'a>,
    subtitle: Option<Text<'a>>,
    prefix: Option<Element<'a, Message>>,
    suffixes: Vec<Element<'a, Message>>,
    enabled: bool,
    has_controls_below: bool,
    details: Option<Cow<'a, str>>,
    is_setting: bool,
}

pub fn preference_row<'a>(look: Look, title: impl IntoFragment<'a>) -> PreferenceRow<'a> {
    let title = title.into_fragment();
    PreferenceRow {
        look,
        title_length: title.len(),
        words: title.to_string(),
        title: body(look, title),
        subtitle: None,
        prefix: None,
        suffixes: Vec::new(),
        enabled: true,
        has_controls_below: false,
        details: None,
        is_setting: true,
    }
}

impl<'a> PreferenceRow<'a> {
    pub fn subtitle(mut self, subtitle: impl IntoFragment<'a>) -> Self {
        let subtitle = subtitle.into_fragment();
        self.words.push(' ');
        self.words.push_str(&subtitle);
        self.subtitle = Some(caption(self.look, subtitle));
        self
    }

    pub fn subtitle_maybe(self, subtitle: Option<impl IntoFragment<'a>>) -> Self {
        match subtitle {
            Some(subtitle) => self.subtitle(subtitle),
            None => self,
        }
    }

    pub fn monospace_subtitle(mut self, subtitle: impl IntoFragment<'a>) -> Self {
        let subtitle = subtitle.into_fragment();
        self.words.push(' ');
        self.words.push_str(&subtitle);
        self.subtitle = Some(
            caption(self.look, subtitle)
                .font(self.look.mono)
                .size(self.look.sized(TINY)),
        );
        self
    }

    pub fn prefix(mut self, prefix: impl Into<Element<'a, Message>>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<Element<'a, Message>>) -> Self {
        self.suffixes.push(suffix.into());
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn details(mut self, details: impl Into<Cow<'a, str>>) -> Self {
        let details = details.into();
        self.words.push(' ');
        self.words.push_str(&details);
        self.details = Some(match self.details.take() {
            Some(earlier) => format!("{earlier}\n{details}").into(),
            None => details,
        });
        self
    }

    pub fn not_a_setting(mut self) -> Self {
        self.is_setting = false;
        self
    }

    pub fn controls_below(mut self, below: bool) -> Self {
        self.has_controls_below = below;
        self
    }
}

impl<'a> From<PreferenceRow<'a>> for Element<'a, Message> {
    fn from(preference: PreferenceRow<'a>) -> Self {
        if is_searching() {
            LAST_ROW_FOUND.set(Some(is_found_in(&preference.words)));
        }
        if preference.is_setting {
            list_row(
                Some(&preference.words[..preference.title_length]),
                &preference.words,
            );
        }
        let look = preference.look;
        let dimmed_if_disabled = move |_: &iced::Theme| text::Style {
            color: Some(if preference.enabled {
                look.text
            } else {
                look.dimmed
            }),
        };
        let labels = Column::new()
            .push(preference.title.style(dimmed_if_disabled))
            .push(preference.subtitle)
            .width(Length::Fill);
        let labels: Element<'a, Message> = match preference.details {
            Some(details) => with_tooltip(look, labels, details),
            None => labels.into(),
        };

        let mut content = row![].spacing(ROW_GAP).align_y(Alignment::Center);
        if let Some(prefix) = preference.prefix {
            content = content.push(prefix);
        }
        let has_controls = !preference.suffixes.is_empty();
        let controls = Row::with_children(preference.suffixes)
            .spacing(CONTROL_GAP)
            .align_y(Alignment::Center);
        content = if preference.has_controls_below {
            content.push(
                column![labels, controls]
                    .spacing(ICON_GAP)
                    .width(Length::Fill),
            )
        } else if !has_controls {
            content.push(labels)
        } else if iced::advanced::Widget::size(&controls).width.is_fill() {
            content
                .push(container(labels).width(Length::Fill))
                .push(controls)
        } else {
            content.push(beside_or_below(
                labels,
                controls.into(),
                look.sized(NARROWEST_TEXT),
                Size::new(ROW_GAP, ICON_GAP),
            ))
        };

        container(content)
            .padding(Padding::from([look.row_padding, 0.0]))
            .width(Length::Fill)
            .into()
    }
}

pub fn row_height_floor<'a>(
    look: Look,
    content: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    row![
        space().height(look.sized(CONTROL) + look.row_padding * 2.0),
        content.into()
    ]
    .align_y(Alignment::Center)
    .into()
}

pub struct PreferenceGroup<'a> {
    look: Look,
    listed_title: Option<String>,
    title_is_found: bool,
    title: Option<Text<'a>>,
    description: Option<Text<'a>>,
    header_suffix: Option<Element<'a, Message>>,
    is_filled: bool,
    rows: Vec<Element<'a, Message>>,
}

pub fn preference_group<'a>(look: Look) -> PreferenceGroup<'a> {
    PreferenceGroup {
        look,
        listed_title: None,
        title_is_found: false,
        title: None,
        description: None,
        header_suffix: None,
        is_filled: false,
        rows: Vec::new(),
    }
}

impl<'a> PreferenceGroup<'a> {
    pub fn title(mut self, title: impl IntoFragment<'a>) -> Self {
        let title = title.into_fragment();
        self.listed_title = is_listing().then(|| title.to_string());
        self.title_is_found = is_searching() && is_found_in(&title);
        self.title = Some(self::title(self.look, title, BOX_TITLE));
        self
    }

    pub fn description(mut self, description: impl IntoFragment<'a>) -> Self {
        self.description = Some(caption(self.look, description));
        self
    }

    pub fn filled(mut self) -> Self {
        self.is_filled = true;
        self
    }

    pub fn header_suffix(mut self, suffix: impl Into<Element<'a, Message>>) -> Self {
        self.header_suffix = Some(suffix.into());
        self
    }

    pub fn push(mut self, row: impl Into<Element<'a, Message>>) -> Self {
        let row = row.into();
        let is_found = LAST_ROW_FOUND.take() == Some(true);
        if !is_searching() || self.title_is_found || is_found {
            ANYTHING_FOUND.set(true);
            self.rows.push(row_height_floor(self.look, row));
        }
        self
    }

    pub fn push_plain(mut self, content: impl Into<Element<'a, Message>>) -> Self {
        let content = content.into();
        let is_found = LAST_ROW_FOUND.take() == Some(true);
        if !is_searching() || self.title_is_found || is_found {
            ANYTHING_FOUND.set(true);
            self.rows.push(content);
        }
        self
    }

    pub fn push_maybe(self, row: Option<impl Into<Element<'a, Message>>>) -> Self {
        match row {
            Some(row) => self.push(row),
            None => self,
        }
    }

    pub fn extend(self, rows: impl IntoIterator<Item = impl Into<Element<'a, Message>>>) -> Self {
        rows.into_iter().fold(self, Self::push)
    }
}

impl<'a> From<PreferenceGroup<'a>> for Element<'a, Message> {
    fn from(group: PreferenceGroup<'a>) -> Self {
        list_group(group.listed_title.as_deref().unwrap_or_default());
        if is_searching() && group.rows.is_empty() {
            return Element::from(None::<Element<'a, Message>>);
        }
        let look = group.look;
        let has_header = group.title.is_some() || group.description.is_some();
        let labels = column![]
            .push(group.title)
            .push(group.description)
            .width(Length::Fill);
        let header = row![labels]
            .push(group.header_suffix)
            .spacing(8)
            .align_y(Alignment::Center);

        let mut content = Column::new();
        if has_header {
            content = content.push(container(header).padding(Padding::ZERO.bottom(BELOW_HEADER)));
        }
        let content = group.rows.into_iter().fold(content, Column::push);
        container(content)
            .padding(BOX_PADDING)
            .width(Length::Fill)
            .style(style::settings_box(look, group.is_filled))
            .into()
    }
}
