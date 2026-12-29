mod appimages;
pub mod loadouts;
mod prefixes;
mod runtime;
pub mod tuning;
pub mod version_status;
mod versions;

use super::Settings;
use crate::components::boxes::{Part, halves};
use crate::components::style::Look;
use crate::state::AppState;
use appimages::appimages_group;
use prefixes::prefix_groups;
use runtime::rosemary_runtime_group;
use versions::versions_group;

pub fn rosemary_section<'a>(settings: &'a Settings, state: &AppState, look: Look) -> Vec<Part<'a>> {
    let mut right = appimages_group(state, look).into_iter().collect::<Vec<_>>();
    right.extend(prefix_groups(settings, state, look));
    vec![halves(
        vec![
            rosemary_runtime_group(settings, state, look),
            versions_group(state, look, settings.shows_older_versions),
        ],
        right,
    )]
}
