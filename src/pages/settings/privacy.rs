use crate::components::bound_rows::{explain, switch_row};
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;

pub fn privacy_group(state: &AppState) -> adw::PreferencesGroup {
    let telemetry_row = switch_row(state, "block-telemetry", tr!("Block Roblox telemetry"));
    explain(
        &telemetry_row,
        tr!("Roblox can't send usage and crash reports"),
        tr!(
            "Makes Roblox's telemetry and crash-upload hosts unreachable. Applies the next time Roblox starts"
        ),
    );

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Privacy"))
        .build();
    group.add(&telemetry_row);
    group
}
