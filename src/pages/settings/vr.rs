use super::bound_rows::switch_row;
use crate::components::file_row::{Pick, file_row};
use crate::state::AppState;
use adw::prelude::*;

pub fn vr_section(state: &AppState) -> gtk::Box {
    let vr_row = switch_row(state, "vr", "Play in VR");
    vr_row.set_subtitle("Downloads the VR runtime the first time it's turned on");

    let base_apk_row = file_row(state, "vr-base-apk", "Base APK", &[Pick::File(&["apk"])]);
    base_apk_row.set_tooltip_text(Some("Roblox's base APK, which has the game's assets"));
    let libraries_apk_row = file_row(
        state,
        "vr-libraries-apk",
        "x86_64 config APK",
        &[Pick::File(&["apk"])],
    );
    libraries_apk_row.set_tooltip_text(Some("Roblox's config.x86_64 APK, which has libroblox.so"));

    let group = adw::PreferencesGroup::builder()
        .title("VR")
        .description(
            "Plays Roblox's Android app on a headset through this computer's OpenXR runtime, \
             like SteamVR, WiVRn or ALVR, instead of the macOS client. \
             Choose Roblox's base APK and its config.x86_64 APK.",
        )
        .build();
    group.add(&vr_row);
    for row in [base_apk_row, libraries_apk_row] {
        state
            .bind_property("vr", &row, "sensitive")
            .sync_create()
            .build();
        group.add(&row);
    }

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&group);

    section
}
