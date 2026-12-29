use crate::backend;
use crate::i18n::tr;
use crate::state::{AppState, Choice, RosemaryVersion};

pub fn appimage_status(state: &AppState, runner: &str) -> &'static str {
    if state.runner() == runner {
        tr!("In use")
    } else if state.studio_runner() == runner {
        tr!("In use by Roblox Studio")
    } else {
        ""
    }
}

pub fn version_status(state: &AppState, version: &RosemaryVersion) -> String {
    let Some(package) = version.installed else {
        let preferred = state.rosemary_package();
        return if version.can_be_installed_as(preferred) {
            tr!("Not installed").to_owned()
        } else {
            tr!("No {label} package", label = preferred.label())
        };
    };
    let pinned_runner = backend::pinned_runner_name(&version.name);
    let usage = if state.runner() == pinned_runner {
        tr!(", in use")
    } else if state.studio_runner() == pinned_runner {
        tr!(", in use by Roblox Studio")
    } else if state.rosemary_versions().newest_installed() == Some(version.name.as_str()) {
        tr!(", the Quadra runner uses it")
    } else {
        ""
    };
    tr!(
        "Installed ({label}){usage}",
        label = package.label(),
        usage = usage
    )
}

pub fn install_label(state: &AppState, version: &RosemaryVersion) -> String {
    if version.installed.is_some() {
        tr!(
            "Switch to {label}",
            label = state.rosemary_package().label()
        )
    } else {
        tr!("Install").to_owned()
    }
}
