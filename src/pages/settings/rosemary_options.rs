use super::bound_rows::{
    choice_row, choice_row_when, named_choice_row, switch_row, switch_row_when,
};
use super::controller_access::controller_access_row;
use super::mangohud::mangohud_row;
use super::{Settings, SettingsMessage};
use crate::components::fields::field;
use crate::components::preferences::{preference_group, preference_row};
use crate::components::sizes::FIELD_WIDTH;
use crate::components::style::Look;
use crate::quadra::Message;
use crate::state::{AppState, CommandKey, Renderer, USE_MONITOR_REFRESH_RATE};
use iced::Element;

pub fn graphics_group<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
) -> Element<'a, Message> {
    let renderer = state.renderer();

    preference_group(look)
        .title("Graphics")
        .description("Rosemary options for how Roblox draws to the screen.")
        .push(
            choice_row(look, "Renderer", renderer, |state, renderer| {
                state.set_renderer(renderer)
            })
            .subtitle("OpenGL is for older graphics cards")
            .details("The graphics API used for Rosemary. Use OpenGL if you have older hardware."),
        )
        .push(
            named_choice_row(
                look,
                "GPU",
                state.available_gpus(),
                state.gpu(),
                |state, gpu| state.set_gpu(gpu),
                None,
                renderer == Renderer::Metal,
            )
            .subtitle("Which graphics card draws the game")
            .details("The graphics card Metal runs on through Vulkan."),
        )
        .push(
            choice_row_when(
                look,
                "Vulkan presentation mode",
                state.presentation_mode(),
                |state, mode| state.set_presentation_mode(mode),
                renderer == Renderer::Metal,
            )
            .subtitle("Immediate turns V-Sync off")
            .details("How frames are shown on screen. Immediate turns V-Sync off."),
        )
        .push(
            switch_row_when(
                look,
                "Limit FPS to the refresh rate",
                state.display_sync(),
                |state, on| state.set_display_sync(on),
                renderer == Renderer::Metal,
            )
            .subtitle("One frame per refresh. Less heat and power")
            .details("Roblox draws one frame per refresh, as on a Mac: the Refresh rate below if set, else the monitor's. Less GPU load and power."),
        )
        .push(
            switch_row_when(
                look,
                "Fast color blending",
                state.fast_color_blending(),
                |state, on| state.set_fast_color_blending(on),
                renderer == Renderer::Metal,
            )
            .subtitle("Faster, but fog and colours can look a little different")
            .details("Faster shaders, but fog and colors can look slightly different."),
        )
        .push(
            choice_row_when(
                look,
                "OpenGL swap interval",
                state.opengl_swap_interval(),
                |state, interval| state.set_opengl_swap_interval(interval),
                renderer == Renderer::OpenGl,
            )
            .subtitle("Only with the OpenGL renderer")
            .details("Used instead of the presentation mode with the OpenGL renderer."),
        )
        .push(refresh_rate_row(settings, state, look))
        .push(mangohud_row(state, look))
        .into()
}

pub fn input_group<'a>(settings: &Settings, state: &AppState, look: Look) -> Element<'a, Message> {
    preference_group(look)
        .title("Input & windows")
        .description("Rosemary options for the keyboard, mouse and window.")
        .push(
            choice_row(look, "Title bar", state.title_bar(), |state, title_bar| {
                state.set_title_bar(title_bar)
            })
            .subtitle("Mac-style shows Roblox's menus in the title bar")
            .details("Mac-style shows Roblox's menus inside the title bar."),
        )
        .push(
            switch_row(
                look,
                "Show Roblox's menus",
                state.show_menu_bar(),
                |state, on| state.set_show_menu_bar(on),
            )
            .subtitle("Their shortcuts work when hidden, too")
            .details(
                "The Roblox, Edit and Window menus. Their shortcuts keep working when hidden.",
            ),
        )
        .push(
            choice_row(look, "Command key", state.command_key(), |state, key| {
                state.set_command_key(key)
            })
            .subtitle("The key Roblox sees as Command")
            .details("The key Roblox sees as ⌘ Command."),
        )
        .push(
            switch_row_when(
                look,
                "Ctrl for editing shortcuts",
                state.ctrl_for_edit_shortcuts(),
                |state, on| state.set_ctrl_for_edit_shortcuts(on),
                state.command_key() != CommandKey::Ctrl,
            )
            .subtitle("Copy, paste and undo work with Ctrl")
            .details("Ctrl+A, C, V, X, Y and Z act as their ⌘ Command versions."),
        )
        .push(
            switch_row(
                look,
                "Plain Ctrl+click",
                state.plain_ctrl_click(),
                |state, on| state.set_plain_ctrl_click(on),
            )
            .subtitle("Ctrl and a click stays a normal click")
            .details("Treat Ctrl+left click as a left click instead of a right click."),
        )
        .push(
            switch_row_when(
                look,
                "Open web pages in a separate window",
                state.web_window(),
                |state, on| state.set_web_window(on),
                settings.has_web_window,
            )
            .subtitle(if settings.has_web_window {
                "Try this if Roblox's web pages are blank or freeze. Works with Quadra's Rosemary."
            } else {
                "This build of Quadra doesn't include the web page window."
            }),
        )
        .push(
            switch_row(
                look,
                "Force web page compositing",
                state.web_compositing(),
                |state, on| state.set_web_compositing(on),
            )
            .subtitle("Try this if web pages in Roblox flicker")
            .details("Try this if Roblox's web pages are blank or flicker."),
        )
        .push_maybe(controller_access_row(settings.allows_controllers, look))
        .into()
}

fn refresh_rate_row<'a>(
    settings: &'a Settings,
    state: &AppState,
    look: Look,
) -> Element<'a, Message> {
    let shown = settings
        .invalid_refresh_rate
        .clone()
        .unwrap_or_else(|| refresh_rate_as_text(state.refresh_rate()));

    let input = field(
        look,
        "The monitor's",
        &shown,
        settings.invalid_refresh_rate.is_none(),
    )
    .width(look.sized(FIELD_WIDTH))
    .on_input(|text| Message::Settings(SettingsMessage::RefreshRateChanged(text)));

    preference_row(look, "Refresh rate (Hz)")
        .subtitle("What Roblox is told your monitor does")
            .details("The refresh rate Roblox is told the display has. Default's to the monitor's refresh rate.")
        .suffix(input)
        .into()
}

fn refresh_rate_as_text(rate: u32) -> String {
    if rate == USE_MONITOR_REFRESH_RATE {
        String::new()
    } else {
        rate.to_string()
    }
}

pub fn refresh_rate_from_text(text: &str) -> Option<u32> {
    let text = text.trim();
    if text.is_empty() {
        Some(USE_MONITOR_REFRESH_RATE)
    } else {
        text.parse().ok()
    }
}
