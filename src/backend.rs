mod account;
pub mod animations;
mod appimage_runners;
mod background;
mod bloxstrap_rpc;
mod butter_access;
mod cache;
mod controller_access;
mod cpu_limit;
pub mod desktop_colors;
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
mod game_art;
mod game_details;
mod gpus;
mod handlers;
mod kernel_module_access;
mod launch;
mod launch_request;
mod live_log;
mod mangohud;
mod mime_defaults;
mod mods;
mod native_arm64;
mod openxr_runtime;
mod paths;
pub mod playing;
mod prefix;
mod quadra_rosemary;
mod regions;
mod release_channel;
mod req_agent;
mod roblox;
mod roblox_settings;
mod runners;
pub use runners::SYSTEM_RUNNER;
mod server_history;
mod server_location;
mod studio_mcp;
mod telemetry;
mod tetra;
pub mod themes;
mod updater;
mod vr_access;
mod web_window;

use crate::i18n::tr;
pub use account::sign_out;
pub use appimage_runners::appimage_name;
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
pub use kernel_module_access::missing as missing_kernel_module_access;
pub use launch::launch_wrapper_problem;
pub use launch_request::{LaunchRequest, StudioTarget};
pub use mangohud::is_installed as mangohud_is_installed;
pub use mods::{disabled_units as disabled_mods, enable_unit as enable_mod, folder as mods_folder};
pub use paths::logs_directory;
pub use prefix::location_of as prefix_location;
pub use quadra_rosemary::{
    installed_version as installed_quadra_rosemary_version,
    load_releases as load_rosemary_releases, pinned_runner_name, runner_for_version,
};
pub use roblox_settings::{change as change_roblox_setting, refresh as reload_roblox_settings};
pub use runners::label as runner_label;
pub use server_history::forget_all as forget_server_history;
pub use studio_mcp::{
    COMMAND_LINE_OPTION as STUDIO_MCP_OPTION, client_configuration as studio_mcp_configuration,
    command_line as studio_mcp_command_line,
};
pub use tetra::is_installed as tetra_is_installed;
pub use updater::{can_update_itself, check as check_for_updates, install as install_update};
pub use vr_access::missing as missing_vr_access;
pub use web_window::is_installed as web_window_is_installed;

pub const ROVALRA_IS_ENABLED: bool = true;

use crate::state::{
    AppState, Client, FpsLimit, Interface, NextGame, PreferredPackage, QUADRA_PREFIX,
    QUADRA_RUNNER, ROBLOX_FRAME_RATE, Regions, RobloxSettings, Runtime, SAME_RUNNER_AS_PLAYER,
    Session, SettingValue,
};
use crate::utils::{is_executable_file, is_running_in_flatpak};
use anyhow::{Context, ensure};
use background::{Progress, run_quietly, run_task};
use destination::Destination;
use gtk::glib;
use roblox::Build;
use runners::Runner;
use std::convert::Infallible;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};

const PROPERTIES_THAT_DECIDE_SELECTED_RUNNER: [&str; 2] = ["runner", "custom-runner-path"];

pub fn initialize(state: &AppState) {
    fonts::load(state);
    themes::load(state);
    desktop_colors::initialize(state);
    start_services(state);
    game_art::initialize(state);
}

pub fn initialize_for_terminal(state: &AppState) {
    start_services(state);
    list_gpus(state);
    state.connect_properties_notify(&["start-problem"], |state| {
        if let Some(problem) = state.start_problem() {
            state.report_error(&problem.failure.explanation());
        }
    });
}

fn start_services(state: &AppState) {
    state.connect_properties_notify(
        &PROPERTIES_THAT_DECIDE_SELECTED_RUNNER,
        refresh_selected_runner_status,
    );
    state.connect_properties_notify(&["prefix"], |state| {
        state.set_newer_darwin_base("");
        refresh_darwin_base(state);
        look_for_newer_darwin_base(state);
        account::refresh(state);
        roblox_settings::refresh(state);
    });
    state.connect_properties_notify(&["runtime", "android-store"], refresh);
    updater::initialize(state);
    quadra_rosemary::look_for_update(state);
    fast_flag_allowlist::initialize();
    fast_flags::initialize(state);
    discord_presence::initialize(state);
    playing::initialize(state);
    state.connect_properties_notify(&["busy"], |state| {
        if !state.busy() && state.starting_player() {
            state.set_starting_player(false);
        }
    });
    state.connect_properties_notify(&["newer-quadra-rosemary"], |state| {
        state.set_available_runners(runners::offered(state));
    });
    server_history::initialize(state);
    server_location::initialize(state);
    refresh(state);
    refresh_desktop_entries(state);
    if state.first_launch() {
        prefer_an_installed_runner(state);
    }
}

pub fn refresh(state: &AppState) {
    quadra_rosemary::refresh_versions(state);
    state.set_available_runners(runners::offered(state));
    refresh_available_prefixes(state);
    refresh_darwin_base(state);
    quadra_rosemary::forget_installed_update(state);
    refresh_selected_runner_status(state);

    let roblox_version = installed_roblox_version(state);
    state.set_roblox_installed(roblox_version.is_some());
    state.set_roblox_version(roblox_version.unwrap_or_default());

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

fn installed_roblox_version(state: &AppState) -> Option<String> {
    match state.runtime() {
        Runtime::Rosemary => {
            roblox::installed_release(Client::Player).map(|release| release.version)
        }
        Runtime::Tetra => {
            tetra::roblox::installed(state.android_store()).map(|roblox| roblox.version)
        }
    }
}

fn refresh_available_prefixes(state: &AppState) {
    let available_prefixes = prefix::available();
    let selected_prefix_is_gone = !available_prefixes.contains(&state.prefix());
    if state.available_prefixes() != available_prefixes {
        state.set_available_prefixes(available_prefixes);
    }
    if selected_prefix_is_gone {
        state.set_prefix(QUADRA_PREFIX);
    }
}

fn refresh_darwin_base(state: &AppState) {
    state.set_darwin_base_installed(
        prefix::location_of(&state.prefix())
            .is_some_and(|prefix_directory| prefix::has_darwin_base(&prefix_directory)),
    );
}

fn look_for_newer_darwin_base(state: &AppState) {
    let runner = selected_runner(state).filter(Runner::is_installed);
    let (Some(runner), Some(prefix_directory)) = (runner, updatable_prefix(state)) else {
        state.set_newer_darwin_base("");
        return;
    };

    let state = state.clone();
    let checked_prefix = state.prefix();
    run_quietly(
        move || prefix::newer_darwin_base(&runner.executable, &prefix_directory),
        move |newer_release| match newer_release {
            _ if state.prefix() != checked_prefix => {}
            Ok(newer_release) => state.set_newer_darwin_base(newer_release.unwrap_or_default()),
            Err(error) => eprintln!("Couldn't check for a newer Darwin base: {error:#}"),
        },
    );
}

fn updatable_prefix(state: &AppState) -> Option<PathBuf> {
    prefix::directory_for(&state.prefix()).filter(|_| state.darwin_base_installed())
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
    install_all(state, vec![client]);
}

pub fn install_all(state: &AppState, clients: Vec<Client>) {
    let (for_tetra, clients): (Vec<Client>, Vec<Client>) = clients
        .into_iter()
        .partition(|&client| state.runtime_of(client) == Runtime::Tetra);
    let android_store = (!for_tetra.is_empty()).then(|| state.android_store());
    let uses_rosemary = !clients.is_empty();
    let runner = selected_runner(state).filter(|_| uses_rosemary);
    let should_install_quadra_rosemary = runner
        .as_ref()
        .is_some_and(|runner| runner.is_quadra() && !runner.is_installed());
    let installed_rosemary = runner
        .filter(Runner::is_installed)
        .map(|runner| runner.executable);
    let prefix_without_darwin_base =
        prefix::directory_for(&state.prefix()).filter(|_| !state.darwin_base_installed());
    let missing_clients: Vec<Client> = clients
        .into_iter()
        .filter(|&client| !state.is_installed(client))
        .collect();
    let package = state.rosemary_package();

    run_task(
        state,
        move |progress| {
            let rosemary = if should_install_quadra_rosemary {
                quadra_rosemary::install_latest(package, progress)?;
                Some(quadra_rosemary::executable())
            } else {
                installed_rosemary
            };

            if let (Some(rosemary), Some(prefix_directory)) =
                (&rosemary, prefix_without_darwin_base)
            {
                progress.step(tr!("Setting up the prefix"));
                prefix::install_darwin_base(rosemary, &prefix_directory)?;
            }

            if let Some(android_store) = android_store {
                tetra::install_or_update(progress)?;
                tetra::roblox::install_or_update(android_store, progress)?;
            }

            for client in missing_clients {
                progress.step(tr!(
                    "Finding the latest {name} version",
                    name = client.name()
                ));
                let latest = roblox::latest_release(client)?;
                let build = Build::best_with(rosemary.as_deref());
                roblox::install(client, &latest, build, progress)?;
            }

            Ok(())
        },
        |state, ()| refresh(state),
    );
}

pub fn install_rosemary(state: &AppState) {
    let package = state.rosemary_package();
    run_task(
        state,
        move |progress| quadra_rosemary::install_latest(package, progress),
        |state, ()| {
            refresh(state);
            state.set_runner(QUADRA_RUNNER);
            quadra_rosemary::look_for_update(state);
        },
    );
}

pub fn install_rosemary_version(state: &AppState, version: &str) {
    if state.running() {
        state.report_error(tr!("Close Roblox before installing a Rosemary version."));
        return;
    }
    let Some(release) = quadra_rosemary::release_of(version) else {
        return;
    };
    let package = state.rosemary_package();
    run_task(
        state,
        move |progress| quadra_rosemary::install(&release, package, progress),
        |state, ()| {
            refresh(state);
            quadra_rosemary::look_for_update(state);
        },
    );
}

pub fn use_rosemary_version(state: &AppState, version: &str) {
    state.set_runner(runner_for_version(state, version));
}

pub fn remove_rosemary_version(state: &AppState, version: &str) {
    if state.running() {
        state.report_error(tr!("Close Roblox before removing a Rosemary version."));
        return;
    }
    let removed_version = version.to_owned();
    let runner_of_version = pinned_runner_name(version);
    run_task(
        state,
        move |progress| {
            progress.step(tr!(
                "Removing Rosemary {removed_version}",
                removed_version = removed_version
            ));
            quadra_rosemary::remove(&removed_version)
        },
        move |state, ()| {
            stop_selecting_runner(state, &runner_of_version);
            refresh(state);
            quadra_rosemary::look_for_update(state);
        },
    );
}

fn stop_selecting_runner(state: &AppState, runner: &str) {
    if state.runner() == runner {
        state.set_runner(QUADRA_RUNNER);
    }
    if state.studio_runner() == runner {
        state.set_studio_runner(SAME_RUNNER_AS_PLAYER);
    }
}

enum RunnerUpkeep {
    UpdateBeforeLaunch {
        superseded_rosemary: Option<String>,
        prefix_to_update: Option<PathBuf>,
    },
    InUseByAnotherClient,
}

fn runner_upkeep(state: &AppState) -> RunnerUpkeep {
    if state.running() {
        RunnerUpkeep::InUseByAnotherClient
    } else {
        RunnerUpkeep::UpdateBeforeLaunch {
            superseded_rosemary: quadra_rosemary::version_superseded_by_update(state),
            prefix_to_update: updatable_prefix(state),
        }
    }
}

fn prepare_runner(
    runner: Runner,
    package: PreferredPackage,
    upkeep: &RunnerUpkeep,
    progress: &Progress,
) -> anyhow::Result<Runner> {
    if runner.is_quadra() && !runner.is_installed() {
        quadra_rosemary::install_latest(package, progress)?;
    }
    let RunnerUpkeep::UpdateBeforeLaunch {
        superseded_rosemary,
        prefix_to_update,
    } = upkeep
    else {
        return Ok(runner.with_current_executable());
    };
    update_quadra_rosemary_before_launch(
        &runner,
        package,
        superseded_rosemary.as_deref(),
        progress,
    );
    let runner = runner.with_current_executable();
    update_darwin_base_before_launch(&runner.executable, prefix_to_update.as_deref(), progress);
    Ok(runner)
}

fn update_quadra_rosemary_before_launch(
    runner: &Runner,
    package: PreferredPackage,
    superseded_version: Option<&str>,
    progress: &Progress,
) {
    let Some(release) = runner
        .is_quadra()
        .then(quadra_rosemary::available_update)
        .flatten()
    else {
        return;
    };
    if let Err(error) = quadra_rosemary::update(&release, package, superseded_version, progress) {
        eprintln!("Couldn't update Rosemary, launching with the current one: {error:#}");
    }
}

pub fn install_darwin_base(state: &AppState) {
    run_prefix_task(
        state,
        tr!("Installing the Darwin base"),
        prefix::install_darwin_base,
    );
}

pub fn repair_prefix(state: &AppState) {
    run_prefix_task(state, tr!("Repairing the prefix"), prefix::repair);
}

pub fn update_quadra_rosemary(state: &AppState) {
    if state.busy() || state.running() {
        return;
    }
    let Some(release) = quadra_rosemary::available_update() else {
        return;
    };
    let superseded_version = quadra_rosemary::version_superseded_by_update(state);
    let package = state.rosemary_package();

    run_task(
        state,
        move |progress| {
            quadra_rosemary::update(&release, package, superseded_version.as_deref(), progress)
        },
        |state, ()| refresh(state),
    );
}

pub fn update_darwin_base(state: &AppState) {
    run_prefix_task(
        state,
        tr!("Updating the Darwin base"),
        prefix::update_darwin_base,
    );
}

pub fn prefix_can_be_removed(prefix_name: &str) -> bool {
    prefix::named_directory(prefix_name).is_some()
}

pub fn create_prefix(state: &AppState, typed_name: &str) -> anyhow::Result<()> {
    let name = prefix::new_name(typed_name, &state.available_prefixes())?;
    let directory = prefix::named_directory(&name).context(tr!("That name is already taken."))?;
    ensure!(
        !state.busy(),
        tr!("Quadra is busy, try again when it is idle.")
    );
    let runner = installed_runner(state)?;

    run_task(
        state,
        move |progress| {
            progress.step(tr!("Creating the prefix {name}", name = name));
            prefix::install_darwin_base(&runner.executable, &directory)?;
            Ok(name)
        },
        |state, name| {
            refresh(state);
            state.set_prefix(name);
        },
    );
    Ok(())
}

pub fn remove_prefix(state: &AppState, name: &str) {
    let Some(directory) = prefix::named_directory(name) else {
        state.report_error(tr!("Only prefixes you created can be deleted."));
        return;
    };
    if state.running() {
        state.report_error(tr!("Close Roblox before deleting a prefix."));
        return;
    }
    let step = tr!("Deleting the prefix {name}", name = name);
    run_task(
        state,
        move |progress| {
            progress.step(step);
            prefix::remove(&directory)
        },
        |state, ()| refresh(state),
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
    if !state.is_running(client) {
        return false;
    }
    if let Err(error) = launch::hand_to_running_roblox(client, link) {
        state.report_error(&format!("{error:#}"));
    }
    true
}

pub fn play_game(state: &AppState, game: NextGame) {
    state.pick_game(game.place_id);
    playing::start_or_ask(state, game);
}

fn start_game(state: &AppState, game: NextGame) {
    let NextGame { place_id, job_id } = game;
    if let Some(job_id) = job_id {
        start_playing(state, Destination::Server { place_id, job_id });
        return;
    }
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
            progress.step(tr!("Collecting diagnostics"));
            diagnostics::collect(&summary, &directory)
        },
        when_finished,
    );
}

pub fn collect_diagnostics(directory: &Path) -> anyhow::Result<std::path::PathBuf> {
    let state = AppState::load();
    diagnostics::collect(&diagnostics::quadra_summary(&state), directory)
}

fn start_playing(state: &AppState, destination: Destination) {
    if state.busy() || state.is_running(Client::Player) {
        return;
    }
    match state.runtime() {
        Runtime::Rosemary => start_playing_with_rosemary(state, destination),
        Runtime::Tetra => start_playing_with_tetra(state, &destination),
    }
}

fn start_playing_with_tetra(state: &AppState, destination: &Destination) {
    let place_id = match tetra::joining::place_to_join(destination) {
        Ok(place_id) => place_id,
        Err(error) => return state.report_error(&error.to_string()),
    };
    let android_store = state.android_store();
    prepare_then_start(
        state,
        place_id,
        move |progress| {
            tetra::install_or_update(progress)?;
            tetra::roblox::install_or_update(android_store, progress)
        },
        move |state, roblox| launch::start_android_roblox(state, &roblox, place_id),
    );
}

fn start_playing_with_rosemary(state: &AppState, destination: Destination) {
    let Some(runner) = selected_runner(state) else {
        state.report_error(tr!(
            "The selected runner can't be found. Choose another one in Settings."
        ));
        return;
    };
    let mod_settings = mods::ModSettings::of(state);
    let runner_upkeep = runner_upkeep(state);
    let package = state.rosemary_package();
    prepare_then_start(
        state,
        destination.place_id(),
        move |progress| {
            let runner = prepare_runner(runner, package, &runner_upkeep, progress)?;
            let build = Build::best_with(Some(&runner.executable));
            roblox::install_or_update(Client::Player, build, progress)?;
            progress.step(tr!("Applying mods"));
            mods::prepare(&mod_settings)?;
            Ok((destination.resolve(progress), runner))
        },
        |state, (launch, runner)| {
            if let Some(picked_server) = launch.picked_server {
                server_history::expect_join_to(picked_server);
            }
            launch::start_roblox(state, &runner, launch.uri.as_deref())
        },
    );
}

fn prepare_then_start<T: Send + 'static>(
    state: &AppState,
    place_id: Option<u64>,
    prepare: impl FnOnce(&Progress) -> anyhow::Result<T> + Send + 'static,
    start: impl FnOnce(&AppState, T) -> anyhow::Result<()> + 'static,
) {
    playing::start_began(state, place_id);
    run_task(
        state,
        move |progress| Ok(prepare(progress)),
        move |state, prepared: anyhow::Result<T>| {
            let was_cancelled = !state.starting_player();
            let prepared = match prepared {
                _ if was_cancelled => return,
                Ok(prepared) => prepared,
                Err(error) => return playing::start_failed(state, &error),
            };
            refresh(state);
            if let Err(error) = start(state, prepared) {
                playing::start_failed(state, &error);
            }
        },
    );
}

pub fn open_studio(state: &AppState, target: StudioTarget) {
    if state.busy() || state.is_running(Client::Studio) {
        return;
    }
    let Some(runner) = studio_runner(state) else {
        state.report_error(tr!(
            "The runner chosen for Studio can't be found. Choose another one in Settings."
        ));
        return;
    };
    let runner_upkeep = runner_upkeep(state);
    let package = state.rosemary_package();

    run_task(
        state,
        move |progress| {
            let runner = prepare_runner(runner, package, &runner_upkeep, progress)?;
            let build = Build::best_with(Some(&runner.executable));
            roblox::install_or_update(Client::Studio, build, progress)?;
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

pub fn import_theme(state: &AppState, file: &Path) -> Option<String> {
    themes::import(state, file)
        .inspect_err(|error| {
            state.report_error(&tr!(
                "Couldn't import the theme: {error}",
                error = format!("{error:#}")
            ));
        })
        .ok()
}

pub fn save_theme(state: &AppState, name: &str) -> Option<String> {
    themes::save(state, name)
        .inspect_err(|error| {
            state.report_error(&tr!(
                "Couldn't save the theme: {error}",
                error = format!("{error:#}")
            ));
        })
        .ok()
}

pub fn become_studio_mcp_server(state: &AppState) -> anyhow::Result<Infallible> {
    ensure!(
        roblox::studio_mcp_server().is_file(),
        tr!(
            "Roblox Studio isn't installed, or is too old to have an MCP server. Open it in Quadra to install or update it."
        )
    );
    let runner = studio_runner(state)
        .filter(Runner::is_installed)
        .context(tr!(
            "The runner chosen for Studio can't be found. Choose another one in Settings."
        ))?;
    let error = launch::studio_mcp_command(state, &runner.executable).exec();
    Err(error).with_context(|| {
        tr!(
            "Couldn't start {rosemary}",
            rosemary = runner.executable.display()
        )
    })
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

pub fn stop(state: &AppState, client: Client) {
    if matches!(state.session(client), Session::Opening | Session::Open) {
        state.set_session(client, Session::Stopping);
        launch::stop_roblox(state, client);
    }
}

pub fn sign_out_of_meta(state: &AppState) {
    if let Err(error) = tetra::sign_out_of_meta() {
        state.report_error(&format!("{error:#}"));
    }
    account::refresh(state);
}

pub fn open_tetras_own_settings(state: &AppState) {
    match tetra::own_launcher().spawn() {
        Ok(mut launcher) => {
            std::thread::spawn(move || launcher.wait());
        }
        Err(error) => state.report_error(&tr!("Couldn't open Tetra: {error}", error = error)),
    }
}

pub fn set_fps_limit(state: &AppState, runtime: Runtime, limit: FpsLimit) {
    let (Some(frame_rate), Some(refresh_rate)) = (limit.roblox_frame_rate(), limit.refresh_rate())
    else {
        return;
    };
    let rosemary_keeps_its_own_limit = !state.fps_limit_can_be_changed(Runtime::Rosemary)
        || state.fps_limit(Runtime::Rosemary) == FpsLimit::Different;
    if runtime == Runtime::Tetra && rosemary_keeps_its_own_limit {
        state.set_refresh_rate(refresh_rate);
        return;
    }
    if state.roblox_settings() == RobloxSettings::NotCreated {
        state.set_refresh_rate(refresh_rate);
        state.set_roblox_awaits_fps_limit(limit != FpsLimit::Default);
        return;
    }
    change_roblox_setting(state, ROBLOX_FRAME_RATE, SettingValue::Integer(frame_rate));
    if state.roblox_frame_rate() == Some(frame_rate) {
        state.set_refresh_rate(refresh_rate);
    }
}

pub fn use_custom_runner(state: &AppState, executable: &Path) {
    if appimage_runners::is_appimage(executable) {
        use_appimage_runner(state, executable);
        return;
    }
    if !is_executable_file(executable) {
        state.report_error(&tr!(
            "{executable} isn't an executable file, so it can't be used as a runner.",
            executable = executable.display()
        ));
        return;
    }

    state.set_custom_runner_path(executable.display().to_string());
    refresh(state);
    state.set_runner(runners::custom_runner_name(executable));
}

fn use_appimage_runner(state: &AppState, appimage: &Path) {
    if state.running() {
        state.report_error(tr!("Close Roblox before adding an AppImage."));
        return;
    }
    if state.busy() {
        state.report_error(tr!("Quadra is busy, try again when it is idle."));
        return;
    }
    let appimage = appimage.to_owned();
    run_task(
        state,
        move |progress| appimage_runners::install(&appimage, progress),
        |state, runner| {
            refresh(state);
            state.set_runner(runner);
        },
    );
}

pub fn remove_appimage_runner(state: &AppState, runner: &str) {
    if state.running() {
        state.report_error(tr!("Close Roblox before removing an AppImage."));
        return;
    }
    let runner = runner.to_owned();
    let removed_runner = runner.clone();
    run_task(
        state,
        move |progress| {
            progress.step(tr!(
                "Removing {removed_runner}",
                removed_runner = removed_runner
            ));
            appimage_runners::remove(&removed_runner)
        },
        move |state, ()| {
            stop_selecting_runner(state, &runner);
            refresh(state);
        },
    );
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

fn installed_runner(state: &AppState) -> anyhow::Result<Runner> {
    selected_runner(state)
        .filter(Runner::is_installed)
        .context(tr!(
            "The selected runner isn't installed. Install it first."
        ))
}

fn run_prefix_task(
    state: &AppState,
    description: &'static str,
    action: fn(&Path, &Path) -> anyhow::Result<()>,
) {
    if state.busy() {
        return;
    }
    let Some(prefix_directory) = prefix::location_of(&state.prefix()) else {
        return;
    };
    let runner = match installed_runner(state) {
        Ok(runner) => runner,
        Err(problem) => {
            state.report_error(&problem.to_string());
            return;
        }
    };

    run_task(
        state,
        move |progress| {
            progress.step(description);
            action(&runner.executable, &prefix_directory)
        },
        |state, ()| refresh(state),
    );
}
