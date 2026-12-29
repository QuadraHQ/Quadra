use super::{Settings, SettingsMessage};
use crate::components::fields::field;
use crate::components::preferences::preference_group;
use crate::components::sizes::SMALL;
use crate::components::style::Look;
use crate::quadra::Message;
use crate::state::{AppState, Client};
use iced::Element;

const DESCRIPTION: &str = "Programs that start Roblox, like gamemoderun.";

pub fn launch_wrapper_group<'a>(
    settings: &'a Settings,
    state: &AppState,
    client: Client,
    look: Look,
) -> Element<'a, Message> {
    let problem = settings.launch_wrapper_problems.of(client).as_deref();
    let input = field(
        look,
        "Launch wrapper",
        &state.launch_wrapper_of(client),
        problem.is_none(),
    )
    .font(look.mono)
    .size(look.sized(SMALL))
    .on_input(move |wrapper| {
        Message::Settings(SettingsMessage::LaunchWrapperChanged(client, wrapper))
    });

    preference_group(look)
        .title("Launch wrapper")
        .description(problem.unwrap_or(DESCRIPTION))
        .push(input)
        .into()
}
