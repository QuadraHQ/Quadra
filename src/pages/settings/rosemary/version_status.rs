use crate::backend;
use crate::state::{AppState, Choice, RosemaryVersion};

pub fn appimage_status(state: &AppState, runner: &str) -> &'static str {
    if state.runner() == runner {
        "In use"
    } else if state.studio_runner() == runner {
        "In use by Roblox Studio"
    } else {
        ""
    }
}

pub fn version_status(state: &AppState, version: &RosemaryVersion) -> String {
    let Some(package) = version.installed else {
        let preferred = state.rosemary_package();
        return if version.can_be_installed_as(preferred) {
            "Not installed".to_owned()
        } else {
            format!("No {} package", preferred.label())
        };
    };
    let pinned_runner = backend::pinned_runner_name(&version.name);
    let usage = if state.runner() == pinned_runner {
        ", in use"
    } else if state.studio_runner() == pinned_runner {
        ", in use by Roblox Studio"
    } else if state.rosemary_versions().newest_installed() == Some(version.name.as_str()) {
        ", the Quadra runner uses it"
    } else {
        ""
    };
    format!("Installed ({}){usage}", package.label())
}

pub fn install_label(state: &AppState, version: &RosemaryVersion) -> String {
    if version.installed.is_some() {
        format!("Switch to {}", state.rosemary_package().label())
    } else {
        "Install".to_owned()
    }
}
