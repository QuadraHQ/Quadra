use super::bound_rows::{choice_row, named_choice_row, switch_row};
use super::controller_access::controller_access_row;
use super::mangohud::mangohud_row;
use crate::backend;
use crate::i18n::tr;
use crate::state::{
    AppState, Client, CommandKey, InputProperties, PresentationMode, Renderer, SwapInterval,
    TitleBar, USE_MONITOR_REFRESH_RATE,
};
use adw::prelude::*;

pub fn graphics_group(state: &AppState) -> adw::PreferencesGroup {
    let renderer_row = choice_row::<Renderer>(state, "renderer", tr!("Renderer"));
    renderer_row.set_subtitle(tr!(
        "The graphics API used for Rosemary. Use OpenGL if you have older hardware."
    ));

    let gpu_row = named_choice_row(state, "gpu", "available-gpus", tr!("GPU"), None);
    gpu_row.set_subtitle(tr!("The graphics card Metal runs on through Vulkan."));

    let presentation_mode_row =
        choice_row::<PresentationMode>(state, "presentation-mode", tr!("Vulkan presentation mode"));
    presentation_mode_row.set_subtitle(tr!(
        "How frames are shown on screen. Immediate turns V-Sync off."
    ));

    let display_sync_row = switch_row(state, "display-sync", tr!("Limit FPS to the refresh rate"));
    display_sync_row.set_subtitle(
        tr!("Roblox draws one frame per refresh, as on a Mac: the Refresh rate below if set, else the monitor's. Less GPU load and power."),
    );

    let fast_color_blending_row =
        switch_row(state, "fast-color-blending", tr!("Fast color blending"));
    fast_color_blending_row.set_subtitle(tr!(
        "Faster shaders, but fog and colors can look slightly different."
    ));

    let swap_interval_row =
        choice_row::<SwapInterval>(state, "opengl-swap-interval", tr!("OpenGL swap interval"));
    swap_interval_row.set_subtitle(tr!(
        "Used instead of the presentation mode with the OpenGL renderer."
    ));

    state
        .bind_property("renderer", &gpu_row, "sensitive")
        .transform_to(|_, renderer: Renderer| Some(renderer == Renderer::Metal))
        .sync_create()
        .build();

    state
        .bind_property("renderer", &presentation_mode_row, "sensitive")
        .transform_to(|_, renderer: Renderer| Some(renderer == Renderer::Metal))
        .sync_create()
        .build();

    state
        .bind_property("renderer", &display_sync_row, "sensitive")
        .transform_to(|_, renderer: Renderer| Some(renderer == Renderer::Metal))
        .sync_create()
        .build();

    state
        .bind_property("renderer", &fast_color_blending_row, "sensitive")
        .transform_to(|_, renderer: Renderer| Some(renderer == Renderer::Metal))
        .sync_create()
        .build();

    state
        .bind_property("renderer", &swap_interval_row, "sensitive")
        .transform_to(|_, renderer: Renderer| Some(renderer == Renderer::OpenGl))
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Graphics"))
        .description(tr!("Rosemary options for how Roblox draws to the screen."))
        .build();
    group.add(&renderer_row);
    group.add(&gpu_row);
    group.add(&presentation_mode_row);
    group.add(&display_sync_row);
    group.add(&fast_color_blending_row);
    group.add(&swap_interval_row);
    group.add(&refresh_rate_row(state));
    group.add(&mangohud_row(state));

    group
}

pub fn input_group(state: &AppState, client: Client) -> adw::PreferencesGroup {
    let input = InputProperties::of(client);

    let title_bar_row = choice_row::<TitleBar>(state, input.title_bar, tr!("Title bar"));
    title_bar_row.set_subtitle(tr!("Mac-style shows Roblox's menus inside the title bar."));

    let menu_bar_row = switch_row(state, input.show_menu_bar, tr!("Show Roblox's menus"));
    menu_bar_row.set_subtitle(tr!(
        "The Roblox, Edit and Window menus. Their shortcuts keep working when hidden."
    ));

    let command_key_row = choice_row::<CommandKey>(state, input.command_key, tr!("Command key"));
    command_key_row.set_subtitle(tr!("The key Roblox sees as ⌘ Command."));

    let ctrl_for_edit_shortcuts_row = switch_row(
        state,
        input.ctrl_for_edit_shortcuts,
        tr!("Ctrl for editing shortcuts"),
    );
    ctrl_for_edit_shortcuts_row.set_subtitle(tr!(
        "Ctrl+A, C, V, X, Y and Z act as their ⌘ Command versions."
    ));

    let plain_ctrl_click_row = switch_row(state, input.plain_ctrl_click, tr!("Plain Ctrl+click"));
    plain_ctrl_click_row.set_subtitle(tr!(
        "Treat Ctrl+left click as a left click instead of a right click."
    ));

    state
        .bind_property(input.command_key, &ctrl_for_edit_shortcuts_row, "sensitive")
        .transform_to(|_, command_key: CommandKey| Some(command_key != CommandKey::Ctrl))
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Input &amp; windows"))
        .description(match client {
            Client::Player => tr!("Rosemary options for Roblox's keyboard, mouse and window. \
                 Studio has its own in the Studio tab."),
            Client::Studio => {
                tr!("Rosemary options for Roblox Studio's keyboard, mouse and window.")
            }
        })
        .build();
    group.add(&title_bar_row);
    group.add(&menu_bar_row);
    group.add(&command_key_row);
    group.add(&ctrl_for_edit_shortcuts_row);
    group.add(&plain_ctrl_click_row);
    if client == Client::Player {
        group.add(&web_window_row(state));
    }
    group.add(&web_compositing_row(state, input.web_compositing));
    if client == Client::Player
        && let Some(controller_access_row) = controller_access_row()
    {
        group.add(&controller_access_row);
    }

    group
}

fn web_window_row(state: &AppState) -> adw::SwitchRow {
    let row = switch_row(
        state,
        "web-window",
        tr!("Open web pages in a separate window"),
    );
    let is_installed = backend::web_window_is_installed();
    row.set_sensitive(is_installed);
    row.set_subtitle(if is_installed {
        tr!("Try this if Roblox's web pages are blank or freeze. Works with Quadra's Rosemary.")
    } else {
        tr!("This build of Quadra doesn't include the web page window.")
    });
    row
}

fn web_compositing_row(state: &AppState, property: &str) -> adw::SwitchRow {
    let row = switch_row(state, property, tr!("Force web page compositing"));
    row.set_subtitle(tr!("Try this if Roblox's web pages are blank or flicker."));
    row
}

pub fn refresh_rate_row(state: &AppState) -> adw::ActionRow {
    let refresh_rate_input = gtk::Entry::builder()
        .placeholder_text(tr!("The monitor's"))
        .valign(gtk::Align::Center)
        .build();

    let row = adw::ActionRow::builder()
        .title(tr!("Refresh rate (Hz)"))
        .subtitle(tr!("The refresh rate Roblox is told the display has. Default's to the monitor's refresh rate."))
        .build();
    row.add_suffix(&refresh_rate_input);

    state
        .bind_property("refresh-rate", &refresh_rate_input, "text")
        .transform_to(|_, rate: u32| Some(refresh_rate_as_text(rate)))
        .transform_from(|_, text: String| refresh_rate_from_text(&text))
        .bidirectional()
        .sync_create()
        .build();

    row
}

fn refresh_rate_as_text(rate: u32) -> String {
    if rate == USE_MONITOR_REFRESH_RATE {
        String::new()
    } else {
        rate.to_string()
    }
}

fn refresh_rate_from_text(text: &str) -> Option<u32> {
    let text = text.trim();
    if text.is_empty() {
        Some(USE_MONITOR_REFRESH_RATE)
    } else {
        text.parse().ok()
    }
}
