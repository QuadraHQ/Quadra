use crate::components::fields::list;
use crate::components::focus::chooser;
use crate::components::preferences::preference_row;
use crate::components::style::Look;
use crate::quadra::{Message, act};
use crate::state::{AppState, Region};
use iced::Element;
use std::fmt;

const LIST_WIDTH: f32 = 180.0;
const NO_PREFERENCE_LABEL: &str = "No preference";

#[derive(Debug, Clone, PartialEq, Eq)]
struct RegionChoice {
    key: String,
    label: String,
}

impl fmt::Display for RegionChoice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.label)
    }
}

pub fn preferred_region_row<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let preferred_region = state.preferred_region();
    let choices = region_choices(&state.regions().0, &preferred_region);
    let selected = choices
        .iter()
        .find(|choice| choice.key == preferred_region)
        .cloned();

    let choose = |choice: &RegionChoice| {
        let key = choice.key.clone();
        act(move |state| state.set_preferred_region(key.clone()))
    };
    let list = list(
        look,
        choices.clone(),
        selected.clone(),
        look.sized(LIST_WIDTH),
        move |choice| choose(&choice),
    );
    let picker = chooser(list, &choices, selected.as_ref(), choose);

    preference_row(look, "Preferred region")
        .subtitle("Quadra asks for a server here first, through RoValra")
        .details(
            "Games started from Quadra join a server there, picked from RoValra's server list \
             (apis.rovalra.com). RoValra sees the game and the region, not your account.",
        )
        .suffix(picker)
        .into()
}

fn region_choices(regions: &[Region], preferred_region: &str) -> Vec<RegionChoice> {
    let mut choices = vec![RegionChoice {
        key: String::new(),
        label: NO_PREFERENCE_LABEL.to_owned(),
    }];
    choices.extend(regions.iter().map(|region| RegionChoice {
        key: region.key(),
        label: region.label(),
    }));

    let preferred_region_is_unlisted = !preferred_region.is_empty()
        && !choices.iter().any(|choice| choice.key == preferred_region);
    if preferred_region_is_unlisted {
        choices.push(RegionChoice {
            key: preferred_region.to_owned(),
            label: preferred_region.to_owned(),
        });
    }

    choices
}
