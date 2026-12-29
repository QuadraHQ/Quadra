use crate::backend;
use crate::i18n::{tr, tr_noop};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const DESCRIPTION: &str = tr_noop!(
    "Programs that start Rosemary, like gamemoderun or gamescope -f --. They can be chained."
);

pub fn launch_wrapper_group(state: &AppState, property: &'static str) -> adw::PreferencesGroup {
    let row = adw::EntryRow::builder()
        .title(tr!("Launch wrapper"))
        .build();
    state
        .bind_property(property, &row, "text")
        .bidirectional()
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Launch wrapper"))
        .description(crate::i18n::translate(DESCRIPTION))
        .build();
    group.add(&row);

    state.follow_properties(
        &[property],
        glib::clone!(
            #[weak]
            row,
            #[weak]
            group,
            move |state| show_launch_wrapper_problem(
                &row,
                &group,
                &state.property::<String>(property)
            )
        ),
    );

    group
}

fn show_launch_wrapper_problem(row: &adw::EntryRow, group: &adw::PreferencesGroup, wrapper: &str) {
    match backend::launch_wrapper_problem(wrapper) {
        Some(problem) => {
            row.add_css_class("error");
            group.set_description(Some(&problem));
        }
        None => {
            row.remove_css_class("error");
            group.set_description(Some(crate::i18n::translate(DESCRIPTION)));
        }
    }
}
