use crate::components::buttons::{ADD_ICON, TRASH_ICON, icon_button};
use crate::components::field_row::FieldRow;
use crate::i18n::tr;
use crate::state::{AppState, EnvironmentVariable, EnvironmentVariables};
use crate::utils::scroll_into_view_once_shown;
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::rc::Rc;

struct VariableRow {
    field: FieldRow,
    enabled_switch: gtk::Switch,
}

type VariableRows = Rc<RefCell<Vec<VariableRow>>>;

pub fn environment_variables_group(
    state: &AppState,
    property: &'static str,
) -> adw::PreferencesGroup {
    let add_button = icon_button(ADD_ICON, tr!("Add a variable"));

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Environment variables"))
        .description(tr!("For Rosemary when Roblox starts, like NAME=value."))
        .header_suffix(&add_button)
        .build();

    let rows = VariableRows::default();
    for variable in &state.property::<EnvironmentVariables>(property).0 {
        add_variable_row(&group, &rows, state, property, variable);
    }

    add_button.connect_clicked(glib::clone!(
        #[weak]
        group,
        #[strong]
        rows,
        #[strong]
        state,
        move |_| {
            let new_variable = EnvironmentVariable {
                enabled: true,
                ..Default::default()
            };
            let field = add_variable_row(&group, &rows, &state, property, &new_variable);
            scroll_into_view_once_shown(&field.row);
            field.entry.grab_focus();
            save_variables(&state, property, &rows);
        }
    ));

    group
}

fn add_variable_row(
    group: &adw::PreferencesGroup,
    rows: &VariableRows,
    state: &AppState,
    property: &'static str,
    variable: &EnvironmentVariable,
) -> FieldRow {
    let enabled_switch = gtk::Switch::builder()
        .active(variable.enabled)
        .tooltip_text(tr!("Pass this variable to Rosemary"))
        .valign(gtk::Align::Center)
        .build();
    let remove_button = icon_button(TRASH_ICON, tr!("Remove this variable"));

    let field = FieldRow::new(&variable_as_text(variable), "NAME=value");
    field.add_suffix(&enabled_switch);
    field.add_suffix(&remove_button);
    group.add(&field.row);

    rows.borrow_mut().push(VariableRow {
        field: field.clone(),
        enabled_switch: enabled_switch.clone(),
    });

    field.entry.connect_changed(glib::clone!(
        #[strong]
        state,
        #[strong]
        rows,
        move |_| save_variables(&state, property, &rows)
    ));
    enabled_switch.connect_active_notify(glib::clone!(
        #[strong]
        state,
        #[strong]
        rows,
        move |_| save_variables(&state, property, &rows)
    ));
    remove_button.connect_clicked(glib::clone!(
        #[weak]
        group,
        #[weak(rename_to = row)]
        field.row,
        #[strong]
        state,
        #[strong]
        rows,
        move |_| {
            rows.borrow_mut()
                .retain(|variable_row| variable_row.field.row != row);
            group.remove(&row);
            save_variables(&state, property, &rows);
        }
    ));

    field
}

fn save_variables(state: &AppState, property: &str, rows: &VariableRows) {
    let variables = rows
        .borrow()
        .iter()
        .map(|variable_row| {
            variable_from_text(
                &variable_row.field.entry.text(),
                variable_row.enabled_switch.is_active(),
            )
        })
        .collect();
    state.set_property(property, EnvironmentVariables(variables));
}

fn variable_as_text(variable: &EnvironmentVariable) -> String {
    if variable.name.is_empty() && variable.value.is_empty() {
        String::new()
    } else {
        format!("{}={}", variable.name, variable.value)
    }
}

fn variable_from_text(text: &str, enabled: bool) -> EnvironmentVariable {
    let (name, value) = text.split_once('=').unwrap_or((text, ""));
    EnvironmentVariable {
        name: name.trim().to_owned(),
        value: value.to_owned(),
        enabled,
    }
}
