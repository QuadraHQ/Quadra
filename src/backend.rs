mod account;
pub mod animations;
mod background;
mod bloxstrap_rpc;
mod butter_access;
mod cache;
mod controller_access;
mod cpu_limit;
mod desktop_entries;
mod destination;
mod diagnostics;
mod discord_access;
mod discord_ipc;
mod discord_presence;
mod download;
mod fast_flag_allowlist;
mod fast_flags;
mod flatpak_override;
pub mod fonts;
mod game_activity;
mod game_details;
mod gpus;
mod handlers;
mod launch;
mod launch_request;
mod live_log;
mod mangohud;
mod mime_defaults;
mod mods;
mod paths;
mod prefix;
mod quadra_rosemary;
mod regions;
mod release_channel;
mod req_agent;
mod roblox;
mod roblox_settings;
mod runners;
mod server_history;
mod server_location;
mod telemetry;
pub mod themes;
mod updater;
mod vr;
mod web_window;

pub use account::sign_out;
pub use butter_access::missing as missing_butter_access;
pub use cache::clear as clear_roblox_cache;
pub use controller_access::{
    command_to_change as controller_access_command, is_granted as controller_access_is_granted,
};
pub use desktop_entries::Shortcut;
pub use diagnostics::hardware_report;
pub use discord_access::{MissingDiscordAccess, missing as missing_discord_access};
pub use fast_flag_allowlist::is_ignored as flag_is_ignored;
pub use gpus::refresh as list_gpus;
pub use handlers::Handler;
pub use handlers::is_enabled as handler_is_enabled;
pub use launch::launch_wrapper_problem;
pub use launch_request::{LaunchRequest, StudioTarget};
pub use mangohud::is_installed as mangohud_is_installed;
pub use mods::{disabled_units as disabled_mods, enable_unit as enable_mod, folder as mods_folder};
pub use quadra_rosemary::installed_version as installed_quadra_rosemary_version;
pub use roblox_settings::{change as change_roblox_setting, refresh as reload_roblox_settings};
pub use server_history::forget_all as forget_server_history;
pub use updater::{can_update_itself, check as check_for_updates, install as install_update};
pub use web_window::is_installed as web_window_is_installed;

pub const ROVALRA_IS_ENABLED: bool = false;

use crate::state::{
    AppState, Client, Interface, QUADRA_PREFIX, QUADRA_RUNNER, Regions, SAME_RUNNER_AS_PLAYER,
};
use crate::utils::{is_executable_file, is_running_in_flatpak};
use background::{Progress, run_quietly, run_task};
use destination::Destination;
use gtk::glib;
use runners::Runner;
use std::path::{Path, PathBuf};

const PROPERTIES_THAT_DECIDE_SELECTED_RUNNER: [&str; 2] = ["runner", "custom-runner-path"];

pub fn initialize(state: &AppState) {
    state.connect_properties_notify(
        &PROPERTIES_THAT_DECIDE_SELECTED_RUNNER,
        refresh_selected_runner_status,
    );
    state.connect_properties_notify(&["vr"], install_vr_runtime_when_turned_on);
    state.connect_properties_notify(&["prefix"], |state| {
        account::refresh(state);
        roblox_settings::refresh(state);
    });
    updater::initialize(state);
    fonts::load(state);
    themes::load(state);
    quadra_rosemary::look_for_update(state);
    fast_flag_allowlist::initialize();
    fast_flags::initialize(state);
    discord_presence::initialize(state);
    server_history::initialize(state);
    server_location::initialize(state);
    refresh(state);
    refresh_desktop_entries(state);
    if state.first_launch() {
        prefer_an_installed_runner(state);
    }
}

pub fn initialize_for_terminal(state: &AppState) {
    state.connect_properties_notify(
        &PROPERTIES_THAT_DECIDE_SELECTED_RUNNER,
        refresh_selected_runner_status,
    );
    state.connect_properties_notify(&["prefix"], |state| {
        account::refresh(state);
        roblox_settings::refresh(state);
    });
    quadra_rosemary::look_for_update(state);
    fast_flags::initialize(state);
    server_history::initialize(state);
    gpus::refresh(state);
    refresh(state);
}

pub fn refresh(state: &AppState) {
    let runners = runners::discover(&state.custom_runner_path());
    state.set_available_runners(
        runners
            .iter()
            .map(|runner| runner.name.clone())
            .collect::<Vec<_>>(),
    );
    state.set_darwin_base_installed(prefix::has_darwin_base(&paths::quadra_prefix_directory()));
    quadra_rosemary::forget_installed_update(state);
    refresh_selected_runner_status(state);

    let installed_roblox = roblox::installed_release(Client::Player);
    state.set_roblox_installed(installed_roblox.is_some());
    state.set_roblox_version(
        installed_roblox
            .map(|release| release.version)
            .unwrap_or_default(),
    );

    let installed_studio = roblox::installed_release(Client::Studio);
    state.set_studio_installed(installed_studio.is_some());
    state.set_studio_version(
        installed_studio
            .map(|release| release.version)
            .unwrap_or_default(),
    );

    account::refresh(state);
    roblox_settings::refresh(state);
}

fn look_for_newer_darwin_base(state: &AppState) {
    let runner = selected_runner(state).filter(Runner::is_installed);
    let (Some(runner), Some(prefix_directory)) = (runner, updatable_prefix(state)) else {
        state.set_newer_darwin_base("");
        return;
    };

    let state = state.clone();
    run_quietly(
        move || prefix::newer_darwin_base(&runner.executable, &prefix_directory),
        move |newer_release| match newer_release {
            Ok(newer_release) => state.set_newer_darwin_base(newer_release.unwrap_or_default()),
            Err(error) => eprintln!("Couldn't check for a newer Darwin base: {error:#}"),
        },
    );
}

fn updatable_prefix(state: &AppState) -> Option<PathBuf> {
    (state.prefix() == QUADRA_PREFIX && state.darwin_base_installed())
        .then(paths::quadra_prefix_directory)
}

fn update_darwin_base_before_launch(
    rosemary: &Path,
    prefix_directory: Option<&Path>,
    progress: &Progress,
) {
    let Some(prefix_directory) = prefix_directory else {
        return;
    };
    if let Err(error) = prefix::update_darwin_base_if_outdated(rosemary, prefix_directory, progress)
    {
        eprintln!("Couldn't update the Darwin base, launching with the current one: {error:#}");
    }
}

pub fn install(state: &AppState, client: Client) {
    let runner = selected_runner(state);
    let should_install_quadra_rosemary = runner
        .as_ref()
        .is_some_and(|runner| runner.is_quadra() && !runner.is_installed());
    let installed_rosemary = runner
        .filter(Runner::is_installed)
        .map(|runner| runner.executable);
    let quadra_prefix_needs_darwin_base =
        state.prefix() == QUADRA_PREFIX && !state.darwin_base_installed();
    let client_is_missing = !state.is_installed(client);

    run_task(
        state,
        move |progress| {
            let rosemary = if should_install_quadra_rosemary {
                quadra_rosemary::install(progress)?;
                Some(quadra_rosemary::executable())
            } else {
                installed_rosemary
            };

            if let Some(rosemary) = rosemary.filter(|_| quadra_prefix_needs_darwin_base) {
                progress.step("Setting up the prefix");
                prefix::install_darwin_base(&rosemary, &paths::quadra_prefix_directory())?;
            }

            if client_is_missing {
                progress.step(format!("Finding the latest {} version", client.name()));
                let latest = roblox::latest_release(client)?;
                roblox::install(client, &latest, progress)?;
            }

            Ok(())
        },
        |state, ()| refresh(state),
    );
}

pub fn install_rosemary(state: &AppState) {
    run_task(state, quadra_rosemary::install, |state, ()| {
        refresh(state);
        state.set_runner(QUADRA_RUNNER);
        quadra_rosemary::look_for_update(state);
    });
}

fn prepare_runner(
    runner: Runner,
    prefix_to_update: Option<&Path>,
    progress: &Progress,
) -> anyhow::Result<Runner> {
    if runner.is_quadra() && !runner.is_installed() {
        quadra_rosemary::install(progress)?;
    }
    update_quadra_rosemary_before_launch(&runner, progress);
    let runner = runner.with_current_executable();
    update_darwin_base_before_launch(&runner.executable, prefix_to_update, progress);
    Ok(runner)
}

fn update_quadra_rosemary_before_launch(runner: &Runner, progress: &Progress) {
    let Some(release) = runner
        .is_quadra()
        .then(quadra_rosemary::available_update)
        .flatten()
    else {
        return;
    };
    if let Err(error) = quadra_rosemary::update(&release, progress) {
        eprintln!("Couldn't update Rosemary, launching with the current one: {error:#}");
    }
}

pub fn install_darwin_base(state: &AppState) {
    run_prefix_task(
        state,
        "Installing the Darwin base",
        prefix::install_darwin_base,
    );
}

pub fn repair_prefix(state: &AppState) {
    run_prefix_task(state, "Repairing the prefix", prefix::repair);
}

pub fn update_quadra_rosemary(state: &AppState) {
    if state.busy() || state.running() {
        return;
    }
    let Some(release) = quadra_rosemary::available_update() else {
        return;
    };

    run_task(
        state,
        move |progress| quadra_rosemary::update(&release, progress),
        |state, ()| refresh(state),
    );
}

pub fn update_darwin_base(state: &AppState) {
    run_prefix_task(
        state,
        "Updating the Darwin base",
        prefix::update_darwin_base,
    );
}

pub fn play(state: &AppState) {
    start_playing(state, Destination::RobloxApp);
}

pub fn launch(state: &AppState, request: LaunchRequest) {
    match request {
        LaunchRequest::Roblox { link: None } => play(state),
        LaunchRequest::Roblox { link: Some(link) } => start_playing(state, Destination::Link(link)),
        LaunchRequest::Studio(target) => open_studio(state, target),
    }
}

pub fn finish_sign_in(state: &AppState, request: &LaunchRequest) -> bool {
    let client = request.client();
    let Some(link) = request.sign_in_link() else {
        return false;
    };
    if !state.running() || state.running_client() != client {
        return false;
    }
    if let Err(error) = launch::hand_to_running_roblox(client, link) {
        state.report_error(&format!("{error:#}"));
    }
    true
}

pub fn join_game(state: &AppState, place_id: u64) {
    let region_key = state.preferred_region();
    let destination = if !ROVALRA_IS_ENABLED || region_key.is_empty() {
        Destination::AnyServer { place_id }
    } else {
        Destination::ServerInRegion {
            place_id,
            region_label: state.regions().label_of(&region_key),
            avoided_job_ids: state.server_history().job_ids_in(place_id),
            region_key,
        }
    };
    start_playing(state, destination);
}

pub fn rejoin_server(state: &AppState, place_id: u64, job_id: &str) {
    start_playing(
        state,
        Destination::Server {
            place_id,
            job_id: job_id.to_owned(),
        },
    );
}

pub fn load_regions(state: &AppState) {
    if !ROVALRA_IS_ENABLED || !state.regions().0.is_empty() {
        return;
    }

    let state = state.clone();
    run_quietly(regions::available, move |regions| match regions {
        Ok(regions) => state.set_regions(Regions(regions)),
        Err(error) => eprintln!("Couldn't get the list of regions: {error:#}"),
    });
}

pub fn diagnostics_directory() -> std::path::PathBuf {
    glib::user_special_dir(glib::UserDirectory::Documents).unwrap_or_else(glib::home_dir)
}

pub fn collect_diagnostics_in_background(state: &AppState) {
    collect_diagnostics_then(state, |_, archive| {
        gtk::FileLauncher::new(Some(&gtk::gio::File::for_path(archive))).open_containing_folder(
            gtk::Window::NONE,
            gtk::gio::Cancellable::NONE,
            |_| {},
        );
    });
}

pub fn collect_diagnostics_then(
    state: &AppState,
    when_finished: impl FnOnce(&AppState, PathBuf) + 'static,
) {
    let summary = diagnostics::quadra_summary(state);
    let directory = diagnostics_directory();

    run_task(
        state,
        move |progress| {
            progress.step("Collecting diagnostics");
            diagnostics::collect(&summary, &directory)
        },
        when_finished,
    );
}

pub fn collect_diagnostics(directory: &Path) -> anyhow::Result<std::path::PathBuf> {
    let state = AppState::load();
    diagnostics::collect(&diagnostics::quadra_summary(&state), directory)
}

fn install_vr_runtime_when_turned_on(state: &AppState) {
    if state.vr() && !state.busy() && !vr::runtime_is_installed() {
        run_task(state, vr::install_runtime, |_, ()| {});
    }
}

fn start_playing_in_vr(state: &AppState, destination: Destination) {
    let place_id = destination.place_id();

    run_task(
        state,
        move |progress| {
            if !vr::runtime_is_installed() {
                vr::install_runtime(progress)?;
            }
            vr::prepare_payload(progress)
        },
        move |state, library| {
            if let Err(error) = launch::start_vr(state, &library, place_id) {
                state.report_error(&format!("{error:#}"));
            }
        },
    );
}

fn start_playing(state: &AppState, destination: Destination) {
    if state.busy() || state.running() {
        return;
    }
    if state.vr() {
        start_playing_in_vr(state, destination);
        return;
    }
    let Some(runner) = selected_runner(state) else {
        state.report_error("The selected runner can't be found. Choose another one in Settings.");
        return;
    };
    let installed = roblox::installed_release(Client::Player);
    let mod_settings = mods::ModSettings::of(state);
    let prefix_to_update = updatable_prefix(state);

    run_task(
        state,
        move |progress| {
            let runner = prepare_runner(runner, prefix_to_update.as_deref(), progress)?;
            roblox::install_or_update(Client::Player, installed.as_ref(), progress)?;
            progress.step("Applying mods");
            mods::prepare(&mod_settings)?;
            Ok((destination.resolve(progress), runner))
        },
        move |state, (launch, runner)| {
            refresh(state);
            if let Some(picked_server) = launch.picked_server {
                server_history::expect_join_to(picked_server);
            }
            if let Err(error) = launch::start_roblox(state, &runner, launch.uri.as_deref()) {
                state.report_error(&format!("{error:#}"));
            }
        },
    );
}

pub fn open_studio(state: &AppState, target: StudioTarget) {
    if state.busy() || state.running() {
        return;
    }
    let Some(runner) = studio_runner(state) else {
        state.report_error(
            "The runner chosen for Studio can't be found. Choose another one in Settings.",
        );
        return;
    };
    let installed = roblox::installed_release(Client::Studio);
    let prefix_to_update = updatable_prefix(state);

    run_task(
        state,
        move |progress| {
            let runner = prepare_runner(runner, prefix_to_update.as_deref(), progress)?;
            roblox::install_or_update(Client::Studio, installed.as_ref(), progress)?;
            Ok(runner)
        },
        move |state, runner| {
            refresh(state);
            if let Err(error) = launch::start_studio(state, &runner, &target) {
                state.report_error(&format!("{error:#}"));
            }
        },
    );
}

pub fn has_shortcut(shortcut: Shortcut) -> bool {
    shortcut.entry().exists()
}

pub fn add_shortcut(state: &AppState, shortcut: Shortcut) {
    if let Err(error) = shortcut.entry_for(state.interface()).add() {
        state.report_error(&format!("{error:#}"));
    }
}

pub fn interface_can_be_changed() -> bool {
    !is_running_in_flatpak()
}

pub fn set_interface(state: &AppState, interface: Interface) {
    if !interface_can_be_changed() || state.interface() == interface {
        return;
    }
    state.set_interface(interface);
    let shortcut = Shortcut::Quadra.entry_for(interface);
    let written = match shortcut.exists() {
        true => shortcut.refresh(),
        false => shortcut.add(),
    };
    if let Err(error) = written {
        state.report_error(&format!("{error:#}"));
    }
}

pub fn open_quadra_shortcut(state: &AppState) -> anyhow::Result<()> {
    Shortcut::Quadra.entry_for(state.interface()).launch()
}

pub fn remove_shortcut(state: &AppState, shortcut: Shortcut) {
    if let Err(error) = shortcut.entry().remove() {
        state.report_error(&format!("{error:#}"));
    }
}

pub fn set_handler_enabled(state: &AppState, handler: Handler, enabled: bool) {
    let result = if enabled {
        handlers::enable(handler)
    } else {
        handlers::disable(handler)
    };
    if let Err(error) = result {
        state.report_error(&format!("{error:#}"));
    }
}

pub fn stop(state: &AppState) {
    if state.running() && !state.stopping() {
        state.set_stopping(true);
        launch::stop_roblox();
    }
}

pub fn use_custom_runner(state: &AppState, executable: &Path) {
    if !is_executable_file(executable) {
        state.report_error(&format!(
            "{} isn't an executable file, so it can't be used as a runner.",
            executable.display()
        ));
        return;
    }

    state.set_custom_runner_path(executable.display().to_string());
    refresh(state);
    state.set_runner(runners::custom_runner_name(executable));
}

fn refresh_selected_runner_status(state: &AppState) {
    let selected_runner_is_installed =
        selected_runner(state).is_some_and(|runner| runner.is_installed());
    state.set_rosemary_installed(selected_runner_is_installed);

    look_for_newer_darwin_base(state);
}

fn prefer_an_installed_runner(state: &AppState) {
    let quadra_rosemary_is_missing = !quadra_rosemary::executable().is_file();
    let other_installed_runner = runners::discover(&state.custom_runner_path())
        .into_iter()
        .find(|runner| !runner.is_quadra() && runner.is_installed());

    if quadra_rosemary_is_missing && let Some(runner) = other_installed_runner {
        state.set_runner(runner.name);
    }
}

fn refresh_desktop_entries(state: &AppState) {
    let interface = state.interface();
    let entries = Shortcut::ALL
        .map(|shortcut| shortcut.entry_for(interface))
        .into_iter()
        .chain(Handler::ALL.map(Handler::entry));
    for entry in entries {
        if let Err(error) = entry.refresh() {
            eprintln!("Couldn't update {}: {error:#}", entry.file_name);
        }
    }
}

fn selected_runner(state: &AppState) -> Option<Runner> {
    runners::find(&state.runner(), &state.custom_runner_path())
}

fn studio_runner(state: &AppState) -> Option<Runner> {
    match state.studio_runner().as_str() {
        SAME_RUNNER_AS_PLAYER => selected_runner(state),
        name => runners::find(name, &state.custom_runner_path()),
    }
}

fn run_prefix_task(
    state: &AppState,
    description: &'static str,
    action: fn(&Path, &Path) -> anyhow::Result<()>,
) {
    if state.busy() {
        return;
    }
    let Some(runner) = selected_runner(state).filter(Runner::is_installed) else {
        state.report_error("The selected runner isn't installed. Install it first.");
        return;
    };

    run_task(
        state,
        move |progress| {
            progress.step(description);
            action(&runner.executable, &paths::quadra_prefix_directory())
        },
        |state, ()| refresh(state),
    );
}
