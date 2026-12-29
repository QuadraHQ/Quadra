use super::GamesMessage;
use crate::components::fields::field;
use crate::components::preferences::{body, push_button};
use crate::components::sizes::{CONTROL_GAP, ROW_GAP};
use crate::components::style::{self, Emphasis, Look};
use crate::quadra::Message;
use iced::widget::{column, row};
use iced::{Alignment, Element};

pub fn join_by_link_row<'a>(
    link: &'a str,
    problem: Option<&'static str>,
    can_join: bool,
    look: Look,
) -> Element<'a, Message> {
    let entry = field(look, "Paste a game's link or ID", link, problem.is_none())
        .on_input_maybe(can_join.then_some(|link| Message::Games(GamesMessage::LinkChanged(link))))
        .on_submit_maybe(can_join.then_some(Message::Games(GamesMessage::JoinByLink)));
    let can_press = can_join && !link.trim().is_empty();
    let join = push_button(look, "Join", Emphasis::Normal)
        .on_press_maybe(can_press.then_some(Message::Games(GamesMessage::JoinByLink)));
    let problem =
        problem.map(|problem| body(look, problem).style(style::colored(look.destructive)));
    column![
        row![entry, join]
            .spacing(ROW_GAP)
            .align_y(Alignment::Center)
    ]
    .push(problem)
    .spacing(CONTROL_GAP)
    .into()
}
