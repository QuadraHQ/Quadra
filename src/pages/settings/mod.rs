mod about;
mod account;
mod advanced;
mod butter_access;
mod controller_access;
mod discord_access;
mod fast_flags;
mod game_tabs;
mod integration;
mod interface;
mod loadout_group;
mod mangohud;
mod mods;
mod performance;
mod privacy;
pub mod roblox_settings;
pub mod rosemary;
mod rosemary_extras;
mod rosemary_options;
mod session;
mod studio;
mod support;
mod system;
mod updates;

use crate::components::tabs::{Tab, TabbedPage, tabbed_page};
use crate::i18n::tr;
use crate::state::AppState;
use crate::utils::unfocus_on_outside_click;
use advanced::advanced_tab;
use game_tabs::{graphics_tab, mods_tab, roblox_tab, speed_tab, studio_tab};
use gtk::prelude::*;
use rosemary::rosemary_tab;
use system::system_tab;

pub fn settings_page(state: &AppState) -> TabbedPage {
    let advanced = advanced_tab(state);
    let page = tabbed_page(
        tr!("Settings"),
        vec![
            Tab::new("graphics", tr!("Graphics"), &graphics_tab(state)),
            Tab::new("speed", tr!("Speed"), &speed_tab(state)),
            Tab::new("mods", tr!("Mods"), &mods_tab(state)),
            Tab::new("roblox", "Roblox", &roblox_tab(state)),
            Tab::new("studio", tr!("Studio"), &studio_tab(state)),
            Tab::new("rosemary", "Rosemary", &rosemary_tab(state)),
            Tab::new("system", tr!("System"), &system_tab(state)),
            Tab::new("advanced", tr!("Advanced"), &advanced),
        ],
    );
    state
        .bind_property(
            "advanced-settings-visible",
            &page.stack.page(&advanced),
            "visible",
        )
        .sync_create()
        .build();
    unfocus_on_outside_click(&page.stack);
    page
}
