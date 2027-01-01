use super::explained;
use crate::backend;
use crate::components::choice_width::fit_to_widest_choice;
use crate::components::fps_limit_entry::{PROPERTIES_THAT_DECIDE_LIMIT, explanation};
use crate::i18n::tr;
use crate::state::{AppState, FpsLimit, PresentationMode};
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::rc::Rc;

const FRAME_RATES: [u32; 9] = [30, 60, 75, 90, 120, 144, 165, 240, 360];

pub fn frame_rate(state: &AppState) -> gtk::Box {
    let group = adw::PreferencesGroup::new();
    group.add(&limit_row(state));
    let content = explained(
        tr!("Set an FPS limit"),
        tr!(
            "Choose how many frames per second Roblox may draw. Your monitor's refresh rate is a good choice. You can change it later in Settings."
        ),
    );
    content.append(&group);
    content
}

fn limit_row(state: &AppState) -> adw::ComboRow {
    let limits = limits_offered(state.fps_limit());
    let labels: Vec<String> = limits.iter().copied().map(label_of).collect();
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let row = adw::ComboRow::builder()
        .title(tr!("FPS limit"))
        .model(&gtk::StringList::new(&labels))
        .build();
    fit_to_widest_choice(&row);

    let is_showing_saved_limit = Rc::new(Cell::new(false));
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_LIMIT,
        glib::clone!(
            #[weak]
            row,
            #[strong]
            limits,
            #[strong]
            is_showing_saved_limit,
            move |state| {
                let saved = state.fps_limit();
                let position = limits.iter().position(|limit| *limit == saved);
                is_showing_saved_limit.set(true);
                row.set_selected(position.map_or(gtk::INVALID_LIST_POSITION, |at| at as u32));
                is_showing_saved_limit.set(false);
                row.set_sensitive(state.fps_limit_can_be_changed());
                row.set_subtitle(explanation(state));
            }
        ),
    );
    row.connect_selected_notify(glib::clone!(
        #[strong]
        state,
        move |row| {
            if is_showing_saved_limit.get() {
                return;
            }
            if let Some(&limit) = limits.get(row.selected() as usize) {
                choose(&state, limit);
            }
        }
    ));
    row
}

fn limits_offered(saved: FpsLimit) -> Vec<FpsLimit> {
    let mut frame_rates = FRAME_RATES.to_vec();
    if let FpsLimit::At(frame_rate) = saved
        && saved != FpsLimit::UNLIMITED
        && !frame_rates.contains(&frame_rate)
    {
        frame_rates.push(frame_rate);
        frame_rates.sort_unstable();
    }
    std::iter::once(FpsLimit::Default)
        .chain(frame_rates.into_iter().map(FpsLimit::At))
        .chain([FpsLimit::UNLIMITED])
        .collect()
}

fn label_of(limit: FpsLimit) -> String {
    match limit {
        FpsLimit::UNLIMITED => tr!("Unlimited").to_owned(),
        FpsLimit::At(frame_rate) => frame_rate.to_string(),
        FpsLimit::Default => tr!("Default").to_owned(),
        FpsLimit::Different => tr!("Different").to_owned(),
    }
}

fn choose(state: &AppState, limit: FpsLimit) {
    let was_unlimited = state.fps_limit() == FpsLimit::UNLIMITED;
    backend::set_fps_limit(state, limit);
    if limit == FpsLimit::UNLIMITED {
        state.set_presentation_mode(PresentationMode::Immediate);
    } else if was_unlimited {
        state.put_back(&["presentation_mode"]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlimited_is_9999_and_shows_frames_immediately() {
        let state = AppState::default();
        choose(&state, FpsLimit::UNLIMITED);
        assert_eq!(state.refresh_rate(), 9999);
        assert_eq!(state.presentation_mode(), PresentationMode::Immediate);
    }

    #[test]
    fn leaving_unlimited_puts_the_presentation_mode_back() {
        let state = AppState::default();
        choose(&state, FpsLimit::UNLIMITED);
        choose(&state, FpsLimit::At(144));
        assert_eq!(state.refresh_rate(), 144);
        assert_eq!(state.presentation_mode(), PresentationMode::default());
    }

    #[test]
    fn another_limit_leaves_a_chosen_presentation_mode_alone() {
        let state = AppState::default();
        state.set_presentation_mode(PresentationMode::Immediate);
        choose(&state, FpsLimit::At(60));
        assert_eq!(state.presentation_mode(), PresentationMode::Immediate);
    }

    #[test]
    fn a_limit_typed_in_settings_is_offered_too() {
        assert!(limits_offered(FpsLimit::At(100)).contains(&FpsLimit::At(100)));
        let usual = limits_offered(FpsLimit::Default);
        assert_eq!(limits_offered(FpsLimit::UNLIMITED), usual);
        assert_eq!(usual.last(), Some(&FpsLimit::UNLIMITED));
    }
}
