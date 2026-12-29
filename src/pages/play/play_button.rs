use crate::components::focus;
use crate::components::icon::{self, Symbol};
use crate::components::play_action::PlayAction;
use crate::components::preferences::with_tooltip;
use crate::components::sizes::{
    ICON, ICON_GAP, LARGE, MAIN_BUTTON, MAIN_BUTTON_LINE, MAIN_BUTTON_SIDE,
};
use crate::components::style::{self, Emphasis, Look};
use crate::quadra::{Message, act};
use crate::state::{AppState, Client};
use iced::font::Weight;
use iced::widget::text::LineHeight;
use iced::widget::{row, text};
use iced::{Alignment, Element, Font, Padding, Pixels};

fn emphasis(action: PlayAction) -> Emphasis {
    match action {
        PlayAction::Install(_) | PlayAction::Play(_) => Emphasis::Suggested,
        PlayAction::Stop(_) | PlayAction::Opening | PlayAction::Stopping => Emphasis::Outlined,
    }
}

fn symbol(action: PlayAction) -> Symbol {
    match action {
        PlayAction::Install(_) => Symbol::Download,
        PlayAction::Play(_) | PlayAction::Opening => Symbol::PlayFilled,
        PlayAction::Stop(_) | PlayAction::Stopping => Symbol::Stop,
    }
}

fn label(action: PlayAction) -> &'static str {
    match action {
        PlayAction::Play(Client::Studio) => "Open Studio",
        PlayAction::Play(Client::Player) => "Open Roblox",
        action => action.label(),
    }
}

pub fn big_button<'a>(
    look: Look,
    symbol: Symbol,
    label: &'static str,
    emphasis: Emphasis,
    press: Option<Message>,
) -> Element<'a, Message> {
    let color = if emphasis == Emphasis::Suggested {
        look.on_accent
    } else {
        look.text
    };
    let line = look.sized(MAIN_BUTTON_LINE);
    let vertical = (look.sized(MAIN_BUTTON) - line) / 2.0;
    let padding = Padding::from([vertical, MAIN_BUTTON_SIDE]);
    let content = row![
        icon::sized(symbol, color, ICON),
        text(label)
            .size(look.sized(LARGE))
            .line_height(LineHeight::Absolute(Pixels(line)))
            .font(Font {
                weight: Weight::Bold,
                ..look.font
            }),
    ]
    .spacing(ICON_GAP)
    .align_y(Alignment::Center);
    focus::button(content)
        .padding(padding)
        .style(style::emphasized(look, emphasis))
        .on_press_maybe(press)
        .into()
}

pub fn play_button<'a>(state: &AppState, look: Look, client: Client) -> Element<'a, Message> {
    let action = PlayAction::for_client(state, client);
    let press = action
        .is_available(state)
        .then(|| act(move |state| PlayAction::for_client(state, client).perform(state)));
    let button = big_button(look, symbol(action), label(action), emphasis(action), press);
    match action.explanation_when_unavailable(state) {
        Some(explanation) => with_tooltip(look, button, explanation),
        None => button,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stopping_never_looks_like_playing() {
        assert_eq!(label(PlayAction::Play(Client::Player)), "Open Roblox");
        assert_eq!(label(PlayAction::Play(Client::Studio)), "Open Studio");
        assert_ne!(
            emphasis(PlayAction::Stop(Client::Player)),
            emphasis(PlayAction::Play(Client::Player))
        );
    }
}
