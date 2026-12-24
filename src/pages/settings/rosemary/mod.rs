mod appimages;
mod prefixes;
mod remove_button;
mod runtime;
pub mod version_status;
mod versions;

use crate::state::AppState;
use adw::prelude::*;
use appimages::appimages_group;
use prefixes::prefix_groups;
use runtime::rosemary_runtime_group;
use versions::versions_group;

pub fn rosemary_section(state: &AppState) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&rosemary_runtime_group(state));
    section.append(&versions_group(state));
    section.append(&appimages_group(state));
    for group in prefix_groups(state) {
        section.append(&group);
    }
    section
}
