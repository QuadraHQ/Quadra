use super::performance::fixed_row;
use crate::backend::loadouts::{self, Current};
use crate::backend::rosemary_variables::LOADOUT_VARIABLES;
use crate::components::buttons::{TRASH_ICON, icon_button, text_button};
use crate::components::choice_width::fit_to_widest_choice;
use crate::components::confirm_dialog::confirm_destruction;
use crate::components::game_names::shown_name;
use crate::components::loadout_chips::{PROPERTIES_THAT_DECIDE_LOADOUT, show_loadout_chips};
use crate::components::loadout_dialog::{ask_for_loadout_name, ask_for_new_loadout_name};
use crate::i18n::tr;
use crate::state::{AppState, Client};
use adw::prelude::*;
use gtk::glib;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub fn loadout_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Loadout"))
        .css_classes(["filled"])
        .build();
    group.add(&choosing_row(state));
    group.add(&explanation_row(state));
    group.add(&game_row(state));
    group.add(&fixed_row(state, &LOADOUT_VARIABLES));
    state.follow_properties(
        &["running"],
        glib::clone!(
            #[weak]
            group,
            move |state| group.set_description(Some(if state.is_running(Client::Player) {
                tr!("Changes start with your next game.")
            } else {
                tr!("Saves your graphics and speed choices. Processor settings stay as they are.")
            }))
        ),
    );
    group
}

fn choosing_row(state: &AppState) -> adw::PreferencesRow {
    let chips = gtk::Box::builder().spacing(8).hexpand(true).build();
    let actions = gtk::Box::builder().spacing(10).build();
    let content = adw::WrapBox::builder()
        .child_spacing(10)
        .line_spacing(10)
        .justify(adw::JustifyMode::Spread)
        .valign(gtk::Align::Center)
        .build();
    let scroller = gtk::ScrolledWindow::builder()
        .vscrollbar_policy(gtk::PolicyType::Never)
        .hscrollbar_policy(gtk::PolicyType::External)
        .propagate_natural_width(true)
        .child(&chips)
        .build();
    content.append(&scroller);
    content.append(&actions);

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_LOADOUT,
        glib::clone!(
            #[weak]
            chips,
            #[weak]
            actions,
            move |state| {
                let current = loadouts::current(state);
                let chosen = current.as_ref().map(|current| current.name.as_str());
                show_loadout_chips(&chips, state, chosen, false, Some(loadouts::apply));
                show_actions(&actions, state, current.as_ref());
            }
        ),
    );
    adw::PreferencesRow::builder()
        .title(tr!("Loadout"))
        .activatable(false)
        .focusable(false)
        .child(&content)
        .build()
}

fn show_actions(actions: &gtk::Box, state: &AppState, current: Option<&Current>) {
    while let Some(action) = actions.first_child() {
        actions.remove(&action);
    }
    if let Some(current) = current.filter(|current| current.is_changed) {
        let name = &current.name;
        actions.append(
            &gtk::Label::builder()
                .label(tr!("{name}, changed", name = loadouts::shown_name(name)))
                .css_classes(["dim-label"])
                .build(),
        );
        add_action(actions, state, tr!("Put back"), name, loadouts::apply);
        if !loadouts::is_built_in(name) {
            add_action(actions, state, tr!("Save"), name, loadouts::save);
        }
    }
    if current.is_none_or(|current| current.is_changed) {
        let save_as_new = text_button(tr!("Save as new"));
        save_as_new.connect_clicked(glib::clone!(
            #[strong]
            state,
            move |button| ask_for_loadout_name(button, &state)
        ));
        actions.append(&save_as_new);
    }
    if let Some(own) = current.filter(|current| !loadouts::is_built_in(&current.name)) {
        actions.append(&rename_button(state, &own.name));
        actions.append(&remove_button(state, &own.name));
    }
}

fn add_action(
    actions: &gtk::Box,
    state: &AppState,
    label: &str,
    name: &str,
    perform: fn(&AppState, &str),
) {
    let button = text_button(label);
    let (state, name) = (state.clone(), name.to_owned());
    button.connect_clicked(move |_| perform(&state, &name));
    actions.append(&button);
}

fn rename_button(state: &AppState, name: &str) -> gtk::Button {
    let button = text_button(tr!("Rename"));
    let (state, name) = (state.clone(), name.to_owned());
    button.connect_clicked(move |button| ask_for_new_loadout_name(button, &state, &name));
    button
}

fn remove_button(state: &AppState, name: &str) -> gtk::Button {
    let button = icon_button(TRASH_ICON, tr!("Remove this loadout"));
    let (state, name) = (state.clone(), name.to_owned());
    button.connect_clicked(move |button| {
        let (state, removed) = (state.clone(), name.clone());
        confirm_destruction(
            button,
            &tr!("Remove the loadout {name}?", name = name),
            tr!("Your present settings stay as they are. Games that use it go back to them."),
            tr!("Remove"),
            move || loadouts::remove(&state, &removed),
        );
    });
    button
}

fn explanation_row(state: &AppState) -> adw::PreferencesRow {
    let explanation = gtk::Label::builder()
        .css_classes(["dim-label", "small"])
        .xalign(0.0)
        .wrap(true)
        .build();
    let row = adw::PreferencesRow::builder()
        .activatable(false)
        .focusable(false)
        .css_classes(["note"])
        .child(&explanation)
        .build();
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_LOADOUT,
        glib::clone!(
            #[weak]
            row,
            move |state| {
                let current = loadouts::current(state);
                let does = current.and_then(|current| loadouts::what_it_does(&current.name));
                row.set_visible(does.is_some());
                explanation.set_label(does.unwrap_or_default());
            }
        ),
    );
    row
}

fn game_row(state: &AppState) -> adw::ComboRow {
    let options = gtk::StringList::new(&[]);
    let row = adw::ComboRow::builder().model(&options).build();
    fit_to_widest_choice(&row);
    row.set_use_markup(false);
    let names: Rc<RefCell<Vec<String>>> = Rc::default();
    let is_updating = Rc::new(Cell::new(false));

    row.connect_selected_notify(glib::clone!(
        #[strong]
        state,
        #[strong]
        names,
        #[strong]
        is_updating,
        move |row| {
            if is_updating.get() {
                return;
            }
            let position = row.selected() as usize;
            let name = position
                .checked_sub(1)
                .and_then(|position| names.borrow().get(position).cloned());
            loadouts::set_for_shown_game(&state, name.as_deref());
        }
    ));
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_LOADOUT,
        glib::clone!(
            #[weak]
            row,
            move |state| {
                let game = state.shown_game().filter(|game| game.universe_id.is_some());
                row.set_visible(game.is_some());
                let Some(game) = game else {
                    return;
                };
                row.set_title(&tr!("Loadout for {game}", game = shown_name(&game)));
                row.set_subtitle(explanation(state));
                let all: Vec<String> = loadouts::all(state)
                    .into_iter()
                    .map(|loadout| loadout.name)
                    .collect();
                let own = loadouts::of_shown_game(state);
                let selected = own
                    .and_then(|own| all.iter().position(|name| *name == own))
                    .map_or(0, |position| position as u32 + 1);
                is_updating.set(true);
                if *names.borrow() != all || options.n_items() == 0 {
                    let mut labels = vec![tr!("Same as other games")];
                    labels.extend(all.iter().map(|name| loadouts::shown_name(name)));
                    options.splice(0, options.n_items(), &labels);
                    names.replace(all);
                }
                row.set_selected(selected);
                is_updating.set(false);
            }
        ),
    );
    row
}

fn explanation(state: &AppState) -> &'static str {
    let current = loadouts::current(state);
    match (loadouts::of_shown_game(state), current) {
        (Some(own), Some(current)) if current.name != own => {
            tr!("What you change below is for other games, not for this one")
        }
        (Some(_), None) => tr!("What you change below is not for this game"),
        (Some(_), Some(current)) if current.is_changed => {
            tr!("Your changes don't reach this game until you save them")
        }
        _ => tr!("Used when you start it from Quadra"),
    }
}
