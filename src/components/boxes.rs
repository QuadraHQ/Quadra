use super::level::level;
use super::motion::{UNFOLDS_FROM, appears};
use super::sizes::{BOX_GAP, EDGE, NARROW_EDGE};
use super::style::Look;
use crate::quadra::Message;
use iced::widget::{Column, container};
use iced::{Element, Length, Padding};

const SIDE_BY_SIDE_FROM: f32 = 760.0;
const WIDEST_CONTENT: f32 = 1240.0;
const WIDEST_COLUMN: f32 = 720.0;

pub enum Part<'a> {
    Whole(Element<'a, Message>),
    Sides([Vec<Element<'a, Message>>; 2]),
}

impl Part<'_> {
    pub fn unfolding(self) -> Self {
        let unfolding = |element| appears(element, UNFOLDS_FROM);
        match self {
            Self::Whole(element) => Self::Whole(unfolding(element)),
            Self::Sides(sides) => {
                Self::Sides(sides.map(|boxes| boxes.into_iter().map(unfolding).collect()))
            }
        }
    }
}

pub fn whole<'a>(element: impl Into<Element<'a, Message>>) -> Part<'a> {
    Part::Whole(element.into())
}

pub fn halves<'a>(left: Vec<Element<'a, Message>>, right: Vec<Element<'a, Message>>) -> Part<'a> {
    Part::Sides([left, right])
}

pub fn alternating(boxes: Vec<Element<'_, Message>>) -> Part<'_> {
    let mut sides = [Vec::new(), Vec::new()];
    for (position, element) in boxes.into_iter().enumerate() {
        sides[position % 2].push(element);
    }
    let [left, right] = sides;
    halves(left, right)
}

pub fn page_padding(width: f32) -> f32 {
    if width < SIDE_BY_SIDE_FROM {
        NARROW_EDGE
    } else {
        EDGE
    }
}

fn stacked(boxes: Vec<Element<'_, Message>>) -> Column<'_, Message> {
    Column::with_children(boxes)
        .spacing(BOX_GAP)
        .width(Length::Fill)
}

pub fn content_width(look: Look, width: f32) -> f32 {
    let inner = width - page_padding(width) * 2.0;
    inner.min(if look.fits(inner, SIDE_BY_SIDE_FROM) {
        WIDEST_CONTENT
    } else {
        WIDEST_COLUMN
    })
}

pub fn grid(
    look: Look,
    width: f32,
    parts: Vec<Part<'_>>,
    is_single_column: bool,
) -> Element<'_, Message> {
    let padding = page_padding(width);
    let has_sides = !is_single_column && look.fits(width - padding * 2.0, SIDE_BY_SIDE_FROM);
    let mut content = Column::new().spacing(BOX_GAP);
    for part in parts {
        content = match part {
            Part::Whole(element) => content.push(element),
            Part::Sides([left, right]) if !has_sides || right.is_empty() => {
                content.push(stacked(left.into_iter().chain(right).collect()))
            }
            Part::Sides([left, right]) => content.push(level(left, right, BOX_GAP)),
        };
    }
    let content = content.max_width(if has_sides {
        WIDEST_CONTENT
    } else {
        WIDEST_COLUMN
    });
    container(content)
        .center_x(Length::Fill)
        .padding(Padding {
            top: 4.0,
            right: padding,
            bottom: EDGE,
            left: padding,
        })
        .into()
}
