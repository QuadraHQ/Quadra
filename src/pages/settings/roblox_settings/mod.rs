pub mod choices;
mod frame_rate;
mod rows;

use crate::backend;
use crate::i18n::tr;
use crate::state::{AppState, RobloxSetting, RobloxSettings};
use adw::prelude::*;
use choices::{
    CAMERA_MOVEMENT_MODES, CONTROL_MODES, CUSTOM_CAMERA_MODES, MOVEMENT_MODES, OPTIMIZATION_MODES,
    PEOPLE_PAGE_LAYOUTS, SAVED_QUALITY_LEVELS, TEXT_SIZES, VR_COMFORT_PRESETS,
};
use frame_rate::frame_rate_rows;
use gtk::glib;
use rows::{Choices, NumberRange, ShownAs, choice_row, number_row, toggle_row};

const PROPERTIES_THAT_DECIDE_STATUS: [&str; 2] = ["roblox-settings", "running"];

const ENGINE_QUALITY: NumberRange = NumberRange {
    lowest: 0.0,
    highest: 21.0,
    step: 1.0,
    digits: 0,
    shown_as: ShownAs::Integer,
};
const FRACTION_VOLUME: NumberRange = NumberRange {
    lowest: 0.0,
    highest: 100.0,
    step: 10.0,
    digits: 0,
    shown_as: ShownAs::Percentage,
};
const VOICE_CHAT_VOLUME: NumberRange = NumberRange {
    highest: 200.0,
    ..FRACTION_VOLUME
};
const MOUSE_SENSITIVITY: NumberRange = NumberRange {
    lowest: 0.01,
    highest: 4.0,
    step: 0.05,
    digits: 2,
    shown_as: ShownAs::Decimal,
};
const GAMEPAD_SENSITIVITY: NumberRange = NumberRange {
    highest: 10.0,
    ..MOUSE_SENSITIVITY
};

pub fn roblox_settings_section(state: &AppState) -> gtk::Box {
    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&status_group(state));
    for group in [
        graphics_group(state),
        audio_group(state),
        camera_group(state),
        controller_group(state),
        interface_group(state),
        accessibility_group(state),
        vr_group(state),
        profiler_group(state),
    ] {
        show_only_when_found(&group, state);
        section.append(&group);
    }
    section.connect_map(glib::clone!(
        #[strong]
        state,
        move |_| backend::reload_roblox_settings(&state)
    ));

    section
}

fn status_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Roblox settings"));
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_STATUS,
        glib::clone!(
            #[weak]
            group,
            move |state| group.set_description(Some(&status_description(state)))
        ),
    );
    group
}

fn status_description(state: &AppState) -> String {
    match state.roblox_settings() {
        RobloxSettings::NotCreated => {
            tr!("Roblox hasn't saved any settings in this prefix yet. Play once, then come back.")
                .to_owned()
        }
        RobloxSettings::Unreadable(reason) => {
            let reason = glib::markup_escape_text(&reason);
            tr!(
                "Quadra couldn't read Roblox's settings file: {reason}",
                reason = reason
            )
        }
        RobloxSettings::Found(_) if state.running() => {
            tr!("Close Roblox to change these. It overwrites its settings file while it runs.")
                .to_owned()
        }
        RobloxSettings::Found(_) => tr!(
            "The settings Roblox keeps in its GlobalBasicSettings file. \
             Change them while Roblox is closed. Some may have no effect."
        )
        .to_owned(),
    }
}

fn graphics_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Graphics and display"));
    let (frame_rate_row, custom_frame_rate_row) = frame_rate_rows(state);
    group.add(&frame_rate_row);
    group.add(&custom_frame_rate_row);
    group.add(&token_row(
        state,
        "SavedQualityLevel",
        tr!("Graphics quality"),
        tr!("The level Roblox applies when it next starts"),
        SAVED_QUALITY_LEVELS,
    ));
    group.add(&token_row(
        state,
        "GraphicsOptimizationMode",
        tr!("Manual quality preference"),
        tr!("Has no effect while graphics quality is automatic"),
        OPTIMIZATION_MODES,
    ));
    group.add(&number_row(
        state,
        RobloxSetting::integer("GraphicsQualityLevel"),
        tr!("Current quality level"),
        tr!("A separate value from graphics quality, on its own scale"),
        ENGINE_QUALITY,
    ));
    group.add(&toggle(state, tr!("Fullscreen"), tr!("Fullscreen")));
    group.add(&toggle(
        state,
        "PerformanceStatsVisible",
        tr!("Show performance stats"),
    ));
    group
}

fn audio_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Audio"));
    for (name, title, range) in [
        ("MasterVolume", tr!("Volume (%)"), FRACTION_VOLUME),
        (
            "VoiceChatVolume",
            tr!("Voice chat volume (%)"),
            VOICE_CHAT_VOLUME,
        ),
        (
            "PartyVoiceVolume",
            tr!("Party voice volume (%)"),
            FRACTION_VOLUME,
        ),
    ] {
        let setting = RobloxSetting::decimal(name);
        group.add(&number_row(state, setting, title, "", range));
    }
    group
}

fn camera_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Camera and movement"));
    group.add(&token_row(
        state,
        "ComputerCameraMovementMode",
        tr!("Camera mode"),
        "",
        CAMERA_MOVEMENT_MODES,
    ));
    group.add(&token_row(
        state,
        "CameraMode",
        tr!("Custom camera mode"),
        tr!("Stored separately from camera mode"),
        CUSTOM_CAMERA_MODES,
    ));
    group.add(&token_row(
        state,
        "ComputerMovementMode",
        tr!("Movement mode"),
        "",
        MOVEMENT_MODES,
    ));
    group.add(&token_row(
        state,
        "ControlMode",
        tr!("Control mode"),
        tr!("Mouse lock switch lets you toggle locking the mouse"),
        CONTROL_MODES,
    ));
    group.add(&toggle(
        state,
        "CameraYInverted",
        tr!("Invert vertical camera"),
    ));
    for (setting, title) in [
        (
            RobloxSetting::decimal("MouseSensitivity"),
            tr!("Camera sensitivity"),
        ),
        (
            RobloxSetting::vector_x("MouseSensitivityFirstPerson"),
            tr!("First person sensitivity (X)"),
        ),
        (
            RobloxSetting::vector_y("MouseSensitivityFirstPerson"),
            tr!("First person sensitivity (Y)"),
        ),
        (
            RobloxSetting::vector_x("MouseSensitivityThirdPerson"),
            tr!("Third person sensitivity (X)"),
        ),
        (
            RobloxSetting::vector_y("MouseSensitivityThirdPerson"),
            tr!("Third person sensitivity (Y)"),
        ),
    ] {
        group.add(&number_row(state, setting, title, "", MOUSE_SENSITIVITY));
    }
    group
}

fn controller_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Gamepad"));
    group.add(&number_row(
        state,
        RobloxSetting::decimal("GamepadCameraSensitivity"),
        tr!("Gamepad camera sensitivity"),
        "",
        GAMEPAD_SENSITIVITY,
    ));
    group.add(&number_row(
        state,
        RobloxSetting::decimal("HapticStrength"),
        tr!("Vibration strength (%)"),
        "",
        FRACTION_VOLUME,
    ));
    group
}

fn interface_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Interface and chat"));
    for (name, title) in [
        ("ChatVisible", tr!("Show chat")),
        ("PlayerListVisible", tr!("Show the player list")),
        ("PlayerNamesEnabled", tr!("Show player names")),
        ("BadgeVisible", tr!("Show badge notifications")),
    ] {
        group.add(&toggle(state, name, title));
    }
    group.add(&token_row(
        state,
        "PeoplePageLayout",
        tr!("People page layout"),
        "",
        PEOPLE_PAGE_LAYOUTS,
    ));
    for (name, title) in [
        ("ChatTranslationEnabled", tr!("Chat translation")),
        (
            "ChatTranslationToggleEnabled",
            tr!("Chat translation toggle"),
        ),
        ("UiNavigationKeyBindEnabled", tr!("UI navigation key")),
        ("AllTutorialsDisabled", tr!("Disable all tutorials")),
    ] {
        group.add(&toggle(state, name, title));
    }
    group
}

fn accessibility_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("Accessibility"));
    group.add(&token_row(
        state,
        "PreferredTextSize",
        tr!("Text size"),
        "",
        TEXT_SIZES,
    ));
    group.add(&number_row(
        state,
        RobloxSetting::decimal("PreferredTransparency"),
        tr!("Background transparency (%)"),
        tr!("100 is the default, 0 makes backgrounds solid"),
        FRACTION_VOLUME,
    ));
    group.add(&toggle(state, "ReducedMotion", tr!("Reduce motion")));
    group.add(&toggle(state, "ReadAloud", tr!("Read aloud")));
    group
}

fn vr_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group(tr!("VR comfort"));
    group.add(&token_row(
        state,
        "VRComfortSetting",
        tr!("Comfort preset"),
        tr!("Custom lets the options be set one by one"),
        VR_COMFORT_PRESETS,
    ));
    for (name, title) in [
        ("VignetteEnabled", tr!("Vignette")),
        ("VRSmoothRotationEnabled", tr!("Smooth rotation")),
        (
            "VRThirdPersonFollowCamEnabled",
            tr!("Third person follow camera"),
        ),
        (
            "VignetteEnabledCustomOption",
            tr!("Custom preset: vignette"),
        ),
        (
            "VRSmoothRotationEnabledCustomOption",
            tr!("Custom preset: smooth rotation"),
        ),
        (
            "VRThirdPersonFollowCamEnabledCustomOption",
            tr!("Custom preset: third person follow camera"),
        ),
    ] {
        group.add(&toggle(state, name, title));
    }
    group
}

fn profiler_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("MicroProfiler");
    group.add(&toggle(
        state,
        "OnScreenProfilerEnabled",
        tr!("On-screen profiler"),
    ));
    group.add(&toggle(
        state,
        "MicroProfilerWebServerEnabled",
        tr!("Profiler web server"),
    ));
    group
}

fn toggle(state: &AppState, name: &'static str, title: &str) -> adw::SwitchRow {
    toggle_row(state, RobloxSetting::toggle(name), title, "")
}

fn token_row(
    state: &AppState,
    name: &'static str,
    title: &str,
    subtitle: &str,
    choices: Choices,
) -> adw::ComboRow {
    choice_row(state, RobloxSetting::token(name), title, subtitle, choices)
}

fn group(title: &str) -> adw::PreferencesGroup {
    adw::PreferencesGroup::builder().title(title).build()
}

fn show_only_when_found(group: &adw::PreferencesGroup, state: &AppState) {
    state
        .bind_property("roblox-settings", group, "visible")
        .transform_to(|_, settings: RobloxSettings| {
            Some(matches!(settings, RobloxSettings::Found(_)))
        })
        .sync_create()
        .build();
}
