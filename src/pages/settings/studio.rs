use super::bound_rows::named_choice_row;
use super::custom_flags::{FlagsFor, custom_flags_group};
use super::environment_variables::environment_variables_group;
use super::launch_wrapper::launch_wrapper_group;
use super::rosemary_options::input_group;
use crate::i18n::tr;
use crate::state::{AppState, Client};
use adw::prelude::*;

pub fn studio_section(state: &AppState) -> gtk::Box {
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
        .description(tr!(
            "These settings apply to Roblox Studio only. Everything else is shared."
        ))
        .build();
    runner_group.add(&runner_row);

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&runner_group);
    section.append(&input_group(state, Client::Studio));
    section.append(&launch_wrapper_group(state, "studio-launch-wrapper"));
    section.append(&environment_variables_group(
        state,
        "studio-environment-variables",
    ));
    section.append(&custom_flags_group(state, FlagsFor::Studio));
    section
}
