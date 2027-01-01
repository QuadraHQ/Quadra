use super::controller_access::controller_access_row;
use super::fps_limit::fps_limit_row;
use super::mangohud::mangohud_row;
use super::tetra::only_with_rosemary;
use crate::backend;
use crate::components::bound_rows::{
    FIELD_WIDTH, choice_row, explain, named_choice_row, switch_row,
};
use crate::i18n::tr;
use crate::state::{
    AppState, Client, CommandKey, PresentationMode, Renderer, Runtime, SwapInterval, TitleBar,
    USE_MONITOR_REFRESH_RATE,
};
use adw::prelude::*;
use gtk::glib;

pub fn graphics_group(state: &AppState, client: Client) -> adw::PreferencesGroup {
    let renderer_row = choice_row::<Renderer>(state, client.option("renderer"), tr!("Renderer"));
    explain(
        &renderer_row,
        tr!("OpenGL is for older graphics cards"),
        tr!("The graphics API used for Rosemary. Use OpenGL if you have older hardware."),
    );

    let gpu_row = named_choice_row(
        state,
        client.option("gpu"),
        "available-gpus",
        tr!("GPU"),
        None,
    );
    explain(
        &gpu_row,
        tr!("Which graphics card is used"),
        tr!("The graphics card Metal runs on through Vulkan."),
    );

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

    state.follow_properties(
        &[client.option("renderer"), "runtime"],
        glib::clone!(
            #[weak]
            gpu_row,
            move |state| {
                let renderer: Renderer = state.property(client.option("renderer"));
                gpu_row.set_sensitive(
                    renderer == Renderer::Metal || state.runtime_of(client) == Runtime::Tetra,
                );
            }
        ),
    );

    state
        .bind_property(
            client.option("renderer"),
            &presentation_mode_row,
            "sensitive",
        )
        .transform_to(|_, renderer: Renderer| Some(renderer == Renderer::Metal))
        .sync_create()
        .build();

    state
        .bind_property(client.option("renderer"), &display_sync_row, "sensitive")
        .transform_to(|_, renderer: Renderer| Some(renderer == Renderer::Metal))
        .sync_create()
        .build();

    state
        .bind_property(
            client.option("renderer"),
            &fast_color_blending_row,
            "sensitive",
        )
        .transform_to(|_, renderer: Renderer| Some(renderer == Renderer::Metal))
        .sync_create()
        .build();

    state
        .bind_property(client.option("renderer"), &swap_interval_row, "sensitive")
        .transform_to(|_, renderer: Renderer| Some(renderer == Renderer::OpenGl))
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Graphics"))
        .build();
    state.follow_properties(
        &["runtime"],
        glib::clone!(
            #[weak]
            group,
            move |state| group.set_description(Some(&graphics_description(state, client)))
        ),
    );
    if client == Client::Player {
        let used_only_by_rosemary: [&gtk::Widget; 5] = [
            renderer_row.upcast_ref(),
            presentation_mode_row.upcast_ref(),
            display_sync_row.upcast_ref(),
            fast_color_blending_row.upcast_ref(),
            swap_interval_row.upcast_ref(),
        ];
        for row in used_only_by_rosemary {
            only_with_rosemary(row, state);
        }
    }
    group.add(&renderer_row);
    group.add(&gpu_row);
    group.add(&presentation_mode_row);
    group.add(&display_sync_row);
    group.add(&fast_color_blending_row);
    group.add(&swap_interval_row);
    match client {
        Client::Player => group.add(&fps_limit_row(state)),
        Client::Studio => group.add(&refresh_rate_row(state, client)),
    }
    group.add(&mangohud_row(state, client));

    group
}

fn graphics_description(state: &AppState, client: Client) -> String {
    match state.runtime_of(client) {
        Runtime::Rosemary => tr!(
            "Rosemary options for how {app} draws to the screen.",
            app = client.short_name()
        ),
        Runtime::Tetra => {
            tr!("How Roblox draws to the screen. Tetra's own settings have more.").to_owned()
        }
    }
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
