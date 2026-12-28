use super::version_status::appimage_status;
use crate::backend;
use crate::components::confirm_dialog::confirm_destruction;
use crate::components::icon::Symbol;
use crate::components::preferences::{
    PreferenceRow, icon_button, preference_group, preference_row, push_button,
};
use crate::components::style::{Emphasis, Look};
use crate::quadra::{Message, act};
use crate::state::AppState;
use iced::Element;

pub fn appimages_group<'a>(state: &AppState, look: Look) -> Option<Element<'a, Message>> {
    let runners = state.available_runners();
    let mut rows = runners
        .iter()
        .filter_map(|runner| {
            backend::appimage_name(runner).map(|name| appimage_row(state, runner, name, look))
        })
        .peekable();
    rows.peek()?;

    Some(
        preference_group(look)
            .title("AppImages")
            .description("Rosemary AppImages you added. Quadra runs its own unpacked copy of each.")
            .extend(rows)
            .into(),
    )
}

fn appimage_row<'a>(state: &AppState, runner: &str, name: &str, look: Look) -> PreferenceRow<'a> {
    let is_idle = !state.busy() && !state.running();
    let can_use = is_idle && state.runner() != runner;
    let status = appimage_status(state, runner);
    let used = runner.to_owned();

    preference_row(look, name.to_owned())
        .subtitle_maybe((!status.is_empty()).then_some(status))
        .suffix(
            push_button(look, "Use", Emphasis::Normal)
                .on_press_maybe(can_use.then(|| act(move |state| state.set_runner(used.as_str())))),
        )
        .suffix(icon_button(
            look,
            Symbol::Trash,
            "Remove this AppImage",
            is_idle.then(|| confirm_removal(runner, name)),
        ))
}

fn confirm_removal(runner: &str, name: &str) -> Message {
    let runner = runner.to_owned();
    Message::Alert(confirm_destruction(
        format!("Remove {name}?"),
        "Only Quadra's unpacked copy is removed, not the AppImage you chose.",
        "Remove",
        act(move |state| backend::remove_appimage_runner(state, &runner)),
    ))
}
