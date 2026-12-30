mod cursors;
mod folder;
mod set_aside;
mod sounds;
mod typography;

use crate::state::AppState;
use cursors::cursors_group;
use folder::folder_group;
use set_aside::set_aside_group;
use sounds::sounds_group;
use typography::typography_group;

pub fn mods_groups(state: &AppState) -> [adw::PreferencesGroup; 5] {
    [
        sounds_group(state),
        cursors_group(state),
        typography_group(state),
        folder_group(state),
        set_aside_group(),
    ]
}
