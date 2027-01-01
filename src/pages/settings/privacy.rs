use crate::components::bound_rows::switch_row;
use crate::i18n::tr;
use crate::state::{AppState, Runtime};
use adw::prelude::*;
use gtk::glib;

pub fn privacy_group(state: &AppState) -> adw::PreferencesGroup {
    let telemetry_row = switch_row(state, "block-telemetry", tr!("Block Roblox telemetry"));
    telemetry_row.set_tooltip_text(Some(tr!(
            "Makes Roblox's telemetry and crash-upload hosts unreachable. Applies the next time Roblox starts"
    )));

    state.follow_properties(
        &["runtime"],
        glib::clone!(
            #[weak]
            telemetry_row,
            move |state| {
                let is_used = state.runtime() == Runtime::Rosemary;
                telemetry_row.set_sensitive(is_used);
                telemetry_row.set_subtitle(if is_used {
                    tr!("Roblox can't send usage and crash reports")
                } else {
                    tr!("Tetra has its own switch for this. Open Tetra's own settings to change it")
                });
            }
        ),
    );

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Privacy"))
        .build();
    group.add(&telemetry_row);
    group
}
