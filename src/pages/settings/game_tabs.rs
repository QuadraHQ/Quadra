use super::loadout_group::loadout_group;
use super::mods::mods_groups;
use super::performance::{
    effects_group, fine_latency_group, frame_rate_group, latency_group, nvidia_group,
    picture_group, processor_group, rare_group,
};
use super::roblox_settings::{roblox_settings_groups, status_group};
use super::rosemary_options::{graphics_group, input_group};
use super::studio::studio_groups;
use crate::components::boxes::{alternating, boxes_page, fold, halves};
use crate::components::put_back_button::put_back_button;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;

const GRAPHICS_PROPERTIES: [&str; 19] = [
    "smooth_edges",
    "corner_shadows",
    "lamp_shadows",
    "sun_shadows",
    "shine",
    "lamp_glow",
    "render_scale",
    "upscaler",
    "smooth_motion",
    "dlss_directory",
    "renderer",
    "gpu",
    "presentation_mode",
    "display_sync",
    "fast_color_blending",
    "opengl_swap_interval",
    "refresh_rate",
    "mangohud",
    "loadout",
];
const SPEED_PROPERTIES: [&str; 23] = [
    "late_warp",
    "late_warp_ahead",
    "reflex",
    "reflex_fps",
    "tick_fps",
    "mouse_smooth",
    "tick_on_input",
    "tick_on_server",
    "main_thread_core",
    "spare_cpus",
    "lock_spins",
    "huge_pages",
    "background_fps",
    "confine_pointer",
    "dead_flags",
    "title_bar",
    "show_menu_bar",
    "command_key",
    "ctrl_for_edit_shortcuts",
    "plain_ctrl_click",
    "web_window",
    "web_compositing",
    "loadout",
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
    put_back_button(state, tab, |state| state.put_back(properties)).upcast()
}

pub fn graphics_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[
        loadout_group(state).upcast::<gtk::Widget>(),
        halves(&[effects_group(state)], &[picture_group(state)]).upcast(),
        fold(
            tr!("More graphics settings"),
            &halves(&[graphics_group(state)], &[nvidia_group(state)]),
        )
        .upcast(),
        put_back(state, tr!("Graphics"), &GRAPHICS_PROPERTIES),
    ])
}

pub fn speed_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[
        halves(&[latency_group(state)], &[frame_rate_group(state)]).upcast::<gtk::Widget>(),
        fold(tr!("Processor, for experts"), &processor_group(state)).upcast(),
        fold(
            tr!("More speed settings"),
            &halves(
                &[input_group(state)],
                &[fine_latency_group(state), rare_group(state)],
            ),
        )
        .upcast(),
        put_back(state, tr!("Speed"), &SPEED_PROPERTIES),
    ])
}

pub fn mods_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[
        alternating(&mods_groups(state)).upcast::<gtk::Widget>(),
        put_back(state, tr!("Mods"), &MODS_PROPERTIES),
    ])
}

pub fn roblox_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[
        status_group(state).upcast::<gtk::Widget>(),
        alternating(&roblox_settings_groups(state)).upcast(),
    ])
}

pub fn studio_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[alternating(&studio_groups(state))])
}
