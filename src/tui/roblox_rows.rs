use super::rows::{Row, cycled_index};
use crate::backend;
use crate::i18n::tr;
use crate::pages::settings::roblox_settings::choices::{
    CAMERA_MOVEMENT_MODES, CONTROL_MODES, CUSTOM_CAMERA_MODES, FRAME_RATES, MOVEMENT_MODES,
    OPTIMIZATION_MODES, PEOPLE_PAGE_LAYOUTS, SAVED_QUALITY_LEVELS, TEXT_SIZES, VR_COMFORT_PRESETS,
};
use crate::state::{AppState, RobloxSetting, RobloxSettings, SettingValue};

type Choices = &'static [(i64, &'static str)];

const PERCENT: f64 = 100.0;
const UNLISTED_LABEL: &str = "other";
const FRAME_RATE: RobloxSetting = RobloxSetting::integer("FramerateCap");

#[derive(Clone, Copy, PartialEq, Debug)]
enum ShownAs {
    Integer,
    Decimal,
    Percentage,
}

#[derive(Clone, Copy)]
struct Range {
    lowest: f64,
    highest: f64,
    step: f64,
    digits: u32,
    shown_as: ShownAs,
}

const ENGINE_QUALITY: Range = Range {
    lowest: 0.0,
    highest: 21.0,
    step: 1.0,
    digits: 0,
    shown_as: ShownAs::Integer,
};
const FRACTION_VOLUME: Range = Range {
    lowest: 0.0,
    highest: 100.0,
    step: 10.0,
    digits: 0,
    shown_as: ShownAs::Percentage,
};
const VOICE_CHAT_VOLUME: Range = Range {
    highest: 200.0,
    ..FRACTION_VOLUME
};
const MOUSE_SENSITIVITY: Range = Range {
    lowest: 0.01,
    highest: 4.0,
    step: 0.05,
    digits: 2,
    shown_as: ShownAs::Decimal,
};
const GAMEPAD_SENSITIVITY: Range = Range {
    highest: 10.0,
    ..MOUSE_SENSITIVITY
};

impl Range {
    fn shown(self, value: SettingValue) -> Option<f64> {
        let number = match (self.shown_as, value) {
            (ShownAs::Integer, SettingValue::Integer(number)) => number as f64,
            (ShownAs::Decimal, SettingValue::Decimal(number)) => number,
            (ShownAs::Percentage, SettingValue::Decimal(fraction)) => fraction * PERCENT,
            _ => return None,
        };
        Some(self.rounded(number))
    }

    fn rounded(self, number: f64) -> f64 {
        let precision = 10f64.powi(self.digits as i32);
        (number * precision).round() / precision
    }

    fn stored(self, shown: f64) -> SettingValue {
        match self.shown_as {
            ShownAs::Integer => SettingValue::Integer(shown.round() as i64),
            ShownAs::Decimal => SettingValue::Decimal(shown),
            ShownAs::Percentage => SettingValue::Decimal(shown / PERCENT),
        }
    }

    fn text(self, shown: f64) -> String {
        format!("{shown:.*}", self.digits as usize)
    }

    fn stepped(self, shown: f64, direction: i32) -> f64 {
        self.rounded((shown + f64::from(direction) * self.step).clamp(self.lowest, self.highest))
    }

    fn parse(self, text: &str) -> Result<f64, String> {
        let number: f64 = text
            .trim()
            .parse()
            .map_err(|_| tr!("enter a number").to_owned())?;
        if number < self.lowest || number > self.highest {
            return Err(tr!(
                "enter a number from {text} to {text2}",
                text = self.text(self.lowest),
                text2 = self.text(self.highest)
            ));
        }
        Ok(self.rounded(number))
    }
}

fn offered_values(choices: Choices, saved: i64) -> Vec<i64> {
    let mut values: Vec<i64> = choices.iter().map(|&(value, _)| value).collect();
    if !values.contains(&saved) {
        values.push(saved);
    }
    values
}

fn label_of(choices: Choices, value: i64) -> String {
    choices
        .iter()
        .find(|&&(choice, _)| choice == value)
        .map_or_else(
            || format!("{} ({value})", crate::i18n::translate(UNLISTED_LABEL)),
            |&(_, label)| crate::i18n::translate(label).to_lowercase(),
        )
}

fn parse_frame_rate(text: &str) -> Option<i64> {
    let text = text.trim();
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let frame_rate: i32 = text.parse().ok()?;
    (frame_rate > 0).then(|| i64::from(frame_rate))
}

fn change(state: &AppState, setting: RobloxSetting, value: SettingValue) {
    if state.roblox_settings().get(setting) != Some(value) {
        backend::change_roblox_setting(state, setting, value);
    }
}

fn saved_number(state: &AppState, setting: RobloxSetting) -> Option<i64> {
    match state.roblox_settings().get(setting)? {
        SettingValue::Integer(number) => Some(number),
        SettingValue::Toggle(_) | SettingValue::Decimal(_) => None,
    }
}

fn toggle(state: &AppState, name: &'static str, title: &str) -> Row {
    let setting = RobloxSetting::toggle(name);
    let saved = state.roblox_settings().get(setting);
    let value = match saved {
        Some(SettingValue::Toggle(true)) => tr!("on"),
        Some(SettingValue::Toggle(false)) => tr!("off"),
        _ => tr!("unavailable"),
    };
    Row::adjustable(title, value, move |state, _| {
        if let Some(SettingValue::Toggle(active)) = state.roblox_settings().get(setting) {
            change(state, setting, SettingValue::Toggle(!active));
        }
    })
    .disabled_when(saved.is_none() || state.running())
}

fn token(state: &AppState, name: &'static str, title: &str, choices: Choices) -> Row {
    choice(state, RobloxSetting::token(name), title, choices)
}

fn choice(state: &AppState, setting: RobloxSetting, title: &str, choices: Choices) -> Row {
    let saved = saved_number(state, setting);
    let value = saved.map_or_else(
        || tr!("unavailable").to_owned(),
        |saved| label_of(choices, saved),
    );
    Row::adjustable(title, value, move |state, direction| {
        let Some(saved) = saved_number(state, setting) else {
            return;
        };
        let values = offered_values(choices, saved);
        let position = values.iter().position(|&value| value == saved);
        let next = values[cycled_index(values.len(), position, direction)];
        change(state, setting, SettingValue::Integer(next));
    })
    .disabled_when(saved.is_none() || state.running())
}

fn number(state: &AppState, setting: RobloxSetting, title: &str, range: Range) -> Row {
    let shown = state
        .roblox_settings()
        .get(setting)
        .and_then(|value| range.shown(value));
    let value = shown.map_or_else(|| tr!("unavailable").to_owned(), |shown| range.text(shown));
    let initial = value.clone();
    Row::adjustable(title, value, move |state, direction| {
        let shown = state
            .roblox_settings()
            .get(setting)
            .and_then(|value| range.shown(value));
        if let Some(shown) = shown {
            change(
                state,
                setting,
                range.stored(range.stepped(shown, direction)),
            );
        }
    })
    .with_edit(title, initial, move |state, _, text| {
        let shown = range.parse(text)?;
        change(state, setting, range.stored(shown));
        Ok(())
    })
    .disabled_when(shown.is_none() || state.running())
}

fn frame_rate(state: &AppState) -> Row {
    let saved = saved_number(state, FRAME_RATE);
    let value = saved.map_or_else(
        || tr!("unavailable").to_owned(),
        |saved| label_of(FRAME_RATES, saved),
    );
    let initial = saved
        .filter(|saved| *saved > 0)
        .map(|saved| saved.to_string())
        .unwrap_or_default();
    Row::adjustable(tr!("frame rate limit"), value, |state, direction| {
        let Some(saved) = saved_number(state, FRAME_RATE) else {
            return;
        };
        let values = offered_values(FRAME_RATES, saved);
        let position = values.iter().position(|&value| value == saved);
        let next = values[cycled_index(values.len(), position, direction)];
        change(state, FRAME_RATE, SettingValue::Integer(next));
    })
    .with_edit(
        tr!("frame rate limit (frames per second)"),
        initial,
        |state, _, text| {
            let frame_rate = parse_frame_rate(text)
                .ok_or_else(|| tr!("enter a whole number from 1 to 2147483647").to_owned())?;
            change(state, FRAME_RATE, SettingValue::Integer(frame_rate));
            Ok(())
        },
    )
    .hint(tr!("left and right pick a preset, enter types any rate"))
    .disabled_when(saved.is_none() || state.running())
}

pub fn rows(state: &AppState) -> Vec<Row> {
    let (status, found) = match state.roblox_settings() {
        RobloxSettings::NotCreated => (
            tr!("roblox has not saved any settings in this prefix yet. play once, then come back.")
                .to_owned(),
            false,
        ),
        RobloxSettings::Unreadable(reason) => (
            tr!(
                "could not read roblox's settings file: {reason}",
                reason = reason
            ),
            false,
        ),
        RobloxSettings::Found(_) if state.running() => (
            tr!("close roblox to change these, it overwrites its settings while it runs.")
                .to_owned(),
            true,
        ),
        RobloxSettings::Found(_) => (
            tr!("the settings roblox keeps in its globalbasicsettings file").to_owned(),
            true,
        ),
    };
    let mut rows = vec![
        Row::header(tr!("roblox settings")),
        Row::info(tr!("status"), status),
    ];
    if !found {
        return rows;
    }

    rows.push(Row::header(tr!("graphics and display")));
    rows.push(frame_rate(state));
    rows.push(token(
        state,
        "SavedQualityLevel",
        tr!("graphics quality"),
        SAVED_QUALITY_LEVELS,
    ));
    rows.push(token(
        state,
        "GraphicsOptimizationMode",
        tr!("manual quality preference"),
        OPTIMIZATION_MODES,
    ));
    rows.push(number(
        state,
        RobloxSetting::integer("GraphicsQualityLevel"),
        tr!("current quality level"),
        ENGINE_QUALITY,
    ));
    rows.push(toggle(state, tr!("Fullscreen"), tr!("fullscreen")));
    rows.push(toggle(
        state,
        "PerformanceStatsVisible",
        tr!("show performance stats"),
    ));

    rows.push(Row::header(tr!("audio")));
    for (name, title, range) in [
        ("MasterVolume", tr!("volume (%)"), FRACTION_VOLUME),
        (
            "VoiceChatVolume",
            tr!("voice chat volume (%)"),
            VOICE_CHAT_VOLUME,
        ),
        (
            "PartyVoiceVolume",
            tr!("party voice volume (%)"),
            FRACTION_VOLUME,
        ),
    ] {
        rows.push(number(state, RobloxSetting::decimal(name), title, range));
    }

    rows.push(Row::header(tr!("camera and movement")));
    rows.push(token(
        state,
        "ComputerCameraMovementMode",
        tr!("camera mode"),
        CAMERA_MOVEMENT_MODES,
    ));
    rows.push(token(
        state,
        "CameraMode",
        tr!("custom camera mode"),
        CUSTOM_CAMERA_MODES,
    ));
    rows.push(token(
        state,
        "ComputerMovementMode",
        tr!("movement mode"),
        MOVEMENT_MODES,
    ));
    rows.push(token(
        state,
        "ControlMode",
        tr!("control mode"),
        CONTROL_MODES,
    ));
    rows.push(toggle(
        state,
        "CameraYInverted",
        tr!("invert vertical camera"),
    ));
    for (setting, title) in [
        (
            RobloxSetting::decimal("MouseSensitivity"),
            tr!("camera sensitivity"),
        ),
        (
            RobloxSetting::vector_x("MouseSensitivityFirstPerson"),
            tr!("first person sensitivity (x)"),
        ),
        (
            RobloxSetting::vector_y("MouseSensitivityFirstPerson"),
            tr!("first person sensitivity (y)"),
        ),
        (
            RobloxSetting::vector_x("MouseSensitivityThirdPerson"),
            tr!("third person sensitivity (x)"),
        ),
        (
            RobloxSetting::vector_y("MouseSensitivityThirdPerson"),
            tr!("third person sensitivity (y)"),
        ),
    ] {
        rows.push(number(state, setting, title, MOUSE_SENSITIVITY));
    }

    rows.push(Row::header(tr!("gamepad")));
    rows.push(number(
        state,
        RobloxSetting::decimal("GamepadCameraSensitivity"),
        tr!("gamepad camera sensitivity"),
        GAMEPAD_SENSITIVITY,
    ));
    rows.push(number(
        state,
        RobloxSetting::decimal("HapticStrength"),
        tr!("vibration strength (%)"),
        FRACTION_VOLUME,
    ));

    rows.push(Row::header(tr!("interface and chat")));
    for (name, title) in [
        ("ChatVisible", tr!("show chat")),
        ("PlayerListVisible", tr!("show the player list")),
        ("PlayerNamesEnabled", tr!("show player names")),
        ("BadgeVisible", tr!("show badge notifications")),
    ] {
        rows.push(toggle(state, name, title));
    }
    rows.push(token(
        state,
        "PeoplePageLayout",
        tr!("people page layout"),
        PEOPLE_PAGE_LAYOUTS,
    ));
    for (name, title) in [
        ("ChatTranslationEnabled", tr!("chat translation")),
        (
            "ChatTranslationToggleEnabled",
            tr!("chat translation toggle"),
        ),
        ("UiNavigationKeyBindEnabled", tr!("ui navigation key")),
        ("AllTutorialsDisabled", tr!("disable all tutorials")),
    ] {
        rows.push(toggle(state, name, title));
    }

    rows.push(Row::header(tr!("accessibility")));
    rows.push(token(
        state,
        "PreferredTextSize",
        tr!("text size"),
        TEXT_SIZES,
    ));
    rows.push(number(
        state,
        RobloxSetting::decimal("PreferredTransparency"),
        tr!("background transparency (%)"),
        FRACTION_VOLUME,
    ));
    rows.push(toggle(state, "ReducedMotion", tr!("reduce motion")));
    rows.push(toggle(state, "ReadAloud", tr!("read aloud")));

    rows.push(Row::header(tr!("vr comfort")));
    rows.push(token(
        state,
        "VRComfortSetting",
        tr!("comfort preset"),
        VR_COMFORT_PRESETS,
    ));
    for (name, title) in [
        ("VignetteEnabled", tr!("vignette")),
        ("VRSmoothRotationEnabled", tr!("smooth rotation")),
        (
            "VRThirdPersonFollowCamEnabled",
            tr!("third person follow camera"),
        ),
        (
            "VignetteEnabledCustomOption",
            tr!("custom preset: vignette"),
        ),
        (
            "VRSmoothRotationEnabledCustomOption",
            tr!("custom preset: smooth rotation"),
        ),
        (
            "VRThirdPersonFollowCamEnabledCustomOption",
            tr!("custom preset: third person follow camera"),
        ),
    ] {
        rows.push(toggle(state, name, title));
    }

    rows.push(Row::header(tr!("microprofiler")));
    rows.push(toggle(
        state,
        "OnScreenProfilerEnabled",
        tr!("on-screen profiler"),
    ));
    rows.push(toggle(
        state,
        "MicroProfilerWebServerEnabled",
        tr!("profiler web server"),
    ));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use gtk::glib;
    use gtk::prelude::*;
    use std::collections::BTreeMap;

    #[test]
    fn percentages_are_shown_as_percent_and_stored_as_fractions() {
        let shown = FRACTION_VOLUME.shown(SettingValue::Decimal(0.35)).unwrap();
        assert_eq!(shown, 35.0);
        assert_eq!(FRACTION_VOLUME.stored(70.0), SettingValue::Decimal(0.7));
        assert_eq!(FRACTION_VOLUME.shown(SettingValue::Integer(3)), None);
    }

    #[test]
    fn stepping_clamps_and_rounds_to_the_displayed_precision() {
        assert_eq!(MOUSE_SENSITIVITY.stepped(0.98, 1), 1.03);
        assert_eq!(MOUSE_SENSITIVITY.stepped(0.02, -1), 0.01);
        assert_eq!(MOUSE_SENSITIVITY.stepped(3.99, 1), 4.0);
        assert_eq!(FRACTION_VOLUME.stepped(100.0, 1), 100.0);
    }

    #[test]
    fn typed_values_must_fit_the_range() {
        assert_eq!(MOUSE_SENSITIVITY.parse(" 1.234 "), Ok(1.23));
        assert!(MOUSE_SENSITIVITY.parse("5").is_err());
        assert!(MOUSE_SENSITIVITY.parse("fast").is_err());
        assert_eq!(MOUSE_SENSITIVITY.text(1.0), "1.00");
        assert_eq!(ENGINE_QUALITY.text(7.0), "7");
    }

    #[test]
    fn offers_an_unlisted_saved_value_after_the_listed_ones() {
        let choices: Choices = &[(1, "Medium"), (2, "Large")];
        assert_eq!(offered_values(choices, 2), [1, 2]);
        assert_eq!(offered_values(choices, 9), [1, 2, 9]);
        assert_eq!(label_of(choices, 1), "medium");
        assert_eq!(label_of(choices, 9), "other (9)");
    }

    #[test]
    fn accepts_only_positive_whole_frame_rates() {
        assert_eq!(parse_frame_rate(" 500 "), Some(500));
        for text in ["", "0", "-1", "+60", "60.5", "fast", "2147483648"] {
            assert_eq!(parse_frame_rate(text), None, "{text}");
        }
    }

    #[test]
    fn shows_only_a_status_until_roblox_has_saved_settings() {
        let state: AppState = glib::Object::new();
        let rows = rows(&state);
        assert_eq!(rows.len(), 2);
        assert!(rows[1].value.contains("play once"));
    }

    #[test]
    fn lists_every_group_once_settings_are_found() {
        let state: AppState = glib::Object::new();
        let mut values = BTreeMap::new();
        values.insert(
            ("Fullscreen".to_owned(), crate::state::SettingKind::Toggle),
            SettingValue::Toggle(true),
        );
        state.set_property("roblox-settings", RobloxSettings::Found(values));
        let rows = rows(&state);
        let headers: Vec<&str> = rows
            .iter()
            .filter(|row| row.header)
            .map(|row| row.label.as_str())
            .collect();
        assert_eq!(headers.len(), 9);
        let fullscreen = rows.iter().find(|row| row.label == "fullscreen").unwrap();
        assert_eq!(fullscreen.value, "on");
        assert!(fullscreen.enabled);
        let missing = rows.iter().find(|row| row.label == "show chat").unwrap();
        assert_eq!(missing.value, "unavailable");
        assert!(!missing.enabled);
    }
}
