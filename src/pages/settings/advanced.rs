use super::Settings;
use super::environment_variables::environment_variables_group;
use super::fast_flags::fast_flags_section;
use super::launch_wrapper::launch_wrapper_group;
use super::network::network_section;
use super::rosemary::tuning::experts_group;
use crate::components::boxes::{Part, halves, whole};
use crate::components::icon::{self, Symbol};
use crate::components::preferences::{preference_group, preference_row};
use crate::components::style::Look;
use crate::state::{AppState, Client};

pub fn advanced_section<'a>(settings: &'a Settings, state: &AppState, look: Look) -> Vec<Part<'a>> {
    let warning = preference_group(look).push(
        preference_row(look, "These options can break Quadra or Roblox")
            .subtitle("Only change them if you know what you're doing.")
            .prefix(icon::tinted(Symbol::Warning, look.warning))
            .not_a_setting(),
    );

    let mut left = vec![
        launch_wrapper_group(settings, state, Client::Player, look),
        environment_variables_group(settings.variables.of(Client::Player), look),
        experts_group(state, look),
    ];
    left.extend(network_section(state, look));
    vec![
        whole(warning),
        halves(left, fast_flags_section(settings, state, look)),
    ]
}
