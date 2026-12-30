use super::matches::{Entry, Group};
use super::places::Places;
use super::settings::setting_entries;
use crate::backend::{self, loadouts, themes};
use crate::components::color_choice;
use crate::components::game_names::shown_name;
use crate::components::logs_dialog::logs_dialog;
use crate::components::palette::shuffled_at_random;
use crate::components::play_action::{PlayAction, can_join};
use crate::i18n::tr;
use crate::state::{AppState, Client, NextGame};
use adw::prelude::*;
use gtk::glib;

pub fn entries(state: &AppState, places: &Places, window: &gtk::Widget) -> Vec<Entry> {
    let mut entries = game_entries(state);
    entries.extend(loadout_entries(state, places));
    entries.extend(setting_entries(places));
    entries.extend(theme_entries(state));
    entries.extend(action_entries(state, window));
    entries.extend(place_entries(places));
    entries
}

fn entry(
    state: &AppState,
    group: Group,
    label: &str,
    choose: impl Fn(&AppState) + 'static,
) -> Entry {
    let state = state.clone();
    Entry::new(group, label, move || choose(&state))
}

fn game_entries(state: &AppState) -> Vec<Entry> {
    let games = state.server_history().games();
    games
        .iter()
        .map(|game| {
            let place_id = game.latest_place();
            entry(state, Group::Games, &shown_name(game), move |state| {
                if can_join(state) {
                    state.set_selected_client(Client::Player);
                    state.set_shown_place_id(place_id);
                    backend::play_game(state, NextGame::any_server(place_id));
                }
            })
            .detail(tr!("Play"))
        })
        .collect()
}

fn loadout_entries(state: &AppState, places: &Places) -> Vec<Entry> {
    let use_loadout = if places.is_on_play() {
        loadouts::choose_on_play
    } else {
        loadouts::apply
    };
    loadouts::all(state)
        .into_iter()
        .map(|loadout| {
            let label = loadouts::shown_name(&loadout.name).to_owned();
            entry(state, Group::Loadouts, &label, move |state| {
                use_loadout(state, &loadout.name);
            })
            .detail(tr!("Use"))
        })
        .collect()
}

fn theme_entries(state: &AppState) -> Vec<Entry> {
    let adaptive = entry(state, Group::Themes, tr!("Adaptive"), |state| {
        color_choice::use_game_colors(state, !state.adaptive());
    })
    .detail(if state.adaptive() {
        tr!("Turn off")
    } else {
        tr!("Turn on")
    });
    let others = themes::gallery()
        .iter()
        .map(|theme| {
            let name = theme.name.clone();
            entry(state, Group::Themes, &theme.name, move |state| {
                color_choice::choose_theme(state, &name);
            })
            .detail(tr!("Use"))
        })
        .collect::<Vec<_>>();
    std::iter::once(adaptive).chain(others).collect()
}

fn action_entries(state: &AppState, window: &gtk::Widget) -> Vec<Entry> {
    let open = |label, client| {
        entry(state, Group::Actions, label, move |state| {
            let play = PlayAction::for_client(state, client);
            if matches!(play, PlayAction::Play(_)) && play.is_available(state) {
                play.perform(state);
            }
        })
    };
    let show_logs = glib::clone!(
        #[weak]
        window,
        move |state: &AppState| logs_dialog(state, state.selected_client()).present(Some(&window))
    );
    let mut actions = vec![
        open(tr!("Open Roblox"), Client::Player),
        open(tr!("Open Studio"), Client::Studio),
        entry(state, Group::Actions, tr!("Show logs"), show_logs)
            .also_found_by(tr!("error crash problem")),
        entry(state, Group::Actions, tr!("Shuffle colours"), |state| {
            color_choice::change(state, |_| shuffled_at_random());
        }),
    ];
    if backend::can_update_itself() {
        actions.push(entry(
            state,
            Group::Actions,
            tr!("Check for updates"),
            backend::check_for_updates,
        ));
    }
    actions
}

fn place_entries(places: &Places) -> Vec<Entry> {
    places
        .all
        .iter()
        .map(|&place| {
            let pages = places.pages.clone();
            Entry::new(Group::Places, place.title, move || {
                pages.set_visible_child_name(place.name);
            })
        })
        .collect()
}
