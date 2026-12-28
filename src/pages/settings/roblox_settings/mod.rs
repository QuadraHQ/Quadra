pub mod choices;
mod frame_rate;
mod rows;

use super::SettingsMessage;
use crate::components::preferences::preference_group;
use crate::components::style::Look;
use crate::quadra::Message;
use crate::state::{AppState, RobloxSetting, RobloxSettings, SettingValue};
use choices::{
    CAMERA_MOVEMENT_MODES, CONTROL_MODES, CUSTOM_CAMERA_MODES, MOVEMENT_MODES, OPTIMIZATION_MODES,
    PEOPLE_PAGE_LAYOUTS, SAVED_QUALITY_LEVELS, TEXT_SIZES, VR_COMFORT_PRESETS,
};
use frame_rate::{frame_rate_rows, parse_frame_rate};
use iced::Element;
use rows::{NumberRange, Rows, ShownAs, change};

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

#[derive(Debug, Clone)]
pub enum RobloxMessage {
    Typed(RobloxSetting, String),
    Entered(RobloxSetting, NumberRange),
    FrameRatePicked(Option<i64>),
    FrameRateEntered,
}

fn message(message: RobloxMessage) -> Message {
    Message::Settings(SettingsMessage::Roblox(message))
}

struct TypedNumber {
    setting: RobloxSetting,
    text: String,
    is_invalid: bool,
}

#[derive(Default)]
pub struct Editing {
    typed: Option<TypedNumber>,
    picked_custom_frame_rate: bool,
}

impl Editing {
    fn typed_for(&self, setting: RobloxSetting) -> Option<&TypedNumber> {
        self.typed.as_ref().filter(|typed| typed.setting == setting)
    }

    fn text_for(&self, setting: RobloxSetting) -> Option<&str> {
        self.typed_for(setting).map(|typed| typed.text.as_str())
    }

    fn is_invalid(&self, setting: RobloxSetting) -> bool {
        self.typed_for(setting)
            .is_some_and(|typed| typed.is_invalid)
    }

    pub fn update(&mut self, state: &AppState, message: RobloxMessage) {
        match message {
            RobloxMessage::Typed(setting, text) => {
                self.typed = Some(TypedNumber {
                    setting,
                    text,
                    is_invalid: false,
                });
            }
            RobloxMessage::Entered(setting, range) => {
                self.enter(state, setting, |text| range.typed(text));
            }
            RobloxMessage::FrameRatePicked(preset) => {
                self.typed = None;
                self.picked_custom_frame_rate = preset.is_none();
                if let Some(frame_rate) = preset {
                    change(
                        state,
                        frame_rate::SETTING,
                        SettingValue::Integer(frame_rate),
                    );
                }
            }
            RobloxMessage::FrameRateEntered => {
                let entered = self.enter(state, frame_rate::SETTING, |text| {
                    parse_frame_rate(text).map(SettingValue::Integer)
                });
                if entered {
                    self.picked_custom_frame_rate = false;
                }
            }
        }
    }

    fn enter(
        &mut self,
        state: &AppState,
        setting: RobloxSetting,
        parse: impl Fn(&str) -> Option<SettingValue>,
    ) -> bool {
        let Some(typed) = self.typed.as_mut().filter(|typed| typed.setting == setting) else {
            return false;
        };
        if typed.text.trim().is_empty() {
            self.typed = None;
            return false;
        }
        match parse(&typed.text) {
            Some(value) => {
                self.typed = None;
                change(state, setting, value);
                true
            }
            None => {
                typed.is_invalid = true;
                false
            }
        }
    }
}

pub fn roblox_settings_section<'a>(
    editing: &Editing,
    state: &AppState,
    look: Look,
) -> Vec<Element<'a, Message>> {
    let saved = state.roblox_settings();
    let is_running = state.running();
    let mut sections = vec![
        preference_group(look)
            .title("Roblox settings")
            .description(status_description(&saved, is_running))
            .into(),
    ];
    if matches!(saved, RobloxSettings::Found(_)) {
        let rows = Rows {
            look,
            saved: &saved,
            editing,
            is_editable: !is_running,
        };
        sections.extend([
            graphics_group(rows),
            audio_group(rows),
            camera_group(rows),
            controller_group(rows),
            interface_group(rows),
            accessibility_group(rows),
            vr_group(rows),
            profiler_group(rows),
        ]);
    }
    sections
}

fn status_description(saved: &RobloxSettings, is_running: bool) -> String {
    match saved {
        RobloxSettings::NotCreated => {
            "Roblox hasn't saved any settings in this prefix yet. Play once, then come back."
                .to_owned()
        }
        RobloxSettings::Unreadable(reason) => {
            format!("Quadra couldn't read Roblox's settings file: {reason}")
        }
        RobloxSettings::Found(_) if is_running => {
            "Close Roblox to change these. It overwrites its settings file while it runs."
                .to_owned()
        }
        RobloxSettings::Found(_) => "The settings Roblox keeps in its GlobalBasicSettings file. \
             Change them while Roblox is closed. Some may have no effect."
            .to_owned(),
    }
}

fn graphics_group<'e>(rows: Rows<'_>) -> Element<'e, Message> {
    let mut group = preference_group(rows.look).title("Graphics and display");
    let (frame_rate_row, custom_frame_rate_row) = frame_rate_rows(rows);
    group = group.push(frame_rate_row).push_maybe(custom_frame_rate_row);
    group = group.push(
        rows.choice(
            RobloxSetting::token("SavedQualityLevel"),
            "Graphics quality",
            SAVED_QUALITY_LEVELS,
        )
        .subtitle("The level Roblox applies when it next starts"),
    );
    group = group.push(
        rows.choice(
            RobloxSetting::token("GraphicsOptimizationMode"),
            "Manual quality preference",
            OPTIMIZATION_MODES,
        )
        .subtitle("Has no effect while graphics quality is automatic"),
    );
    group = group.push(
        rows.number(
            RobloxSetting::integer("GraphicsQualityLevel"),
            "Current quality level",
            ENGINE_QUALITY,
        )
        .subtitle("A separate value from graphics quality, on its own scale"),
    );
    group = group.push(rows.toggle(RobloxSetting::toggle("Fullscreen"), "Fullscreen"));
    group = group.push(rows.toggle(
        RobloxSetting::toggle("PerformanceStatsVisible"),
        "Show performance stats",
    ));
    group.into()
}

fn audio_group<'e>(rows: Rows<'_>) -> Element<'e, Message> {
    let mut group = preference_group(rows.look).title("Audio");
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
        group = group.push(rows.number(setting, title, range));
    }
    group.into()
}

fn camera_group<'e>(rows: Rows<'_>) -> Element<'e, Message> {
    let mut group = preference_group(rows.look).title("Camera and movement");
    group = group.push(rows.choice(
        RobloxSetting::token("ComputerCameraMovementMode"),
        "Camera mode",
        CAMERA_MOVEMENT_MODES,
    ));
    group = group.push(
        rows.choice(
            RobloxSetting::token("CameraMode"),
            "Custom camera mode",
            CUSTOM_CAMERA_MODES,
        )
        .subtitle("Stored separately from camera mode"),
    );
    group = group.push(rows.choice(
        RobloxSetting::token("ComputerMovementMode"),
        "Movement mode",
        MOVEMENT_MODES,
    ));
    group = group.push(
        rows.choice(
            RobloxSetting::token("ControlMode"),
            "Control mode",
            CONTROL_MODES,
        )
        .subtitle("Mouse lock switch lets you toggle locking the mouse"),
    );
    group = group.push(rows.toggle(
        RobloxSetting::toggle("CameraYInverted"),
        "Invert vertical camera",
    ));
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
        group = group.push(rows.number(setting, title, MOUSE_SENSITIVITY));
    }
    group.into()
}

fn controller_group<'e>(rows: Rows<'_>) -> Element<'e, Message> {
    let mut group = preference_group(rows.look).title("Gamepad");
    group = group.push(rows.number(
        RobloxSetting::decimal("GamepadCameraSensitivity"),
        "Gamepad camera sensitivity",
        GAMEPAD_SENSITIVITY,
    ));
    group = group.push(rows.number(
        RobloxSetting::decimal("HapticStrength"),
        "Vibration strength (%)",
        FRACTION_VOLUME,
    ));
    group.into()
}

fn interface_group<'e>(rows: Rows<'_>) -> Element<'e, Message> {
    let mut group = preference_group(rows.look).title("Interface and chat");
    for (name, title) in [
        ("ChatVisible", "Show chat"),
        ("PlayerListVisible", "Show the player list"),
        ("PlayerNamesEnabled", "Show player names"),
        ("BadgeVisible", "Show badge notifications"),
    ] {
        group = group.push(rows.toggle(RobloxSetting::toggle(name), title));
    }
    group = group.push(rows.choice(
        RobloxSetting::token("PeoplePageLayout"),
        "People page layout",
        PEOPLE_PAGE_LAYOUTS,
    ));
    for (name, title) in [
        ("ChatTranslationEnabled", "Chat translation"),
        ("ChatTranslationToggleEnabled", "Chat translation toggle"),
        ("UiNavigationKeyBindEnabled", "UI navigation key"),
        ("AllTutorialsDisabled", "Disable all tutorials"),
    ] {
        group = group.push(rows.toggle(RobloxSetting::toggle(name), title));
    }
    group.into()
}

fn accessibility_group<'e>(rows: Rows<'_>) -> Element<'e, Message> {
    let mut group = preference_group(rows.look).title("Accessibility");
    group = group.push(rows.choice(
        RobloxSetting::token("PreferredTextSize"),
        "Text size",
        TEXT_SIZES,
    ));
    group = group.push(
        rows.number(
            RobloxSetting::decimal("PreferredTransparency"),
            "Background transparency (%)",
            FRACTION_VOLUME,
        )
        .subtitle("100 is the default, 0 makes backgrounds solid"),
    );
    group = group.push(rows.toggle(RobloxSetting::toggle("ReducedMotion"), "Reduce motion"));
    group = group.push(rows.toggle(RobloxSetting::toggle("ReadAloud"), "Read aloud"));
    group.into()
}

fn vr_group<'e>(rows: Rows<'_>) -> Element<'e, Message> {
    let mut group = preference_group(rows.look).title("VR comfort");
    group = group.push(
        rows.choice(
            RobloxSetting::token("VRComfortSetting"),
            "Comfort preset",
            VR_COMFORT_PRESETS,
        )
        .subtitle("Custom lets the options be set one by one"),
    );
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
        group = group.push(rows.toggle(RobloxSetting::toggle(name), title));
    }
    group.into()
}

fn profiler_group<'e>(rows: Rows<'_>) -> Element<'e, Message> {
    let mut group = preference_group(rows.look).title("MicroProfiler");
    group = group.push(rows.toggle(
        RobloxSetting::toggle("OnScreenProfilerEnabled"),
        "On-screen profiler",
    ));
    group = group.push(rows.toggle(
        RobloxSetting::toggle("MicroProfilerWebServerEnabled"),
        "Profiler web server",
    ));
    group.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed_into(editing: &mut Editing, state: &AppState, text: &str) {
        editing.update(
            state,
            RobloxMessage::Typed(frame_rate::SETTING, text.to_owned()),
        );
        editing.update(state, RobloxMessage::FrameRateEntered);
    }

    #[test]
    fn a_rejected_number_stays_in_the_field_until_it_is_fixed() {
        let state = AppState::default();
        let mut editing = Editing::default();
        editing.update(&state, RobloxMessage::FrameRatePicked(None));
        assert!(editing.picked_custom_frame_rate);

        typed_into(&mut editing, &state, "fast");
        assert_eq!(editing.text_for(frame_rate::SETTING), Some("fast"));
        assert!(editing.is_invalid(frame_rate::SETTING));

        editing.update(
            &state,
            RobloxMessage::Typed(frame_rate::SETTING, "14".to_owned()),
        );
        assert!(!editing.is_invalid(frame_rate::SETTING));
    }

    #[test]
    fn clearing_a_number_puts_the_saved_one_back() {
        let state = AppState::default();
        let mut editing = Editing::default();
        typed_into(&mut editing, &state, "  ");
        assert_eq!(editing.text_for(frame_rate::SETTING), None);
        assert_eq!(state.error_message(), "");
    }
}
