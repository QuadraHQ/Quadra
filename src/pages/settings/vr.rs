use super::bound_rows::switch_row;
use crate::state::AppState;
use adw::prelude::*;

pub fn vr_section(state: &AppState) -> gtk::Box {
    let vr_row = switch_row(state, "vr", "Play in VR");
    vr_row
        .set_subtitle("Downloads the VR runtime and Roblox's Android app the first time you play");

    let group = adw::PreferencesGroup::builder()
        .title("VR")
        .description(
            "Plays Roblox's Android app on a headset through this computer's OpenXR runtime, \
             like SteamVR, WiVRn or ALVR, instead of the macOS client.",
        )
        .build();
    group.add(&vr_row);

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&group);

    section
}
