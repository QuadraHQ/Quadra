use super::Settings;
use super::bound_rows::named_choice_row;
use super::custom_flags::custom_flags_group;
use super::environment_variables::environment_variables_group;
use super::launch_wrapper::launch_wrapper_group;
use crate::components::preferences::preference_group;
use crate::components::style::Look;
use crate::quadra::Message;
use crate::state::{AppState, Client};
use iced::Element;

pub fn studio_section<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
) -> Vec<Element<'a, Message>> {
    let runner_row = named_choice_row(
        look,
        "Runner",
        state.available_studio_runners(),
        state.studio_runner(),
        |state, runner| state.set_studio_runner(runner),
        None,
        true,
    )
    .subtitle("The Rosemary that runs Roblox Studio.");

    vec![
        preference_group(look)
            .title("Roblox Studio")
            .description("These settings apply to Roblox Studio only. Everything else is shared.")
            .push(runner_row)
            .into(),
        launch_wrapper_group(settings, state, Client::Studio, look),
        environment_variables_group(settings.variables.of(Client::Studio), look),
        custom_flags_group(settings.custom_flags.of(Client::Studio), look),
    ]
}
