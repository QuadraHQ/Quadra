mod about;
mod account;
mod advanced;
mod appearance;
mod bound_rows;
mod butter_access;
mod controller_access;
mod custom_flags;
mod discord_access;
mod environment_variables;
pub mod fast_flag_allowlist;
mod fast_flags;
mod general;
mod integration;
mod interface;
mod kernel_module_access;
mod launch_wrapper;
mod mangohud;
mod mods;
mod network;
mod overlay;
mod privacy;
pub mod roblox_settings;
pub mod rosemary;
mod rosemary_options;
mod search;
mod session;
mod studio;
mod studio_mcp;
mod support;
mod theme_gallery;
mod updates;

use crate::i18n::tr;
use crate::state::AppState;
use crate::utils::{is_running_in_flatpak, scrollable, unfocus_on_outside_click};
use advanced::advanced_section;
use adw::prelude::*;
use general::general_section;
use integration::integration_section;
use mods::mods_section;
use overlay::overlay_section;
use roblox_settings::roblox_settings_section;
use rosemary::rosemary_section;
use search::search_entry;
use studio::studio_section;

pub fn settings_page(state: &AppState) -> gtk::Widget {
    let stack = adw::ViewStack::new();
    stack.set_vexpand(true);

    stack.add_titled_with_icon(
        &scrollable(&general_section(state)),
        Some("general"),
        tr!("General"),
        "preferences-system-symbolic",
    );
    stack.add_titled_with_icon(
        &scrollable(&rosemary_section(state)),
        Some("rosemary"),
        "Rosemary",
        "package-x-generic-symbolic",
    );
    stack.add_titled_with_icon(
        &scrollable(&roblox_settings_section(state)),
        Some("roblox"),
        "Roblox",
        "video-display-symbolic",
    );
    stack.add_titled_with_icon(
        &scrollable(&mods_section(state)),
        Some("mods"),
        tr!("Mods"),
        "application-x-addon-symbolic",
    );
    stack.add_titled_with_icon(
        &scrollable(&studio_section(state)),
        Some("studio"),
        tr!("Studio"),
        "applications-engineering-symbolic",
    );
    if !is_running_in_flatpak() {
        stack.add_titled_with_icon(
            &scrollable(&integration_section(state)),
            Some("integration"),
            tr!("Integration"),
            "view-app-grid-symbolic",
        );
    }
    stack.add_titled_with_icon(
        &scrollable(&overlay_section(state)),
        Some("overlay"),
        "Overlay",
        "view-fullscreen-symbolic",
    );
    let advanced_content = scrollable(&advanced_section(state));
    stack.add_titled_with_icon(
        &advanced_content,
        Some("advanced"),
        tr!("Advanced"),
        "preferences-other-symbolic",
    );

    let advanced_page = stack.page(&advanced_content);
    state
        .bind_property("advanced-settings-visible", &advanced_page, "visible")
        .sync_create()
        .build();

    stack.set_hexpand(true);

    let sidebar = adw::ViewSwitcherSidebar::builder()
        .stack(&stack)
        .width_request(200)
        .build();

    let page = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    page.append(&sidebar);
    page.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.set_hexpand(true);
    content.append(&search_entry(&stack));
    content.append(&stack);
    page.append(&content);
    unfocus_on_outside_click(&page);

    page.upcast()
}
