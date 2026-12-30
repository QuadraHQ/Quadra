use crate::backend::rosemary_variables::overriding_value;
use crate::components::bound_rows::explain;
use crate::i18n::{tr, translate};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

#[derive(Clone, Copy)]
pub struct Need {
    pub decided_by: &'static str,
    pub variable: &'static str,
    pub is_met: fn(&AppState) -> bool,
    pub otherwise: &'static str,
}

#[derive(Clone, Copy)]
pub struct RosemaryOption {
    pub variable: &'static str,
    pub subtitle: &'static str,
    pub details: &'static str,
    pub needs: Option<Need>,
}

pub fn rosemary_option<R>(row: R, state: &AppState, option: RosemaryOption) -> R
where
    R: IsA<adw::ActionRow> + IsA<glib::Object>,
{
    let mut decided_by = vec!["environment-variables"];
    decided_by.extend(option.needs.map(|need| need.decided_by));
    let shown: &adw::ActionRow = row.upcast_ref();
    state.follow_properties(
        &decided_by,
        glib::clone!(
            #[weak]
            shown,
            move |state| show(&shown, state, option)
        ),
    );
    row
}

fn show(row: &adw::ActionRow, state: &AppState, option: RosemaryOption) {
    let variables = state.environment_variables();
    if let Some(value) = overriding_value(&variables, option.variable) {
        let fixed = tr!(
            "Fixed by your environment variable {name}={value}",
            name = option.variable,
            value = value
        );
        explain(row, &glib::markup_escape_text(&fixed), "");
        row.set_sensitive(false);
        return;
    }
    let unmet = option.needs.filter(|need| {
        !(need.is_met)(state) && overriding_value(&variables, need.variable).is_none()
    });
    let subtitle = match unmet {
        Some(need) if !need.otherwise.is_empty() => need.otherwise,
        _ => option.subtitle,
    };
    explain(row, translate(subtitle), translate(option.details));
    row.set_sensitive(unmet.is_none());
}
