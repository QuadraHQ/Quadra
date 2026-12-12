use super::bound_rows::switch_row;
use crate::components::file_row::{Pick, file_row};
use crate::state::AppState;
use adw::prelude::*;

pub fn vr_section(state: &AppState) -> gtk::Box {
    let vr_row = switch_row(state, "vr", "Play in VR");
    vr_row.set_subtitle("Downloads the VR runtime the first time it's turned on");

    let apk_row = file_row(
        state,
        "vr-apk",
        "Roblox APK",
        &[Pick::File(&["apk"]), Pick::Folder],
    );
    state
        .bind_property("vr", &apk_row, "sensitive")
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title("VR")
        .description(
            "Plays Roblox's Android app on a headset through this computer's OpenXR runtime, \
             like SteamVR, WiVRn or ALVR, instead of the macOS client. \
             Choose a Roblox APK that includes the x86_64 libraries, \
             or a folder with the APK unpacked into it.",
        )
        .build();
    group.add(&vr_row);
    group.add(&apk_row);

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&group);

    section
}
