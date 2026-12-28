use super::bound_rows::{SpinRange, spin_row, switch_row, typed_spin_row};
use crate::components::preferences::preference_group;
use crate::components::style::Look;
use crate::quadra::Message;
use crate::state::AppState;
use iced::Element;

const MAX_VIDEO_MEMORY_MB: u32 = 65536;
const VIDEO_MEMORY_STEP_MB: u32 = 256;

pub fn session_group<'a>(state: &AppState, look: Look) -> Element<'a, Message> {
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get() as u32);

    preference_group(look)
        .title("While playing")
        .push(
            switch_row(
                look,
                "Hide Quadra while playing",
                state.hide_launcher_while_playing(),
                |state, on| state.set_hide_launcher_while_playing(on),
            )
            .subtitle("Closes the window once Roblox opens. Quadra quits with the game"),
        )
        .push(switch_row(
            look,
            "Open Quadra after Roblox exits",
            state.open_after_exit(),
            |state, on| state.set_open_after_exit(on),
        ))
        .push(
            switch_row(look, "Show playtime", state.show_playtime(), |state, on| {
                state.set_show_playtime(on)
            })
            .subtitle("Show your total Roblox playtime on the home page"),
        )
        .push(
            switch_row(
                look,
                "Notify of server location",
                state.notify_server_location(),
                |state, on| state.set_notify_server_location(on),
            )
            .subtitle(
                "Looks up where your server is through ipinfo.io and shows a notification. \
                 ipinfo.io is sent the server's address and sees your own",
            ),
        )
        .push(
            spin_row(
                look,
                "Limit CPU cores",
                state.cpu_core_limit(),
                SpinRange {
                    values: 0..=cores,
                    step: 1,
                },
                |state, cores| state.set_cpu_core_limit(cores),
                true,
            )
            .subtitle("Experimental. 0 lets Roblox use every core"),
        )
        .push(
            typed_spin_row(
                look,
                "Video memory (MB)",
                state.video_memory_mb(),
                MAX_VIDEO_MEMORY_MB,
                VIDEO_MEMORY_STEP_MB,
                |state, megabytes| state.set_video_memory_mb(megabytes),
                true,
            )
            .subtitle(
                "Tells Roblox how much video memory you have. 0 detects it. \
                 Raise it if textures look blurry on an integrated GPU",
            ),
        )
        .into()
}
