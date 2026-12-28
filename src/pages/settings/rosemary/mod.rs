mod appimages;
mod prefixes;
mod runtime;
mod tuning;
pub mod version_status;
mod versions;

use super::Settings;
use crate::components::style::Look;
use crate::quadra::Message;
use crate::state::AppState;
use appimages::appimages_group;
use iced::Element;
use prefixes::prefix_groups;
use runtime::rosemary_runtime_group;
use tuning::tuning_groups;
use versions::versions_group;

pub fn rosemary_section<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
) -> Vec<Element<'a, Message>> {
    let mut sections = vec![rosemary_runtime_group(settings, state, look)];
    sections.extend(tuning_groups(state, look));
    sections.push(versions_group(state, look));
    sections.extend(appimages_group(state, look));
    sections.extend(prefix_groups(settings, state, look));
    sections
}
