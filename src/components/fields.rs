use super::icon::{self, Symbol};
use super::one_line::one_line;
use super::sizes::{BODY, CONTROL, FIELD_SIDE, LIST_LEFT, LIST_RIGHT};
use super::style::{self, Look};
use crate::quadra::Message;
use iced::widget::{PickList, TextInput, container, pick_list, stack, text_input};
use iced::{Element, Length};

pub const CARET: f32 = 15.0;
const CARET_GAP: f32 = 12.0;

pub fn field<'a>(
    look: Look,
    placeholder: &str,
    typed: &str,
    is_valid: bool,
) -> TextInput<'a, Message> {
    text_input(placeholder, typed)
        .font(look.font)
        .size(look.sized(BODY))
        .line_height(look.line())
        .padding(look.inside(CONTROL, FIELD_SIDE))
        .style(style::input(look, is_valid))
}

pub fn list<'a, T>(
    look: Look,
    options: Vec<T>,
    selected: Option<T>,
    width: impl Into<Length>,
    on_select: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message>
where
    T: ToString + PartialEq + Clone + 'a,
{
    let shown = selected
        .as_ref()
        .map(ToString::to_string)
        .unwrap_or_default();
    let padding = look
        .inside(CONTROL, LIST_LEFT)
        .right(LIST_RIGHT + CARET + CARET_GAP);
    let list: PickList<'a, T, Vec<T>, T, Message> = pick_list(options, selected, on_select)
        .width(width)
        .padding(padding)
        .handle(pick_list::Handle::None)
        .font(look.font)
        .text_size(look.sized(BODY))
        .text_line_height(look.line())
        .style(style::choice_behind_label(look))
        .menu_style(style::menu(look));
    let caret = container(icon::sized(Symbol::Expand, look.dimmed, CARET))
        .padding(iced::padding::right(LIST_RIGHT))
        .align_right(Length::Fill)
        .center_y(Length::Fill);
    let label = container(
        one_line(shown, look.font, look.sized(BODY), look.line())
            .fills()
            .color(look.text),
    )
    .padding(padding);
    stack![list, label, caret].into()
}
