use super::fields::CARET;
use super::focus;
use super::icon::{self, Symbol};
use super::motion::{UNFOLDS_FROM, appears};
use super::one_line::one_line;
use super::preferences::{PreferenceRow, preference_row};
use super::sizes::{CONTROL, ICON_GAP, LIST_LEFT, LIST_RIGHT, SMALL};
use super::style::{self, Look};
use crate::quadra::{Message, act};
use crate::state::{AppState, Picker};
use iced::advanced::widget::Id;
use iced::widget::{button, column, container, row, space, text};
use iced::{Alignment, Background, Border, Color, Element, Length, border};

const OPENER_WIDTH: f32 = 180.0;
const CARD_SPACING: f32 = 10.0;
const LABEL_HEIGHT: f32 = 30.0;

pub struct Opener<'a> {
    pub picker: Picker,
    pub title: &'a str,
    pub subtitle: &'a str,
    pub shown: Element<'a, Message>,
}

pub fn opener_id(picker: Picker) -> Id {
    Id::from(format!("opener-{picker:?}"))
}

pub fn picker_row<'a>(state: &AppState, look: Look, opener: Opener<'a>) -> PreferenceRow<'a> {
    let picker = opener.picker;
    let is_open = state.open_picker() == picker;
    let caret = if is_open {
        Symbol::Collapse
    } else {
        Symbol::Expand
    };
    let content = row![
        container(opener.shown).width(Length::Fill).clip(true),
        icon::sized(caret, look.dimmed, CARET),
    ]
    .spacing(LIST_RIGHT)
    .align_y(Alignment::Center);
    let toggle = focus::button(content)
        .id(opener_id(picker))
        .padding(look.inside(CONTROL, LIST_LEFT).right(LIST_RIGHT))
        .width(look.sized(OPENER_WIDTH))
        .on_press(act(move |state| {
            state.set_open_picker(if is_open { Picker::None } else { picker });
        }))
        .style(style::opener(look));
    preference_row(look, opener.title)
        .subtitle(opener.subtitle)
        .suffix(toggle)
}

pub fn picker_grid<'a>(
    cards: impl IntoIterator<Item = Element<'a, Message>>,
    per_row: usize,
) -> Element<'a, Message> {
    let mut rows = column![].spacing(CARD_SPACING);
    let mut cards = cards.into_iter().peekable();
    while cards.peek().is_some() {
        let mut grid_row = row![].spacing(CARD_SPACING);
        for _ in 0..per_row {
            grid_row = grid_row.push(match cards.next() {
                Some(card) => card,
                None => space().width(Length::Fill).into(),
            });
        }
        rows = rows.push(grid_row);
    }
    let grid = container(rows)
        .padding(iced::padding::vertical(ICON_GAP))
        .width(Length::Fill);
    appears(grid, UNFOLDS_FROM)
}

pub struct Card<'a> {
    pub preview: Element<'a, Message>,
    pub preview_height: f32,
    pub preview_background: Background,
    pub label: String,
    pub is_chosen: bool,
    pub on_press: Message,
}

pub fn picker_card<'a>(look: Look, card: Card<'a>) -> Element<'a, Message> {
    let preview_background = card.preview_background;
    let preview = container(card.preview)
        .height(card.preview_height)
        .width(Length::Fill)
        .clip(true)
        .style(move |_| container::Style {
            background: Some(preview_background),
            border: Border {
                radius: border::top(look.radius),
                ..Border::default()
            },
            ..container::Style::default()
        });
    let label = container(
        one_line(card.label, look.font, look.sized(SMALL), look.line())
            .color(look.text)
            .fills(),
    )
    .padding([5, 9]);
    focus::button(column![preview, label])
        .padding(0)
        .width(Length::Fill)
        .on_press(card.on_press)
        .style(card_button(look, card.is_chosen))
        .into()
}

pub fn adding_card<'a>(
    look: Look,
    caption: &'a str,
    height: f32,
    on_press: Message,
) -> Element<'a, Message> {
    let content = column![
        icon::tinted(Symbol::Add, look.dimmed),
        text(caption)
            .font(look.font)
            .size(look.sized(SMALL))
            .color(look.dimmed),
    ]
    .spacing(6)
    .align_x(Alignment::Center);
    focus::button(
        container(content)
            .center_x(Length::Fill)
            .center_y(height + LABEL_HEIGHT),
    )
    .padding(0)
    .width(Length::Fill)
    .on_press(on_press)
    .style(card_button(look, false))
    .into()
}

pub fn card_button(
    look: Look,
    is_chosen: bool,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| button::Style {
        background: Some(Background::Color(match status {
            button::Status::Hovered | button::Status::Pressed => look.hovered,
            button::Status::Active | button::Status::Disabled => Color::TRANSPARENT,
        })),
        border: Border {
            color: if is_chosen {
                look.accent
            } else {
                look.strong_border
            },
            width: if is_chosen { 2.0 } else { 1.0 },
            radius: look.radius.into(),
        },
        text_color: look.text,
        ..button::Style::default()
    }
}

pub fn choosing(chosen: impl Fn(&AppState) + Send + Sync + 'static) -> Message {
    act(move |state| {
        chosen(state);
        state.set_open_picker(Picker::None);
    })
}
