use crate::backend;
use crate::components::preferences::{
    PreferenceRow, preference_group, preference_row, push_button,
};
use crate::components::style::{Emphasis, Look};
use crate::pages::settings::bound_rows::{ChoiceAction, named_choice_row};
use crate::pages::settings::butter_access::butter_access_row;
use crate::pages::settings::{Settings, SettingsMessage};
use crate::quadra::{Message, act};
use crate::state::{AppState, QUADRA_RUNNER};
use iced::Element;

pub fn rosemary_runtime_group<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
) -> Element<'a, Message> {
    let runner_row = named_choice_row(
        look,
        "Runner",
        state.available_runners(),
        state.runner(),
        |state, runner| state.set_runner(runner),
        Some(ChoiceAction {
            label: "Choose a file or AppImage…",
            message: Message::Settings(SettingsMessage::PickRunner),
        }),
        true,
    )
    .subtitle(runner_description(state));

    preference_group(look)
        .filled()
        .title("Rosemary")
        .description("Which Rosemary runs Roblox.")
        .push_maybe(rosemary_install_row(state, look))
        .push_maybe(rosemary_update_row(state, look))
        .push(runner_row)
        .push_maybe(butter_access_row(
            settings.butter_access_command.as_deref(),
            look,
        ))
        .into()
}

fn rosemary_install_row<'a>(state: &AppState, look: Look) -> Option<PreferenceRow<'a>> {
    let is_shown = quadra_rosemary_is_selected_but_missing(state) && !state.first_launch();
    is_shown.then(|| {
        preference_row(look, "Rosemary isn't installed")
            .subtitle("Install the latest Quadra's Rosemary to run Roblox.")
            .suffix(
                push_button(look, "Install", Emphasis::Suggested)
                    .on_press_maybe((!state.busy()).then(|| act(backend::install_rosemary))),
            )
    })
}

fn rosemary_update_row<'a>(state: &AppState, look: Look) -> Option<PreferenceRow<'a>> {
    let newer_version = state.newer_quadra_rosemary();
    let quadra_rosemary_is_in_use = state.runner() == QUADRA_RUNNER && state.rosemary_installed();
    let is_shown = quadra_rosemary_is_in_use && !newer_version.is_empty();
    let can_update = !state.busy() && !state.running();

    is_shown.then(|| {
        preference_row(look, "A newer Rosemary is available")
            .subtitle(format!(
                "Rosemary {newer_version} installs when you play, or update now."
            ))
            .suffix(
                push_button(look, "Update", Emphasis::Suggested)
                    .on_press_maybe(can_update.then(|| act(backend::update_quadra_rosemary))),
            )
    })
}

fn quadra_rosemary_is_selected_but_missing(state: &AppState) -> bool {
    state.runner() == QUADRA_RUNNER && !state.rosemary_installed()
}

fn runner_description(state: &AppState) -> &'static str {
    if quadra_rosemary_is_selected_but_missing(state) {
        "The latest Quadra's Rosemary will be installed when you play."
    } else {
        "The Rosemary build that runs Roblox."
    }
}
