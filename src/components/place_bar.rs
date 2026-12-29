use super::choices::{Arrows, Item, choices};
use super::icon::{self, Symbol};
use super::motion::LONG;
use super::style::{self, Look};
use crate::quadra::{Message, Page};
use crate::state::BarPlace;
use iced::font::Weight;
use iced::widget::{Column, button, column, container, row, space, text};
use iced::{Alignment, Degrees, Element, Font, Length};

pub const WIDTH: f32 = 84.0;
pub const BOTTOM_HEIGHT: f32 = PLACE_HEIGHT + 10.0;
const SHADOW_REACHES: f32 = 14.0;
const BOTTOM_BELOW: f32 = 760.0;
const PLACE_WIDTH: f32 = 68.0;
const PLACE_HEIGHT: f32 = 58.0;
const ICON_SIZE: f32 = 24.0;
const LOGO_SIZE: f32 = 38.0;

pub fn is_at_bottom(window_width: f32, chosen: BarPlace) -> bool {
    window_width < BOTTOM_BELOW || chosen == BarPlace::Bottom
}

pub fn side_bar<'a>(look: Look, shown: Page) -> Element<'a, Message> {
    let places = [Page::Play, Page::Games, Page::Tune, Page::Theme]
        .map(|page| place(look, page, page == shown).into());
    let content = column![
        container(icon::sized(Symbol::Logo, look.accent_text, LOGO_SIZE)).padding([12, 0]),
        Column::with_children(places).spacing(4),
        space().height(Length::Fill),
        place(look, Page::Settings, shown == Page::Settings),
    ]
    .align_x(Alignment::Center)
    .width(WIDTH);
    let paths = [vec![1, 0], vec![1, 1], vec![1, 2], vec![1, 3], vec![3]];
    container(group(look, content, paths, shown))
        .padding(iced::padding::bottom(12))
        .height(Length::Fill)
        .style(style::bar(look))
        .into()
}

pub fn bottom_bar<'a>(look: Look, shown: Page) -> Element<'a, Message> {
    let places = Page::ALL.map(|page| place(look, page, page == shown).into());
    let paths = [0, 1, 2, 3, 4].map(|position| vec![position]);
    container(group(look, row(places).spacing(2), paths, shown))
        .padding(5)
        .center_x(Length::Fill)
        .style(style::bar(look))
        .into()
}

pub fn side_bar_shadow<'a>(look: Look) -> Element<'a, Message> {
    let shadow = container(space())
        .width(SHADOW_REACHES)
        .height(Length::Fill)
        .style(style::bar_shadow(look, Degrees(90.0)));
    container(shadow).padding(iced::padding::left(WIDTH)).into()
}

pub fn bottom_bar_shadow<'a>(look: Look) -> Element<'a, Message> {
    let shadow = container(space())
        .width(Length::Fill)
        .height(SHADOW_REACHES)
        .style(style::bar_shadow(look, Degrees(0.0)));
    container(shadow)
        .padding(iced::padding::bottom(BOTTOM_HEIGHT))
        .align_bottom(Length::Fill)
        .into()
}

fn group<'a>(
    look: Look,
    content: impl Into<Element<'a, Message>>,
    paths: [Vec<usize>; Page::ALL.len()],
    shown: Page,
) -> Element<'a, Message> {
    let items = paths.into_iter().zip(Page::ALL).map(|(path, page)| Item {
        path,
        press: Some(Message::ShowPage(page)),
    });
    let shown = Page::ALL.iter().position(|&page| page == shown);
    choices(look, content, items.collect(), shown, Arrows::Move)
        .highlight_slides(LONG)
        .into()
}

fn place<'a>(look: Look, page: Page, is_shown: bool) -> button::Button<'a, Message> {
    let color = if is_shown { look.text } else { look.dimmed };
    let label = text(page.title())
        .size(look.sized(12.0))
        .font(Font {
            weight: if is_shown {
                Weight::Bold
            } else {
                look.font.weight
            },
            ..look.font
        })
        .color(color)
        .wrapping(text::Wrapping::None);
    let content = column![icon::sized(symbol_of(page, is_shown), color, ICON_SIZE)]
        .push(label)
        .spacing(4)
        .align_x(Alignment::Center);
    button(container(content).center(Length::Fill))
        .padding(0)
        .width(PLACE_WIDTH)
        .height(PLACE_HEIGHT)
        .style(style::tab_in_group(look, is_shown))
        .on_press(Message::ShowPage(page))
}

fn symbol_of(page: Page, is_shown: bool) -> Symbol {
    match (page, is_shown) {
        (Page::Play, false) => Symbol::Play,
        (Page::Play, true) => Symbol::PlayFilled,
        (Page::Games, false) => Symbol::Games,
        (Page::Games, true) => Symbol::GamesFilled,
        (Page::Tune, false) => Symbol::Sliders,
        (Page::Tune, true) => Symbol::SlidersFilled,
        (Page::Theme, false) => Symbol::Palette,
        (Page::Theme, true) => Symbol::PaletteFilled,
        (Page::Settings, false) => Symbol::Settings,
        (Page::Settings, true) => Symbol::SettingsFilled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_windows_get_the_bar_at_the_bottom() {
        assert!(is_at_bottom(360.0, BarPlace::Left));
        assert!(is_at_bottom(759.0, BarPlace::Left));
        assert!(!is_at_bottom(760.0, BarPlace::Left));
        assert!(is_at_bottom(1200.0, BarPlace::Bottom));
    }
}
