use crate::backend;
use crate::state::{AppState, RosemaryVersion};

pub fn appimage_status(state: &AppState, runner: &str) -> &'static str {
    if state.runner() == runner {
        "In use"
    } else if state.studio_runner() == runner {
        "In use by Roblox Studio"
    } else {
        ""
    }
}

pub fn version_status(state: &AppState, version: &RosemaryVersion) -> &'static str {
    let pinned_runner = backend::pinned_runner_name(&version.name);
    if !version.installed {
        "Not installed"
    } else if state.runner() == pinned_runner {
        "Installed, in use"
    } else if state.studio_runner() == pinned_runner {
        "Installed, in use by Roblox Studio"
    } else if state.rosemary_versions().newest_installed() == Some(version.name.as_str()) {
        "Installed, the Quadra runner uses it"
    } else {
        "Installed"
    }
}
