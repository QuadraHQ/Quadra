use crate::components::bound_rows::named_choice_row;
use crate::components::custom_flags::{FlagsFor, custom_flags_group};
use crate::components::environment_variables::environment_variables_group;
use crate::components::launch_wrapper::launch_wrapper_group;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;

pub fn studio_groups(state: &AppState) -> [adw::PreferencesGroup; 4] {
    let runner_row = named_choice_row(
        state,
        "studio-runner",
        "available-studio-runners",
        tr!("Runner"),
        None,
    );
    runner_row.set_subtitle(tr!("The Rosemary that runs Roblox Studio."));

    let runner_group = adw::PreferencesGroup::builder()
        .title(tr!("Roblox Studio"))
        .description(tr!("Only for Studio. Everything else is shared."))
        .build();
    runner_group.add(&runner_row);

    [
        runner_group,
        launch_wrapper_group(state, "studio-launch-wrapper"),
        environment_variables_group(state, "studio-environment-variables"),
        custom_flags_group(state, FlagsFor::Studio),
    ]
}
