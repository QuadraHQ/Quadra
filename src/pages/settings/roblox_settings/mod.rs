pub mod choices;
mod frame_rate;
mod rows;

use crate::backend;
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
    let group = group("Roblox settings");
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
            "Roblox hasn't saved any settings in this prefix yet. Play once, then come back."
                .to_owned()
        }
        RobloxSettings::Unreadable(reason) => {
            let reason = glib::markup_escape_text(&reason);
            format!("Quadra couldn't read Roblox's settings file: {reason}")
        }
        RobloxSettings::Found(_) if state.running() => {
            "Close Roblox to change these. It overwrites its settings file while it runs."
                .to_owned()
        }
        RobloxSettings::Found(_) => "The settings Roblox keeps in its GlobalBasicSettings file. \
             Change them while Roblox is closed. Some may have no effect."
            .to_owned(),
    }
}

fn graphics_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("Graphics and display");
    let (frame_rate_row, custom_frame_rate_row) = frame_rate_rows(state);
    group.add(&frame_rate_row);
    group.add(&custom_frame_rate_row);
    group.add(&token_row(
        state,
        "SavedQualityLevel",
        "Graphics quality",
        "The level Roblox applies when it next starts",
        SAVED_QUALITY_LEVELS,
    ));
    group.add(&token_row(
        state,
        "GraphicsOptimizationMode",
        "Manual quality preference",
        "Has no effect while graphics quality is automatic",
        OPTIMIZATION_MODES,
    ));
    group.add(&number_row(
        state,
        RobloxSetting::integer("GraphicsQualityLevel"),
        "Current quality level",
        "A separate value from graphics quality, on its own scale",
        ENGINE_QUALITY,
    ));
    group.add(&toggle(state, "Fullscreen", "Fullscreen"));
    group.add(&toggle(
        state,
        "PerformanceStatsVisible",
        "Show performance stats",
    ));
    group
}

fn audio_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("Audio");
    for (name, title, range) in [
        ("MasterVolume", "Volume (%)", FRACTION_VOLUME),
        (
            "VoiceChatVolume",
            "Voice chat volume (%)",
            VOICE_CHAT_VOLUME,
        ),
        (
            "PartyVoiceVolume",
            "Party voice volume (%)",
            FRACTION_VOLUME,
        ),
    ] {
        let setting = RobloxSetting::decimal(name);
        group.add(&number_row(state, setting, title, "", range));
    }
    group
}

fn camera_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("Camera and movement");
    group.add(&token_row(
        state,
        "ComputerCameraMovementMode",
        "Camera mode",
        "",
        CAMERA_MOVEMENT_MODES,
    ));
    group.add(&token_row(
        state,
        "CameraMode",
        "Custom camera mode",
        "Stored separately from camera mode",
        CUSTOM_CAMERA_MODES,
    ));
    group.add(&token_row(
        state,
        "ComputerMovementMode",
        "Movement mode",
        "",
        MOVEMENT_MODES,
    ));
    group.add(&token_row(
        state,
        "ControlMode",
        "Control mode",
        "Mouse lock switch lets you toggle locking the mouse",
        CONTROL_MODES,
    ));
    group.add(&toggle(state, "CameraYInverted", "Invert vertical camera"));
    for (setting, title) in [
        (
            RobloxSetting::decimal("MouseSensitivity"),
            "Camera sensitivity",
        ),
        (
            RobloxSetting::vector_x("MouseSensitivityFirstPerson"),
            "First person sensitivity (X)",
        ),
        (
            RobloxSetting::vector_y("MouseSensitivityFirstPerson"),
            "First person sensitivity (Y)",
        ),
        (
            RobloxSetting::vector_x("MouseSensitivityThirdPerson"),
            "Third person sensitivity (X)",
        ),
        (
            RobloxSetting::vector_y("MouseSensitivityThirdPerson"),
            "Third person sensitivity (Y)",
        ),
    ] {
        group.add(&number_row(state, setting, title, "", MOUSE_SENSITIVITY));
    }
    group
}

fn controller_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("Gamepad");
    group.add(&number_row(
        state,
        RobloxSetting::decimal("GamepadCameraSensitivity"),
        "Gamepad camera sensitivity",
        "",
        GAMEPAD_SENSITIVITY,
    ));
    group.add(&number_row(
        state,
        RobloxSetting::decimal("HapticStrength"),
        "Vibration strength (%)",
        "",
        FRACTION_VOLUME,
    ));
    group
}

fn interface_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("Interface and chat");
    for (name, title) in [
        ("ChatVisible", "Show chat"),
        ("PlayerListVisible", "Show the player list"),
        ("PlayerNamesEnabled", "Show player names"),
        ("BadgeVisible", "Show badge notifications"),
    ] {
        group.add(&toggle(state, name, title));
    }
    group.add(&token_row(
        state,
        "PeoplePageLayout",
        "People page layout",
        "",
        PEOPLE_PAGE_LAYOUTS,
    ));
    for (name, title) in [
        ("ChatTranslationEnabled", "Chat translation"),
        ("ChatTranslationToggleEnabled", "Chat translation toggle"),
        ("UiNavigationKeyBindEnabled", "UI navigation key"),
        ("AllTutorialsDisabled", "Disable all tutorials"),
    ] {
        group.add(&toggle(state, name, title));
    }
    group
}

fn accessibility_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("Accessibility");
    group.add(&token_row(
        state,
        "PreferredTextSize",
        "Text size",
        "",
        TEXT_SIZES,
    ));
    group.add(&number_row(
        state,
        RobloxSetting::decimal("PreferredTransparency"),
        "Background transparency (%)",
        "100 is the default, 0 makes backgrounds solid",
        FRACTION_VOLUME,
    ));
    group.add(&toggle(state, "ReducedMotion", "Reduce motion"));
    group.add(&toggle(state, "ReadAloud", "Read aloud"));
    group
}

fn vr_group(state: &AppState) -> adw::PreferencesGroup {
    let group = group("VR comfort");
    group.add(&token_row(
        state,
        "VRComfortSetting",
        "Comfort preset",
        "Custom lets the options be set one by one",
        VR_COMFORT_PRESETS,
    ));
    for (name, title) in [
        ("VignetteEnabled", "Vignette"),
        ("VRSmoothRotationEnabled", "Smooth rotation"),
        (
            "VRThirdPersonFollowCamEnabled",
            "Third person follow camera",
        ),
        ("VignetteEnabledCustomOption", "Custom preset: vignette"),
        (
            "VRSmoothRotationEnabledCustomOption",
            "Custom preset: smooth rotation",
        ),
        (
            "VRThirdPersonFollowCamEnabledCustomOption",
            "Custom preset: third person follow camera",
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
        "On-screen profiler",
    ));
    group.add(&toggle(
        state,
        "MicroProfilerWebServerEnabled",
        "Profiler web server",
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
