use crate::backend::themes;
use crate::components::bound_rows::show_when;
use crate::components::choice_width::fit_to_widest_choice;
use crate::components::color_choice::follow_day_and_night;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::rc::Rc;

pub fn day_and_night_group(state: &AppState) -> adw::PreferencesGroup {
    let follow_row = adw::SwitchRow::builder()
        .title(tr!("Follow the desktop"))
        .subtitle(tr!("One theme by day, another by night"))
        .build();
    state.follow_properties(
        &["theme-follows-system"],
        glib::clone!(
            #[weak]
            follow_row,
            move |state| follow_row.set_active(state.theme_follows_system())
        ),
    );
    follow_row.connect_active_notify(glib::clone!(
        #[strong]
        state,
        move |row| {
            if row.is_active() != state.theme_follows_system() {
                follow_day_and_night(&state, row.is_active());
            }
        }
    ));

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Day and night"))
        .build();
    group.add(&follow_row);
    for (property, title) in [
        ("day-theme", tr!("By day")),
        ("night-theme", tr!("By night")),
    ] {
        let row = theme_row(state, property, title);
        show_when(&row, state, "theme-follows-system", |follows: bool| follows);
        group.add(&row);
    }
    group
}

fn theme_row(state: &AppState, property: &'static str, title: &str) -> adw::ComboRow {
    let names = gtk::StringList::new(&[]);
    let row = adw::ComboRow::builder().title(title).model(&names).build();
    fit_to_widest_choice(&row);
    let is_updating = Rc::new(Cell::new(false));
    row.connect_selected_notify(glib::clone!(
        #[strong]
        state,
        #[weak]
        names,
        #[strong]
        is_updating,
        move |row| {
            if let Some(name) = names.string(row.selected()).filter(|_| !is_updating.get()) {
                state.set_property(property, name.as_str());
            }
        }
    ));
    state.follow_properties(
        &[property, "imported-themes"],
        glib::clone!(
            #[weak]
            row,
            move |state| {
                let themes = themes::gallery();
                let shown: Vec<&str> = themes.iter().map(|theme| theme.name.as_str()).collect();
                let chosen = state.property::<String>(property);
                let position = shown.iter().position(|name| *name == chosen);
                is_updating.set(true);
                if names.n_items() as usize != shown.len() {
                    names.splice(0, names.n_items(), &shown);
                }
                row.set_selected(position.map_or(gtk::INVALID_LIST_POSITION, |at| at as u32));
                is_updating.set(false);
            }
        ),
    );
    row
}
