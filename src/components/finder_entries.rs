use super::color_choice;
use super::cover::shown_name;
use super::finder::{Entry, Group};
use super::palette;
use super::play_action::PlayAction;
use crate::backend::{self, loadouts};
use crate::quadra::{Message, Page, act};
use crate::state::{AppState, Choice, Client, NextGame, Theme};
use crate::utils::random_number;

pub fn entries(state: &AppState, page: Page) -> Vec<Entry> {
    let mut entries = games(state);
    entries.extend(loadouts::all(state).into_iter().map(|loadout| {
        let name = loadout.name.clone();
        Entry::new(
            Group::Loadouts,
            loadout.name,
            act(move |state| {
                if page == Page::Play {
                    loadouts::choose_on_play(state, &name);
                } else {
                    loadouts::apply(state, &name);
                }
            }),
        )
    }));
    entries.extend(themes(state));
    entries.extend(actions(state));
    entries.extend(
        Page::ALL.map(|page| Entry::new(Group::Places, page.title(), Message::ShowPage(page))),
    );
    entries
}

fn games(state: &AppState) -> Vec<Entry> {
    let games = state.server_history().games();
    games
        .iter()
        .map(|game| {
            Entry::new(
                Group::Games,
                shown_name(game),
                Message::PlayGame(NextGame::any_server(game.latest_place())),
            )
            .detail("Play")
        })
        .collect()
}

fn themes(state: &AppState) -> Vec<Entry> {
    let theme = |name: &str, choose| Entry::new(Group::Themes, name, choose);
    let mut themes = vec![theme("Adaptive", act(color_choice::choose_adaptive))];
    themes.extend(Theme::ALL.iter().map(|&chosen| {
        theme(
            chosen.label(),
            act(move |state| color_choice::choose_theme(state, chosen)),
        )
    }));
    themes.extend(state.imported_themes().0.iter().map(|imported| {
        let name = imported.name.clone();
        theme(
            &imported.name,
            act(move |state| color_choice::choose_imported_theme(state, &name)),
        )
    }));
    themes
}

fn actions(state: &AppState) -> Vec<Entry> {
    let action = |label, choose| Entry::new(Group::Actions, label, choose);
    let open = |client| {
        act(move |state| {
            let play = PlayAction::for_client(state, client);
            if matches!(play, PlayAction::Play(_)) && play.is_available(state) {
                play.perform(state);
            }
        })
    };
    let mut actions = vec![
        action("Open Roblox", open(Client::Player)),
        action("Open Studio", open(Client::Studio)),
        action("Show logs", Message::ShowLogs(state.selected_client()))
            .also_found_by("error crash problem"),
        action(
            "Shuffle colours",
            act(|state| {
                color_choice::change(state, |_| palette::shuffled(random_number()));
            }),
        ),
    ];
    if backend::can_update_itself() {
        actions.push(action("Check for updates", act(backend::check_for_updates)));
    }
    actions
}
