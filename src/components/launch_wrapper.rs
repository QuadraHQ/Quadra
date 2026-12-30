use crate::backend;
use crate::components::field_row::FieldRow;
use crate::i18n::{tr, tr_noop};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const DESCRIPTION: &str = tr_noop!("Programs that start Roblox, like gamemoderun.");

pub fn launch_wrapper_group(state: &AppState, property: &'static str) -> adw::PreferencesGroup {
    let field = FieldRow::new("", tr!("Launch wrapper"));
    field.row.set_title(tr!("Launch wrapper"));
    let entry = field.entry;
    entry.set_tooltip_text(Some(tr!(
        "Programs that start Rosemary, like gamemoderun or gamescope -f --. They can be chained."
    )));
    state
        .bind_property(property, &entry, "text")
        .bidirectional()
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Launch wrapper"))
        .description(crate::i18n::translate(DESCRIPTION))
        .build();
    group.add(&field.row);

    state.follow_properties(
        &[property],
        glib::clone!(
            #[weak]
            entry,
            #[weak]
            group,
            move |state| show_launch_wrapper_problem(
                &entry,
                &group,
                &state.property::<String>(property)
            )
        ),
    );

    group
}

fn show_launch_wrapper_problem(entry: &gtk::Entry, group: &adw::PreferencesGroup, wrapper: &str) {
    match backend::launch_wrapper_problem(wrapper) {
        Some(problem) => {
            entry.add_css_class("error");
            group.set_description(Some(&problem));
        }
        None => {
            entry.remove_css_class("error");
            group.set_description(Some(crate::i18n::translate(DESCRIPTION)));
        }
    }
}
