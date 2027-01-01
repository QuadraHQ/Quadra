use crate::components::bound_rows::switch_row;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;

pub fn privacy_group(state: &AppState) -> adw::PreferencesGroup {
    let telemetry_row = switch_row(state, "block-telemetry", tr!("Block Roblox telemetry"));
    telemetry_row.set_subtitle(tr!(
        "Roblox can't send usage and crash reports. Tetra has its own switch in its settings"
    ));
    telemetry_row.set_tooltip_text(Some(tr!(
            "Makes Roblox's telemetry and crash-upload hosts unreachable. Applies the next time Roblox starts"
    )));

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Privacy"))
        .build();
    group.add(&telemetry_row);
    group
}
