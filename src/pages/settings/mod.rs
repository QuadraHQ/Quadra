mod about;
mod account;
mod advanced;
mod butter_access;
mod controller_access;
mod discord_access;
mod fast_flags;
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
mod studio;
mod support;
mod updates;

use crate::components::logo::{roblox_logo, roblox_studio_logo};
use crate::components::tabs::{Tab, TabbedPage, tabbed_page};
use crate::i18n::tr;
use crate::state::AppState;
use crate::utils::unfocus_on_outside_click;
use advanced::advanced_tab;
use game_tabs::{graphics_tab, input_tab, mods_tab, roblox_tab, studio_tab};
use general::general_tab;
use gtk::prelude::*;
use rosemary::rosemary_tab;

pub fn settings_page(state: &AppState) -> TabbedPage {
    let advanced = advanced_tab(state);
    let page = tabbed_page(
        tr!("Settings"),
        vec![
            Tab::new(
                "general",
                tr!("General"),
                gtk::Image::from_icon_name("system-run-symbolic"),
                &general_tab(state),
            ),
            Tab::new(
                "graphics",
                tr!("Graphics"),
                gtk::Image::from_icon_name("video-display-symbolic"),
                &graphics_tab(state),
            ),
            Tab::new(
                "input",
                tr!("Input"),
                gtk::Image::from_icon_name("input-keyboard-symbolic"),
                &input_tab(state),
            ),
            Tab::new(
                "mods",
                tr!("Mods"),
                gtk::Image::from_icon_name("application-x-addon-symbolic"),
                &mods_tab(state),
            ),
            Tab::new("roblox", "Roblox", roblox_logo(), &roblox_tab(state)),
            Tab::new(
                "studio",
                tr!("Studio"),
                roblox_studio_logo(),
                &studio_tab(state),
            ),
            Tab::new(
                "rosemary",
                "Rosemary",
                gtk::Image::from_icon_name("package-x-generic-symbolic"),
                &rosemary_tab(state),
            ),
            Tab::new(
                "advanced",
                tr!("Advanced"),
                gtk::Image::from_icon_name("preferences-other-symbolic"),
                &advanced,
            ),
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
