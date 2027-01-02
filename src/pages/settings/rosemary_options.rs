use super::controller_access::controller_access_row;
use super::fps_limit::{rosemary_fps_limit_row, tetra_fps_limit_row};
use super::mangohud::mangohud_row;
use crate::backend;
use crate::components::bound_rows::{
    FIELD_WIDTH, choice_row, explain, named_choice_row, switch_row,
};
use crate::i18n::{built_in, tr};
use crate::state::{
    AppState, Client, CommandKey, PresentationMode, Renderer, SwapInterval, TitleBar,
    USE_MONITOR_REFRESH_RATE, VirtualDesktop,
};
use crate::utils::x11_is_available;
use adw::prelude::*;

pub fn graphics_group(state: &AppState, client: Client) -> adw::PreferencesGroup {
    let renderer_row = choice_row::<Renderer>(state, client.option("renderer"), tr!("Renderer"));
    explain(
        &renderer_row,
        tr!("OpenGL is for older graphics cards"),
        tr!("The graphics API used for Rosemary. Use OpenGL if you have older hardware."),
    );

    let gpu_row = gpu_row(state, client);

    let presentation_mode_row = choice_row::<PresentationMode>(
        state,
        client.option("presentation-mode"),
        tr!("Vulkan presentation mode"),
    );
    explain(
        &presentation_mode_row,
        tr!("Immediate turns V-Sync off"),
        tr!("How frames are shown on screen. Immediate turns V-Sync off."),
    );

    let display_sync_row = switch_row(
        state,
        client.option("display-sync"),
        tr!("Limit FPS to the refresh rate"),
    );
    explain(
        &display_sync_row,
        tr!("One frame per refresh. Less heat and power"),
        tr!(
            "Draws one frame per refresh, as on a Mac: the Refresh rate below if set, else the monitor's. Less GPU load and power."
        ),
    );

    let fast_color_blending_row = switch_row(
        state,
        client.option("fast-color-blending"),
        tr!("Fast color blending"),
    );
    explain(
        &fast_color_blending_row,
        tr!("Faster, but fog and colours can look a little different"),
        tr!("Faster shaders, but fog and colors can look slightly different."),
    );

    let swap_interval_row = choice_row::<SwapInterval>(
        state,
        client.option("opengl-swap-interval"),
        tr!("OpenGL swap interval"),
    );
    explain(
        &swap_interval_row,
        tr!("Only with the OpenGL renderer"),
        tr!("Used instead of the presentation mode with the OpenGL renderer."),
    );

    let virtual_desktop_row = choice_row::<VirtualDesktop>(
        state,
        client.option("virtual-desktop"),
        tr!("Virtual desktop"),
    );
    explain(
        &virtual_desktop_row,
        &tr!(
            "All of {app}'s windows inside one. Only with Vulkan",
            app = client.short_name()
        ),
        tr!(
            "Every frame is copied into the desktop's window, so games can run slower. The title bar and presentation mode settings have no effect in it."
        ),
    );

    let vulkan_rows: [&gtk::Widget; 5] = [
        gpu_row.upcast_ref(),
        presentation_mode_row.upcast_ref(),
        display_sync_row.upcast_ref(),
        fast_color_blending_row.upcast_ref(),
        virtual_desktop_row.upcast_ref(),
    ];
    for row in vulkan_rows {
        allow_only_with(Renderer::Metal, row, state, client);
    }
    allow_only_with(
        Renderer::OpenGl,
        swap_interval_row.upcast_ref(),
        state,
        client,
    );

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Graphics"))
        .description(tr!(
            "Rosemary options for how {app} draws to the screen.",
            app = client.short_name()
        ))
        .build();
    group.add(&renderer_row);
    group.add(&gpu_row);
    group.add(&presentation_mode_row);
    group.add(&display_sync_row);
    group.add(&fast_color_blending_row);
    group.add(&swap_interval_row);
    group.add(&virtual_desktop_row);
    group.add(&x11_row(state, client));
    match client {
        Client::Player => group.add(&rosemary_fps_limit_row(state)),
        Client::Studio => group.add(&refresh_rate_row(state, client)),
    }
    group.add(&mangohud_row(state, client));

    group
}

fn allow_only_with(renderer: Renderer, row: &gtk::Widget, state: &AppState, client: Client) {
    state
        .bind_property(client.option("renderer"), row, "sensitive")
        .transform_to(move |_, chosen: Renderer| Some(chosen == renderer))
        .sync_create()
        .build();
}

fn x11_row(state: &AppState, client: Client) -> adw::SwitchRow {
    let row = switch_row(state, client.option("use-x11"), tr!("Run under X11"));
    let can_use_x11 = x11_is_available();
    let subtitle = if can_use_x11 {
        tr!("Uses X11 instead of Wayland")
    } else {
        tr!("Quadra can't find an X11 display")
    };
    explain(
        &row,
        subtitle,
        tr!("Can help if the window or mouse misbehaves on Wayland."),
    );
    row.set_sensitive(can_use_x11);
    row
}

pub fn tetra_graphics_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Graphics"))
        .description(tr!(
            "How Roblox draws to the screen. Tetra's own settings have more."
        ))
        .build();
    group.add(&gpu_row(state, Client::Player));
    group.add(&tetra_fps_limit_row(state));
    group.add(&mangohud_row(state, Client::Player));
    group
}

fn gpu_row(state: &AppState, client: Client) -> adw::ComboRow {
    let row = named_choice_row(
        state,
        client.option("gpu"),
        "available-gpus",
        tr!("GPU"),
        |_, name| built_in(name).to_owned(),
        None,
    );
    explain(
        &row,
        tr!("Which graphics card is used"),
        tr!("The graphics card Metal runs on through Vulkan."),
    );
    row
}

pub fn input_group(state: &AppState, client: Client) -> adw::PreferencesGroup {
    let app = client.short_name();
    let title_bar_row = choice_row::<TitleBar>(state, client.option("title-bar"), tr!("Title bar"));
    explain(
        &title_bar_row,
        &tr!("Mac-style shows {app}'s menus in the title bar", app = app),
        "",
    );

    let menu_bar_row = switch_row(
        state,
        client.option("show-menu-bar"),
        &tr!("Show {app}'s menus", app = app),
    );
    explain(
        &menu_bar_row,
        tr!("Their shortcuts work when hidden, too"),
        tr!("Menus like Edit and Window. Their shortcuts keep working when hidden."),
    );

    let command_key_row =
        choice_row::<CommandKey>(state, client.option("command-key"), tr!("Command key"));
    explain(
        &command_key_row,
        &tr!("The key {app} sees as ⌘ Command", app = app),
        "",
    );

    let ctrl_for_edit_shortcuts_row = switch_row(
        state,
        client.option("ctrl-for-edit-shortcuts"),
        tr!("Ctrl for editing shortcuts"),
    );
    explain(
        &ctrl_for_edit_shortcuts_row,
        tr!("Copy, paste and undo work with Ctrl"),
        tr!("Ctrl+A, C, V, X, Y and Z act as their ⌘ Command versions."),
    );

    let plain_ctrl_click_row = switch_row(
        state,
        client.option("plain-ctrl-click"),
        tr!("Plain Ctrl+click"),
    );
    explain(
        &plain_ctrl_click_row,
        tr!("Ctrl and a click stays a normal click"),
        tr!("Treat Ctrl+left click as a left click instead of a right click."),
    );

    state
        .bind_property(
            client.option("command-key"),
            &ctrl_for_edit_shortcuts_row,
            "sensitive",
        )
        .transform_to(|_, command_key: CommandKey| Some(command_key != CommandKey::Ctrl))
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Input &amp; windows"))
        .description(tr!("Rosemary options for the keyboard, mouse and window."))
        .build();
    group.add(&title_bar_row);
    group.add(&menu_bar_row);
    group.add(&command_key_row);
    group.add(&ctrl_for_edit_shortcuts_row);
    group.add(&plain_ctrl_click_row);
    if client == Client::Player {
        group.add(&web_window_row(state));
    }
    group.add(&web_compositing_row(state, client));
    if let Some(controller_access_row) = controller_access_row() {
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

fn web_compositing_row(state: &AppState, client: Client) -> adw::SwitchRow {
    let row = switch_row(
        state,
        client.option("web-compositing"),
        tr!("Force web page compositing"),
    );
    explain(&row, tr!("Try this if web pages are blank or flicker"), "");
    row
}

pub fn refresh_rate_row(state: &AppState, client: Client) -> adw::ActionRow {
    let refresh_rate_input = gtk::Entry::builder()
        .placeholder_text(tr!("The monitor's"))
        .width_chars(1)
        .max_width_chars(1)
        .width_request(FIELD_WIDTH)
        .valign(gtk::Align::Center)
        .build();

    let row = adw::ActionRow::builder()
        .title(tr!("Refresh rate (Hz)"))
        .subtitle(tr!(
            "What {app} is told your monitor does",
            app = client.short_name()
        ))
        .tooltip_text(tr!("Defaults to the monitor's refresh rate."))
        .build();
    row.add_suffix(&refresh_rate_input);

    state
        .bind_property(client.option("refresh-rate"), &refresh_rate_input, "text")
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
