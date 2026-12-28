use super::version_status::{install_label, version_status};
use crate::backend;
use crate::components::confirm_dialog::confirm_destruction;
use crate::components::icon::Symbol;
use crate::components::preferences::{
    PreferenceRow, icon_button, preference_group, preference_row, push_button,
};
use crate::components::style::{Emphasis, Look};
use crate::pages::settings::bound_rows::choice_row;
use crate::quadra::{Message, act};
use crate::state::{AppState, RosemaryVersion};
use iced::Element;

pub fn versions_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let package = state.rosemary_package();
    let versions = state.rosemary_versions().0;

    preference_group(look)
        .title("Versions")
        .description(
            "Releases of Quadra's Rosemary. The Quadra runner uses the newest one installed \
             and updates itself. Use a version to stay on it.",
        )
        .push(
            choice_row(look, "Package", package, |state, package| {
                state.set_rosemary_package(package)
            })
            .subtitle(package.description()),
        )
        .extend(
            versions
                .iter()
                .map(|version| version_row(state, version, look)),
        )
        .into()
}

fn version_row<'a>(state: &AppState, version: &RosemaryVersion, look: Look) -> PreferenceRow<'a> {
    let is_idle = !state.busy() && !state.running();
    let mut row =
        preference_row(look, version.name.clone()).subtitle(version_status(state, version));

    if version.can_be_installed_as(state.rosemary_package()) {
        let name = version.name.clone();
        row = row.suffix(
            push_button(look, install_label(state, version), Emphasis::Normal).on_press_maybe(
                is_idle.then(|| act(move |state| backend::install_rosemary_version(state, &name))),
            ),
        );
    }
    if version.installed.is_some() {
        let runner = backend::pinned_runner_name(&version.name);
        let can_use = is_idle && state.runner() != runner;
        row = row
            .suffix(push_button(look, "Use", Emphasis::Normal).on_press_maybe(
                can_use.then(|| act(move |state| state.set_runner(runner.as_str()))),
            ))
            .suffix(icon_button(
                look,
                Symbol::Trash,
                "Remove this version",
                is_idle.then(|| confirm_removal(&version.name)),
            ));
    }
    row
}

fn confirm_removal(version: &str) -> Message {
    let removed = version.to_owned();
    Message::Alert(confirm_destruction(
        format!("Remove Rosemary {version}?"),
        "You can install it again as long as it's in the list of releases.",
        "Remove",
        act(move |state| backend::remove_rosemary_version(state, &removed)),
    ))
}
