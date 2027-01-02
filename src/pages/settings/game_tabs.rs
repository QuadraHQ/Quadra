use super::mods::mods_groups;
use super::roblox_settings::{roblox_settings_groups, status_group};
use super::rosemary_options::{graphics_group, input_group, tetra_graphics_group};
use super::session::{performance_group, playing_group, tetra_performance_group};
use crate::backend;
use crate::components::bound_rows::{show_when, switch_row};
use crate::components::boxes::{boxes_page, column};
use crate::components::reset_tab_button::reset_tab_button;
use crate::i18n::tr;
use crate::state::{AppState, Client, ClientOptions, FpsLimit, Runtime};
use adw::prelude::*;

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

const TETRA_GRAPHICS_PROPERTIES: [&str; 4] = ["gpu", "mangohud", "refresh_rate", "cpu_core_limit"];

pub fn graphics_tab(state: &AppState, client: Client) -> gtk::ScrolledWindow {
    let groups = [
        graphics_group(state, client),
        performance_group(state, client),
    ];
    let reset = reset_tab_button(state, tr!("Graphics"), move |state| {
        if client == Client::Player {
            put_fps_limit_back(state, Runtime::Rosemary);
        }
        state.put_back(&ClientOptions::Graphics.properties_of(client));
    });
    options_page(state, client, ClientOptions::Graphics, &groups, &reset)
}

pub fn tetra_graphics_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[
        tetra_graphics_group(state).upcast::<gtk::Widget>(),
        tetra_performance_group(state).upcast(),
        reset_tab_button(state, tr!("Graphics"), |state| {
            put_fps_limit_back(state, Runtime::Tetra);
            state.put_back(&TETRA_GRAPHICS_PROPERTIES);
        })
        .upcast(),
    ])
}

fn put_fps_limit_back(state: &AppState, runtime: Runtime) {
    if state.fps_limit_can_be_changed(runtime) {
        backend::set_fps_limit(state, runtime, FpsLimit::Default);
    }
}

pub fn input_tab(state: &AppState, client: Client) -> gtk::ScrolledWindow {
    let reset = reset_tab_button(state, tr!("Input"), move |state| {
        state.put_back(&ClientOptions::Input.properties_of(client));
        if client == Client::Player {
            state.put_back(&["web-window"]);
        }
    });
    let groups = [input_group(state, client)];
    options_page(state, client, ClientOptions::Input, &groups, &reset)
}

fn options_page(
    state: &AppState,
    client: Client,
    options: ClientOptions,
    groups: &[adw::PreferencesGroup],
    reset: &gtk::Button,
) -> gtk::ScrolledWindow {
    let own = column(groups);
    own.append(reset);
    if client == Client::Player {
        return boxes_page(&[own]);
    }
    let shared = options.shared_with_studio();
    show_when(&own, state, shared, |is_shared: bool| !is_shared);
    let shared_row = switch_row(state, shared, tr!("Same as Roblox"));
    shared_row.set_subtitle(tr!("Turn off to give Studio its own settings"));
    let shared_group = adw::PreferencesGroup::new();
    shared_group.add(&shared_row);
    boxes_page(&[shared_group.upcast::<gtk::Widget>(), own.upcast()])
}

pub fn mods_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[
        column(&mods_groups(state)).upcast::<gtk::Widget>(),
        reset_tab_button(state, tr!("Mods"), |state| state.put_back(&MODS_PROPERTIES)).upcast(),
    ])
}

pub fn in_game_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[
        playing_group(state).upcast::<gtk::Widget>(),
        status_group(state).upcast(),
        column(&roblox_settings_groups(state)).upcast(),
    ])
}

pub fn tetra_in_game_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[playing_group(state)])
}
