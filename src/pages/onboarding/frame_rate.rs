use super::explained;
use crate::backend;
use crate::components::choice_width::fit_to_widest_choice;
use crate::components::fps_limit_entry::{
    PROPERTIES_THAT_DECIDE_LIMIT, explanation, fps_limit_entry,
};
use crate::i18n::tr;
use crate::state::{AppState, FpsLimit, PresentationMode};
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::rc::Rc;

const FRAME_RATES: [u32; 9] = [30, 60, 75, 90, 120, 144, 165, 240, 360];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Offer {
    Limit(FpsLimit),
    Custom,
}

impl Offer {
    fn all() -> Vec<Self> {
        std::iter::once(FpsLimit::Default)
            .chain(FRAME_RATES.into_iter().map(FpsLimit::At))
            .chain([FpsLimit::UNLIMITED])
            .map(Self::Limit)
            .chain([Self::Custom])
            .collect()
    }

    fn of(saved: FpsLimit) -> Self {
        if Self::all().contains(&Self::Limit(saved)) {
            Self::Limit(saved)
        } else {
            Self::Custom
        }
    }

    fn label(self) -> String {
        match self {
            Self::Limit(FpsLimit::UNLIMITED) => tr!("Unlimited").to_owned(),
            Self::Limit(FpsLimit::At(frame_rate)) => frame_rate.to_string(),
            Self::Limit(FpsLimit::Default | FpsLimit::Different) => tr!("Default").to_owned(),
            Self::Custom => tr!("Custom").to_owned(),
        }
    }
}

pub struct FrameRate {
    pub widget: gtk::Box,
    custom_row: adw::ActionRow,
    custom_entry: gtk::Entry,
}

impl FrameRate {
    pub fn new(state: &AppState) -> Self {
        let (custom_row, custom_entry) = custom_limit_row(state);
        let group = adw::PreferencesGroup::new();
        group.add(&limit_row(state, &custom_row));
        group.add(&custom_row);
        let widget = explained(
            tr!("Set an FPS limit"),
            tr!(
                "Choose how many frames per second Roblox may draw. Your monitor's refresh rate is a good choice. You can change it later in Settings."
            ),
        );
        widget.append(&group);
        Self {
            widget,
            custom_row,
            custom_entry,
        }
    }

    pub fn is_valid(&self) -> bool {
        !self.custom_row.get_visible() || FpsLimit::from_text(&self.custom_entry.text()).is_some()
    }
}

fn custom_limit_row(state: &AppState) -> (adw::ActionRow, gtk::Entry) {
    let row = adw::ActionRow::builder()
        .title(tr!("Custom FPS limit"))
        .build();
    let entry = fps_limit_entry(
        state,
        state.runtime(),
        glib::clone!(
            #[weak]
            row,
            move |hint| row.set_subtitle(hint)
        ),
    );
    row.add_suffix(&entry);
    row.set_activatable_widget(Some(&entry));
    (row, entry)
}

fn limit_row(state: &AppState, custom_row: &adw::ActionRow) -> adw::ComboRow {
    let offers = Offer::all();
    let labels: Vec<String> = offers.iter().copied().map(Offer::label).collect();
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let row = adw::ComboRow::builder()
        .title(tr!("FPS limit"))
        .model(&gtk::StringList::new(&labels))
        .build();
    fit_to_widest_choice(&row);

    let custom_was_picked = Rc::new(Cell::new(false));
    let is_showing_saved_limit = Rc::new(Cell::new(false));
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_LIMIT,
        glib::clone!(
            #[weak]
            row,
            #[weak]
            custom_row,
            #[strong]
            offers,
            #[strong]
            custom_was_picked,
            #[strong]
            is_showing_saved_limit,
            move |state| {
                let shown = if custom_was_picked.get() {
                    Offer::Custom
                } else {
                    Offer::of(state.fps_limit(state.runtime()))
                };
                let position = offers.iter().position(|offer| *offer == shown);
                is_showing_saved_limit.set(true);
                row.set_selected(position.map_or(gtk::INVALID_LIST_POSITION, |at| at as u32));
                is_showing_saved_limit.set(false);
                row.set_sensitive(state.fps_limit_can_be_changed(state.runtime()));
                show_custom_row(&row, &custom_row, shown, state);
            }
        ),
    );
    row.connect_selected_notify(glib::clone!(
        #[strong]
        state,
        #[weak]
        custom_row,
        move |row| {
            if is_showing_saved_limit.get() {
                return;
            }
            let Some(&offer) = offers.get(row.selected() as usize) else {
                return;
            };
            custom_was_picked.set(offer == Offer::Custom);
            show_custom_row(row, &custom_row, offer, &state);
            match offer {
                Offer::Limit(limit) => choose(&state, limit),
                Offer::Custom if state.fps_limit(state.runtime()) == FpsLimit::UNLIMITED => {
                    choose(&state, FpsLimit::Default);
                }
                Offer::Custom => {}
            }
        }
    ));
    row
}

fn show_custom_row(
    row: &adw::ComboRow,
    custom_row: &adw::ActionRow,
    offer: Offer,
    state: &AppState,
) {
    let is_custom = offer == Offer::Custom;
    custom_row.set_visible(is_custom);
    row.set_subtitle(if is_custom {
        ""
    } else {
        explanation(state, state.runtime())
    });
}

fn choose(state: &AppState, limit: FpsLimit) {
    let was_unlimited = state.fps_limit(state.runtime()) == FpsLimit::UNLIMITED;
    backend::set_fps_limit(state, state.runtime(), limit);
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
    fn a_limit_outside_the_list_counts_as_custom() {
        assert_eq!(Offer::of(FpsLimit::At(100)), Offer::Custom);
        for limit in [FpsLimit::Default, FpsLimit::At(144), FpsLimit::UNLIMITED] {
            assert_eq!(Offer::of(limit), Offer::Limit(limit));
        }
    }
}
