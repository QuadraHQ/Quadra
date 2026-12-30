mod appimages;
mod prefixes;
mod runtime;
pub mod version_status;
mod versions;

use crate::components::boxes::{boxes_page, halves};
use crate::state::AppState;
use appimages::appimages_group;
use prefixes::prefix_groups;
use runtime::rosemary_runtime_group;
use versions::versions_group;

pub fn rosemary_tab(state: &AppState) -> gtk::ScrolledWindow {
    let mut right = vec![appimages_group(state)];
    right.extend(prefix_groups(state));
    boxes_page(&[halves(
        &[rosemary_runtime_group(state), versions_group(state)],
        &right,
    )])
}
