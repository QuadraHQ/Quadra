use super::fast_flags::fast_flags_groups;
use crate::components::boxes::boxes_page;
use crate::components::custom_flags::{FlagsFor, custom_flags_group};
use crate::components::environment_variables::environment_variables_group;
use crate::components::launch_wrapper::launch_wrapper_group;
use crate::i18n::tr;
use crate::state::{AppState, Client};
use adw::prelude::*;

pub fn advanced_tab(state: &AppState, client: Client) -> gtk::ScrolledWindow {
    let mut groups = launch_groups(state, client);
    match client {
        Client::Player => {
            groups.extend(fast_flags_groups(state));
        }
        Client::Studio => groups.push(custom_flags_group(state, FlagsFor::Studio)),
    }
    boxes_page(&groups)
}

pub fn tetra_advanced_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&launch_groups(state, Client::Player))
}

fn launch_groups(state: &AppState, client: Client) -> Vec<adw::PreferencesGroup> {
    let (launch_wrapper, environment_variables) = match client {
        Client::Player => ("launch-wrapper", "environment-variables"),
        Client::Studio => ("studio-launch-wrapper", "studio-environment-variables"),
    };
    vec![
        warning_group(),
        launch_wrapper_group(state, launch_wrapper),
        environment_variables_group(state, environment_variables),
    ]
}

fn warning_group() -> adw::PreferencesGroup {
    let row = adw::ActionRow::builder()
        .title(tr!("These options can break Quadra or Roblox"))
        .subtitle(tr!("Only change them if you know what you're doing."))
        .build();
    row.add_prefix(
        &gtk::Image::builder()
            .icon_name("dialog-warning-symbolic")
            .css_classes(["warning"])
            .build(),
    );
    let group = adw::PreferencesGroup::new();
    group.add(&row);
    group
}
