use crate::backend::loadouts;
use crate::backend::rosemary_variables::{
    LOADOUT_VARIABLES, count_fixed_by_variables, has_movable_variables,
    move_variables_into_settings,
};
use crate::components::buttons::text_button;
use crate::components::game_names::shown_name;
use crate::components::loadout_chips::{PROPERTIES_THAT_DECIDE_LOADOUT, show_loadout_chips};
use crate::components::loadout_dialog::ask_for_loadout_name;
use crate::i18n::tr;
use crate::state::{AppState, Client};
use gtk::prelude::*;
use gtk::{glib, pango};

pub fn loadout_strip(state: &AppState) -> gtk::Box {
    let chips = gtk::Box::builder().spacing(8).build();
    let save = text_button(tr!("Save as new"));
    let turn_on = text_button(tr!("Turn loadouts on"));
    turn_on.set_tooltip_text(Some(tr!(
        "Environment variables fix some of these. Move them here to use loadouts"
    )));
    let left = gtk::Box::builder()
        .spacing(10)
        .valign(gtk::Align::Center)
        .build();
    left.append(&turn_on);
    left.append(&chips);
    left.append(&save);
    let scroller = gtk::ScrolledWindow::builder()
        .vscrollbar_policy(gtk::PolicyType::Never)
        .hscrollbar_policy(gtk::PolicyType::External)
        .hexpand(true)
        .child(&left)
        .build();
    let note = gtk::Label::builder()
        .css_classes(["dim-label"])
        .ellipsize(pango::EllipsizeMode::End)
        .build();

    let strip = gtk::Box::builder()
        .spacing(10)
        .css_classes(["loadout-strip"])
        .build();
    strip.append(&scroller);
    strip.append(&note);

    save.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| ask_for_loadout_name(button, &state)
    ));
    turn_on.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| move_variables_into_settings(&state)
    ));
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_LOADOUT,
        glib::clone!(
            #[weak]
            chips,
            move |state| {
                let games_own = loadouts::of_shown_game(state);
                let current = loadouts::current(state);
                let is_changed = games_own.is_none()
                    && current.as_ref().is_some_and(|current| current.is_changed);
                let chosen = games_own.clone().or(current.map(|current| current.name));
                let variables = state.environment_variables();
                let is_fixed = count_fixed_by_variables(&variables, &LOADOUT_VARIABLES) > 0
                    && has_movable_variables(&variables);
                show_loadout_chips(
                    &chips,
                    state,
                    chosen.as_deref(),
                    games_own.is_some(),
                    (!is_fixed).then_some(loadouts::choose_on_play),
                );
                save.set_visible(is_changed && !is_fixed);
                turn_on.set_visible(is_fixed);
                note.set_visible(!is_fixed);
                note.set_label(&note_for(state, games_own.is_some()));
            }
        ),
    );
    strip
}

fn note_for(state: &AppState, is_games_own: bool) -> String {
    if state.is_running(Client::Player) {
        return tr!("Changes start with your next game").to_owned();
    }
    match state.shown_game().filter(|_| is_games_own) {
        Some(game) => tr!("Always for {game}", game = shown_name(&game)),
        None => format!("Roblox {}", state.version_of(Client::Player)),
    }
}
