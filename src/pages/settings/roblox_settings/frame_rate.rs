use super::choices::FRAME_RATES;
use super::rows::{Rows, ValueChoice, disabled_choice, number_input, picker};
use super::{RobloxMessage, message};
use crate::components::preferences::{PreferenceRow, preference_row};
use crate::state::RobloxSetting;
use std::borrow::Cow;

pub const SETTING: RobloxSetting = RobloxSetting::integer("FramerateCap");
const CUSTOM_VALUE: i64 = i64::MIN;
const CUSTOM_HINT: &str = "Press Enter to apply";
const INVALID_HINT: &str = "Enter a whole number from 1 to 2147483647";

pub fn frame_rate_rows<'e>(rows: Rows<'_>) -> (PreferenceRow<'e>, Option<PreferenceRow<'e>>) {
    let look = rows.look;
    let saved = rows.saved_number(SETTING);
    let enabled = rows.is_editable && saved.is_some();
    let shows_custom =
        saved.is_some_and(|saved| rows.editing.picked_custom_frame_rate || !is_preset(saved));

    let mut choices: Vec<ValueChoice> = FRAME_RATES
        .iter()
        .map(|&(value, label)| ValueChoice {
            value,
            label: Cow::Borrowed(label),
        })
        .collect();
    choices.push(ValueChoice {
        value: CUSTOM_VALUE,
        label: Cow::Borrowed("Custom"),
    });
    let selected = if shows_custom {
        choices.last().cloned()
    } else {
        choices
            .iter()
            .find(|choice| Some(choice.value) == saved)
            .cloned()
    };

    let preset_row = preference_row(look, "Frame rate limit")
        .subtitle("Frames per second")
        .suffix(if enabled {
            picker(look, choices, selected, |choice| {
                let preset = Some(choice.value).filter(|&value| value != CUSTOM_VALUE);
                message(RobloxMessage::FrameRatePicked(preset))
            })
        } else {
            disabled_choice(look, selected)
        })
        .enabled(enabled);

    let custom_row = shows_custom.then(|| {
        let is_valid = !rows.editing.is_invalid(SETTING);
        let saved_text = custom_text(saved);
        let input = number_input(
            look,
            rows.editing.text_for(SETTING).unwrap_or(&saved_text),
            is_valid,
        )
        .width(120)
        .on_input_maybe(enabled.then_some(|text| message(RobloxMessage::Typed(SETTING, text))))
        .on_submit_maybe(enabled.then(|| message(RobloxMessage::FrameRateEntered)));
        preference_row(look, "Custom frame rate limit")
            .subtitle(if is_valid { CUSTOM_HINT } else { INVALID_HINT })
            .suffix(input)
            .enabled(enabled)
    });

    (preset_row, custom_row)
}

pub fn parse_frame_rate(text: &str) -> Option<i64> {
    let text = text.trim();
    if !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let frame_rate: i32 = text.parse().ok()?;
    (frame_rate > 0).then(|| i64::from(frame_rate))
}

fn is_preset(frame_rate: i64) -> bool {
    FRAME_RATES.iter().any(|&(preset, _)| preset == frame_rate)
}

fn custom_text(saved: Option<i64>) -> String {
    saved
        .filter(|&saved| !is_preset(saved))
        .map(|saved| saved.to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_positive_whole_numbers_that_fit_the_setting() {
        for (text, frame_rate) in [("1", 1), (" 500 ", 500), ("2147483647", 2_147_483_647)] {
            assert_eq!(parse_frame_rate(text), Some(frame_rate), "{text}");
        }
        for text in [
            "",
            "0",
            "-1",
            "+60",
            "60.5",
            "1e3",
            "6 0",
            "fast",
            "2147483648",
        ] {
            assert_eq!(parse_frame_rate(text), None, "{text}");
        }
    }

    #[test]
    fn fills_the_text_box_only_for_values_outside_the_presets() {
        assert_eq!(custom_text(Some(500)), "500");
        assert_eq!(custom_text(Some(-1)), "");
        assert_eq!(custom_text(Some(144)), "");
        assert_eq!(custom_text(None), "");
    }
}
