mod about;
mod account;
mod advanced;
mod butter_access;
mod client_tabs;
mod controller_access;
mod discord_access;
mod fast_flags;
mod fps_limit;
mod game_tabs;
mod general;
mod integration;
mod interface;
mod mangohud;
mod mods;
mod privacy;
pub mod roblox_settings;
pub mod rosemary;
mod rosemary_options;
mod session;
mod support;
mod tetra;
mod updates;

use crate::components::tabs::{Tab, TabbedPage, tabbed_page};
use crate::i18n::tr;
use crate::state::AppState;
use crate::utils::unfocus_on_outside_click;
pub use client_tabs::{can_be_shown, client_of_tab};
use client_tabs::{client_tabs, show_tabs_of_chosen_client};
use general::general_tab;
use rosemary::rosemary_tab;
use tetra::tetra_tab;

pub fn settings_page(state: &AppState) -> TabbedPage {
    let mut tabs = vec![
        Tab::new(
            "general",
            tr!("General"),
            gtk::Image::from_icon_name("system-run-symbolic"),
            &general_tab(state),
        ),
        Tab::new(
            "rosemary",
            "Rosemary",
            gtk::Image::from_icon_name("package-x-generic-symbolic"),
            &rosemary_tab(state),
        ),
        Tab::new(
            "tetra",
            "Tetra",
            gtk::Image::from_icon_name("phone-symbolic"),
            &tetra_tab(state),
        ),
    ];
    tabs.extend(client_tabs(state));
    let page = tabbed_page(tr!("Settings"), tabs);
    show_tabs_of_chosen_client(state, &page.stack);
    unfocus_on_outside_click(&page.stack);
    page
}
