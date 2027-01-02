use crate::components::bound_rows::{explain, number_row, switch_row};
use crate::i18n::tr;
use crate::state::{AppState, Client};
use adw::prelude::*;

pub fn session_group(state: &AppState) -> adw::PreferencesGroup {
    let hide_row = switch_row(
        state,
        "hide-launcher-while-playing",
        tr!("Hide Quadra while playing"),
    );
    explain(
        &hide_row,
        tr!("The window closes once Roblox opens"),
        tr!("Closes the window once Roblox opens. Quadra quits with the game"),
    );

    let reopen_row = switch_row(
        state,
        "open-after-exit",
        tr!("Open Quadra after Roblox exits"),
    );

    let close_row = switch_row(
        state,
        "close-after-leaving",
        tr!("Close Roblox after leaving a game"),
    );
    close_row.set_subtitle(tr!("Instead of going back to Roblox's home page"));

    let group = adw::PreferencesGroup::builder()
        .title(tr!("While playing"))
        .build();
    group.add(&close_row);
    group.add(&hide_row);
    group.add(&reopen_row);
    group
}

pub fn playing_group(state: &AppState) -> adw::PreferencesGroup {
    let playtime_row = switch_row(state, "show-playtime", tr!("Show playtime"));
    playtime_row.set_subtitle(tr!("Show your total Roblox playtime on the Play page"));

    let location_row = switch_row(
        state,
        "notify-server-location",
        tr!("Notify of server location"),
    );
    explain(
        &location_row,
        tr!("Says which city your server is in, through ipinfo.io"),
        tr!(
            "Looks up where your server is through ipinfo.io and shows a notification. \
             ipinfo.io is sent the server's IP address and also sees yours"
        ),
    );

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Playtime and servers"))
        .build();
    group.add(&playtime_row);
    group.add(&location_row);
    group
}

pub fn performance_group(state: &AppState, client: Client) -> adw::PreferencesGroup {
    let group = cpu_group(state, client);
    group.add(&video_memory_row(state, client));
    group
}

pub fn tetra_performance_group(state: &AppState) -> adw::PreferencesGroup {
    cpu_group(state, Client::Player)
}

fn cpu_group(state: &AppState, client: Client) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Performance"))
        .build();
    group.add(&cpu_core_limit_row(state, client));
    group
}

fn cpu_core_limit_row(state: &AppState, client: Client) -> adw::SpinRow {
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get() as u32);
    let row = number_row(
        state,
        client.option("cpu-core-limit"),
        tr!("Limit CPU cores"),
        0..=cores,
        1,
    );
    row.set_subtitle(tr!("Experimental. 0 means no limit"));
    row
}

const MAX_VIDEO_MEMORY_MB: u32 = 65536;
const VIDEO_MEMORY_STEP_MB: u32 = 256;

fn video_memory_row(state: &AppState, client: Client) -> adw::SpinRow {
    let row = number_row(
        state,
        client.option("video-memory-mb"),
        tr!("Video memory (MB)"),
        0..=MAX_VIDEO_MEMORY_MB,
        VIDEO_MEMORY_STEP_MB,
    );
    explain(
        &row,
        tr!("Raise it if textures look blurry. 0 detects it"),
        tr!(
            "Tells Roblox how much video memory you have. 0 detects it. \
             Raise it if textures look blurry on an integrated GPU"
        ),
    );
    row
}
