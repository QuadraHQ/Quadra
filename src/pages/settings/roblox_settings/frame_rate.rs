use super::choices::FRAME_RATES;
use super::rows::{PROPERTIES_THAT_DECIDE_ROWS, change, saved_number};
use crate::components::choice_width::fit_to_widest_choice;
use crate::i18n::{tr, tr_noop};
use crate::state::{AppState, RobloxSetting, SettingValue};
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::rc::Rc;

const SETTING: RobloxSetting = RobloxSetting::integer("FramerateCap");
const CUSTOM_LABEL: &str = tr_noop!("Custom");
const CUSTOM_HINT: &str = tr_noop!("Press Enter to apply");
const INVALID_HINT: &str = tr_noop!("Enter a whole number from 1 to 2147483647");
const INVALID_STYLE: &str = "error";

#[derive(Clone, glib::Downgrade)]
pub struct Widgets {
    preset_row: adw::ComboRow,
    custom_row: adw::ActionRow,
    entry: gtk::Entry,
}

#[derive(Default)]
struct Progress {
    custom_was_picked: Cell<bool>,
    last_saved: Cell<Option<i64>>,
    is_selecting_saved_value: Cell<bool>,
}

#[derive(Debug, PartialEq, Eq)]
enum Commit {
    Nothing,
    Reject,
    Apply(i64),
}

pub fn frame_rate_rows(state: &AppState) -> (adw::ComboRow, adw::ActionRow) {
    let labels: Vec<&str> = FRAME_RATES
        .iter()
        .map(|&(_, label)| label)
        .chain([crate::i18n::translate(CUSTOM_LABEL)])
        .collect();
    let preset_row = adw::ComboRow::builder()
        .title(tr!("Frame rate limit"))
        .subtitle(tr!("Frames per second"))
        .model(&gtk::StringList::new(&labels))
        .build();
    fit_to_widest_choice(&preset_row);

    let entry = gtk::Entry::builder()
        .placeholder_text("FPS")
        .input_purpose(gtk::InputPurpose::Digits)
        .width_chars(10)
        .xalign(1.0)
        .valign(gtk::Align::Center)
        .build();
    let custom_row = adw::ActionRow::builder()
        .title(tr!("Custom frame rate limit"))
        .subtitle(crate::i18n::translate(CUSTOM_HINT))
        .activatable_widget(&entry)
        .build();
    custom_row.add_suffix(&entry);

    let widgets = Widgets {
        preset_row: preset_row.clone(),
        custom_row: custom_row.clone(),
        entry: entry.clone(),
    };
    let progress = Rc::new(Progress::default());

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_ROWS,
        glib::clone!(
            #[weak]
            widgets,
            #[strong]
            progress,
            move |state| show(state, &widgets, &progress)
        ),
    );

    preset_row.connect_selected_notify(glib::clone!(
        #[strong]
        state,
        #[weak]
        widgets,
        #[strong]
        progress,
        move |row| {
            if progress.is_selecting_saved_value.get() {
                return;
            }
            let preset = FRAME_RATES.get(row.selected() as usize);
            progress.custom_was_picked.set(preset.is_none());
            if let Some(&(frame_rate, _)) = preset {
                change(&state, SETTING, SettingValue::Integer(frame_rate));
            }
            show(&state, &widgets, &progress);
        }
    ));

    entry.connect_changed(glib::clone!(
        #[weak]
        widgets,
        move |_| show_validity(&widgets, true)
    ));
    entry.connect_activate(glib::clone!(
        #[strong]
        state,
        #[weak]
        widgets,
        #[strong]
        progress,
        move |_| commit(&state, &widgets, &progress)
    ));
    let focus = gtk::EventControllerFocus::new();
    focus.connect_leave(glib::clone!(
        #[strong]
        state,
        #[weak]
        widgets,
        #[strong]
        progress,
        move |_| commit(&state, &widgets, &progress)
    ));
    entry.add_controller(focus);

    (preset_row, custom_row)
}

fn show(state: &AppState, widgets: &Widgets, progress: &Progress) {
    let saved = saved_number(state, SETTING);
    let is_editable = saved.is_some() && !state.running();
    widgets.preset_row.set_sensitive(is_editable);
    widgets.custom_row.set_sensitive(is_editable);

    if progress.last_saved.replace(saved) != saved {
        progress.custom_was_picked.set(false);
        widgets.entry.set_text(&custom_text(saved));
    }

    let shows_custom = saved
        .is_some_and(|saved| progress.custom_was_picked.get() || preset_position(saved).is_none());
    if let Some(saved) = saved {
        let position = preset_position(saved)
            .filter(|_| !shows_custom)
            .unwrap_or(FRAME_RATES.len());
        progress.is_selecting_saved_value.set(true);
        widgets.preset_row.set_selected(position as u32);
        progress.is_selecting_saved_value.set(false);
    }
    if !shows_custom {
        widgets.entry.set_text("");
    }
    widgets.custom_row.set_visible(shows_custom);
}

fn commit(state: &AppState, widgets: &Widgets, progress: &Progress) {
    if state.running() {
        return;
    }
    let saved = saved_number(state, SETTING);
    let text = widgets.entry.text();
    match commit_of(&text, saved) {
        Commit::Nothing => {
            if text.trim().is_empty() {
                widgets.entry.set_text(&custom_text(saved));
            }
        }
        Commit::Reject => show_validity(widgets, false),
        Commit::Apply(frame_rate) => {
            progress.custom_was_picked.set(false);
            change(state, SETTING, SettingValue::Integer(frame_rate));
            show(state, widgets, progress);
        }
    }
}

fn commit_of(text: &str, saved: Option<i64>) -> Commit {
    let text = text.trim();
    let is_untouched_custom_value = !custom_text(saved).is_empty() && text == custom_text(saved);
    if saved.is_none() || text.is_empty() || is_untouched_custom_value {
        return Commit::Nothing;
    }
    parse_frame_rate(text).map_or(Commit::Reject, Commit::Apply)
}

fn parse_frame_rate(text: &str) -> Option<i64> {
    if !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let frame_rate: i32 = text.parse().ok()?;
    (frame_rate > 0).then(|| i64::from(frame_rate))
}

fn preset_position(frame_rate: i64) -> Option<usize> {
    FRAME_RATES
        .iter()
        .position(|&(preset, _)| preset == frame_rate)
}

fn custom_text(saved: Option<i64>) -> String {
    saved
        .filter(|&saved| preset_position(saved).is_none())
        .map(|saved| saved.to_string())
        .unwrap_or_default()
}

fn show_validity(widgets: &Widgets, is_valid: bool) {
    if is_valid {
        widgets.entry.remove_css_class(INVALID_STYLE);
        widgets
            .custom_row
            .set_subtitle(crate::i18n::translate(CUSTOM_HINT));
    } else {
        widgets.entry.add_css_class(INVALID_STYLE);
        widgets
            .custom_row
            .set_subtitle(crate::i18n::translate(INVALID_HINT));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_positive_whole_numbers_that_fit_the_setting() {
        for (text, frame_rate) in [("1", 1), ("500", 500), ("2147483647", 2_147_483_647)] {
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
    fn applies_what_was_typed_even_when_it_is_a_preset() {
        assert_eq!(commit_of(" 500 ", Some(60)), Commit::Apply(500));
        assert_eq!(commit_of("144", Some(500)), Commit::Apply(144));
        assert_eq!(commit_of("60", Some(60)), Commit::Apply(60));
        assert_eq!(commit_of("fast", Some(60)), Commit::Reject);
    }

    #[test]
    fn leaves_the_file_alone_when_nothing_new_was_typed() {
        assert_eq!(commit_of("", Some(60)), Commit::Nothing);
        assert_eq!(commit_of("500", Some(500)), Commit::Nothing);
        assert_eq!(commit_of("-5", Some(-5)), Commit::Nothing);
        assert_eq!(commit_of("500", None), Commit::Nothing);
    }

    #[test]
    fn fills_the_text_box_only_for_values_outside_the_presets() {
        assert_eq!(custom_text(Some(500)), "500");
        assert_eq!(custom_text(Some(-1)), "");
        assert_eq!(custom_text(Some(144)), "");
        assert_eq!(custom_text(None), "");
    }
}
