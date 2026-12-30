use super::mods::mods_groups;
use super::roblox_settings::{roblox_settings_groups, status_group};
use super::rosemary_options::{graphics_group, input_group};
use super::studio::studio_groups;
use crate::components::boxes::{alternating, boxes_page};
use crate::components::reset_tab_button::reset_tab_button;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;

const GRAPHICS_PROPERTIES: [&str; 8] = [
    "renderer",
    "gpu",
    "presentation_mode",
    "display_sync",
    "fast_color_blending",
    "opengl_swap_interval",
    "refresh_rate",
    "mangohud",
];
const INPUT_PROPERTIES: [&str; 7] = [
    "title_bar",
    "show_menu_bar",
    "command_key",
    "ctrl_for_edit_shortcuts",
    "plain_ctrl_click",
    "web_window",
    "web_compositing",
];
const MODS_PROPERTIES: [&str; 8] = [
    "death_sound",
    "custom_death_sound",
    "old_character_sounds",
    "cursor_style",
    "custom_cursor",
    "font_style",
    "custom_font",
    "custom_mods",
];

fn put_back(
    state: &AppState,
    tab: &'static str,
    properties: &'static [&'static str],
) -> gtk::Widget {
    reset_tab_button(state, tab, |state| state.put_back(properties)).upcast()
}

pub fn graphics_tab(state: &AppState) -> adw::BreakpointBin {
    boxes_page(&[
        graphics_group(state).upcast::<gtk::Widget>(),
        put_back(state, tr!("Graphics"), &GRAPHICS_PROPERTIES),
    ])
}

pub fn input_tab(state: &AppState) -> adw::BreakpointBin {
    boxes_page(&[
        input_group(state).upcast::<gtk::Widget>(),
        put_back(state, tr!("Input"), &INPUT_PROPERTIES),
    ])
}

pub fn mods_tab(state: &AppState) -> adw::BreakpointBin {
    boxes_page(&[
        alternating(&mods_groups(state)).upcast::<gtk::Widget>(),
        put_back(state, tr!("Mods"), &MODS_PROPERTIES),
    ])
}

pub fn roblox_tab(state: &AppState) -> adw::BreakpointBin {
    boxes_page(&[
        status_group(state).upcast::<gtk::Widget>(),
        alternating(&roblox_settings_groups(state)).upcast(),
    ])
}

pub fn studio_tab(state: &AppState) -> adw::BreakpointBin {
    boxes_page(&[alternating(&studio_groups(state))])
}
