use super::launch_request::StudioTarget;
use super::runners::Runner;
use super::tetra::roblox::AndroidRoblox;
use super::web_window::{RunningWebWindow, WebWindow};
use super::{
    account, cpu_limit, fast_flags, gpus, live_log, mods, openxr_runtime, paths, playing, prefix,
    release_channel, roblox, telemetry, tetra,
};
use crate::i18n::tr;
use crate::state::TETRA_SUPPORTS_VR;
use crate::state::{
    AppState, Client, CommandKey, EnvironmentVariables, PresentationMode, Renderer, RobloxEdition,
    Session, SwapInterval, TitleBar, USE_MONITOR_REFRESH_RATE, VirtualDesktop,
};
use crate::utils::{find_in_path, is_executable_file, x11_is_available};
use anyhow::Context;
use gtk::glib;
use nix::sys::prctl::set_pdeathsig;
use nix::sys::signal::{Signal, killpg, raise};
use nix::unistd::{Pid, getppid};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const FORCE_STOP_DELAY: Duration = Duration::from_secs(10);
const PROTOCOL_STRING_ARGUMENT: &str = "-protocolString";
const VULKAN_DRIVERS_VARIABLE: &str = "VK_DRIVER_FILES";
const GIO_MODULES_VARIABLE: &str = "GIO_EXTRA_MODULES";
const MANGOHUD_VARIABLE: &str = "MANGOHUD";
const VIRTUAL_DESKTOP_VARIABLE: &str = "ROSEMARY_DESKTOP";
const VIDEO_DRIVER_VARIABLE: &str = "SDL_VIDEO_DRIVER";
const TETRA_COOKIES_VARIABLE: &str = "TETRA_COOKIES_FILE";
const LOWEST_TETRA_FRAME_RATE: u32 = 15;
const PREFIX_SERVER_VARIABLE: &str = "ROSEMARY_SERVER";

struct RunningRoblox {
    process_group: i32,
    rosemary: Option<UsedRosemary>,
}

#[derive(PartialEq, Eq)]
struct UsedRosemary {
    executable: PathBuf,
    prefix_directory: Option<PathBuf>,
}

impl UsedRosemary {
    fn of(state: &AppState, runner: &Runner) -> Self {
        Self {
            executable: runner.executable.clone(),
            prefix_directory: prefix::directory_for(&state.prefix()),
        }
    }
}

thread_local! {
    static RUNNING_ROBLOX: RefCell<HashMap<Client, RunningRoblox>> = RefCell::default();
}

pub fn start_roblox(
    state: &AppState,
    runner: &Runner,
    launch_uri: Option<&str>,
) -> anyhow::Result<()> {
    fast_flags::write_client_settings(&state.fast_flags())?;
    if let Some(prefix_directory) = prefix::directory_for(&state.prefix()) {
        release_channel::keep_player_on_production(&prefix_directory);
    }

    let mut command = rosemary_command(state, Client::Player, &runner.executable)?;
    command.arg(roblox::app_path(Client::Player));
    if let Some(launch_uri) = launch_uri {
        command.args([PROTOCOL_STRING_ARGUMENT, launch_uri]);
    }
    command.envs(rosemary_environment(state, Client::Player));
    let web_window = state
        .web_window()
        .then(|| WebWindow::for_prefix(prefix::directory_for(&state.prefix()).as_deref()))
        .flatten();

    let rosemary = UsedRosemary::of(state, runner);
    run(state, Client::Player, Some(rosemary), command, web_window)
}

pub fn start_studio(
    state: &AppState,
    runner: &Runner,
    target: &StudioTarget,
) -> anyhow::Result<()> {
    fast_flags::write_studio_client_settings(&state.studio_fast_flags())?;
    let mut command = rosemary_command(state, Client::Studio, &runner.executable)?;
    command
        .arg(roblox::app_path(Client::Studio))
        .args(studio_arguments(state, target))
        .envs(rosemary_environment(state, Client::Studio));

    let rosemary = UsedRosemary::of(state, runner);
    run(state, Client::Studio, Some(rosemary), command, None)
}

pub fn start_android_roblox(
    state: &AppState,
    roblox: &AndroidRoblox,
    place_id: Option<u64>,
) -> anyhow::Result<()> {
    let wrapper = launch_wrapper_for(state, Client::Player);
    let mut command = wrapped_command(&wrapper, &tetra::executable())?;
    command
        .arg("run")
        .arg(&roblox.library)
        .args(tetra_options(state, place_id))
        .env(TETRA_COOKIES_VARIABLE, account::file_used_by_tetra(state))
        .envs(tetra_environment(state));
    tetra::never_update_itself(&mut command);

    run(state, Client::Player, None, command, None)
}

fn tetra_options(state: &AppState, place_id: Option<u64>) -> Vec<String> {
    let mut options = Vec::new();
    if state.refresh_rate() != USE_MONITOR_REFRESH_RATE {
        let frame_rate = state.refresh_rate().max(LOWEST_TETRA_FRAME_RATE);
        options.extend(["--fps".to_owned(), frame_rate.to_string()]);
    }
    if state.tetra_vr() && TETRA_SUPPORTS_VR {
        options.push("--vr".to_owned());
    }
    if let Some(place_id) = place_id {
        options.extend(["--place".to_owned(), place_id.to_string()]);
    }
    options
}

fn tetra_environment(state: &AppState) -> Vec<(String, String)> {
    let mut environment = gpu_environment(&state.gpu());
    if state.mangohud() {
        environment.push((MANGOHUD_VARIABLE, "1".to_owned()));
    }
    if state.roblox_edition() == RobloxEdition::Vr
        && let Some(manifest) = openxr_runtime::manifest_reachable_from_flatpak()
    {
        environment.push((
            openxr_runtime::MANIFEST_VARIABLE,
            manifest.display().to_string(),
        ));
    }
    with_users_variables(environment, &state.environment_variables())
}

pub fn studio_mcp_command(state: &AppState, rosemary: &Path) -> Command {
    let mut command = Command::new(rosemary);
    command
        .arg(roblox::studio_mcp_server())
        .env_remove(GIO_MODULES_VARIABLE)
        .envs(rosemary_environment(state, Client::Studio))
        .env(PREFIX_SERVER_VARIABLE, "off");
    command
}

fn run(
    state: &AppState,
    client: Client,
    rosemary: Option<UsedRosemary>,
    mut command: Command,
    web_window: Option<WebWindow>,
) -> anyhow::Result<()> {
    fs::create_dir_all(paths::logs_directory())?;
    let log_path = paths::log_file(client);
    let mut log = File::create(&log_path)?;
    let log_reader = File::open(&log_path)?;
    let web_window =
        web_window.and_then(|web_window| start_web_window(web_window, &mut command, &mut log));

    command
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .process_group(0);
    cpu_limit::limit(&mut command, state.option_used_by(client, "cpu-core-limit"));
    end_when_quadra_ends(&mut command);
    let started_at = Instant::now();

    let mut child = command.spawn().with_context(|| {
        tr!(
            "Couldn't start {get_program}",
            get_program = command.get_program().display()
        )
    })?;
    let rosemary_is_used = rosemary.is_some();
    RUNNING_ROBLOX.with_borrow_mut(|running_roblox| {
        running_roblox.insert(
            client,
            RunningRoblox {
                process_group: child.id() as i32,
                rosemary,
            },
        )
    });
    let uses_mods = client == Client::Player && rosemary_is_used;
    state.set_session(client, Session::Opening);

    let roblox_exited = Arc::new(AtomicBool::new(false));
    live_log::follow(state, client, log_reader, roblox_exited.clone());

    let (exit_sender, exit_receiver) = async_channel::bounded(1);
    std::thread::spawn(move || {
        let exited_cleanly = child.wait().is_ok_and(|status| status.success());
        drop(web_window);
        roblox_exited.store(true, Ordering::Release);
        let _ = exit_sender.send_blocking(exited_cleanly);
    });

    let state = state.clone();
    glib::spawn_future_local(async move {
        let exited_cleanly = exit_receiver.recv().await.unwrap_or(true);
        RUNNING_ROBLOX.with_borrow_mut(|running_roblox| running_roblox.remove(&client));
        let crashed = !exited_cleanly && state.session(client) != Session::Stopping;
        if client == Client::Player {
            state.set_playtime_seconds(state.playtime_seconds() + started_at.elapsed().as_secs());
            if uses_mods {
                report_mods_set_aside(&state, crashed);
            }
            if crashed {
                playing::crashed(&state);
            }
        }
        state.set_session(client, Session::Closed);
        super::refresh(&state);
    });

    Ok(())
}

fn start_web_window(
    web_window: WebWindow,
    roblox: &mut Command,
    log: &mut File,
) -> Option<RunningWebWindow> {
    let mut command = web_window.command();
    let started = log.try_clone().and_then(|output| {
        command
            .stdin(Stdio::null())
            .stdout(output.try_clone()?)
            .stderr(output);
        end_when_quadra_ends(&mut command);
        command.spawn()
    });
    match started {
        Ok(process) => {
            let (name, value) = web_window.rosemary_environment();
            roblox.env(name, value);
            Some(web_window.running(process))
        }
        Err(error) => {
            let _ = writeln!(
                log,
                "Quadra couldn't start the web page window, so pages stay in Roblox: {error}"
            );
            None
        }
    }
}

fn report_mods_set_aside(state: &AppState, crashed: bool) {
    let set_aside = mods::finish_session(crashed);
    if !set_aside.is_empty() {
        state.report_error(&tr!("Roblox crashed soon after starting with new mods, so Quadra set them aside: {value}. You can turn them back on in Settings.", value = set_aside.join(", ")));
    }
}

pub fn hand_to_running_roblox(client: Client, link: &str) -> anyhow::Result<()> {
    RUNNING_ROBLOX.with_borrow(|running_roblox| {
        let running_roblox = running_roblox
            .get(&client)
            .with_context(|| tr!("{name} isn't running.", name = client.name()))?;
        let rosemary = running_roblox.rosemary.as_ref().context(tr!(
            "Tetra can't take a sign-in from the browser. Sign in inside Roblox instead."
        ))?;
        let mut handover = second_launch(rosemary, &roblox::app_path(client), link);
        let mut handover = handover
            .spawn()
            .context(tr!("Couldn't pass the sign-in to Roblox"))?;
        std::thread::spawn(move || handover.wait());
        Ok(())
    })
}

fn second_launch(rosemary: &UsedRosemary, app: &Path, link: &str) -> Command {
    let mut command = Command::new(&rosemary.executable);
    command
        .arg(app)
        .arg(link)
        .env_remove(GIO_MODULES_VARIABLE)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(prefix_directory) = &rosemary.prefix_directory {
        command.env("ROSEMARY_PREFIX", prefix_directory);
    }
    command
}

pub fn stop_roblox(state: &AppState, client: Client) {
    RUNNING_ROBLOX.with_borrow(|running_roblox| {
        let Some(stopped_roblox) = running_roblox.get(&client) else {
            return;
        };

        let process_group = stopped_roblox.process_group;
        signal_process_group(process_group, Signal::SIGTERM);
        glib::timeout_add_local_once(FORCE_STOP_DELAY, move || {
            if is_still_running(client, process_group) {
                signal_process_group(process_group, Signal::SIGKILL);
            }
        });

        let Some(rosemary) = &stopped_roblox.rosemary else {
            return;
        };
        let another_client_keeps_using_the_prefix =
            running_roblox.iter().any(|(&other_client, other_roblox)| {
                other_client != client
                    && state.session(other_client) != Session::Stopping
                    && other_roblox
                        .rosemary
                        .as_ref()
                        .is_some_and(|other| other.prefix_directory == rosemary.prefix_directory)
            });
        if !another_client_keeps_using_the_prefix {
            stop_prefix_server(rosemary);
        }
    });
}

fn stop_prefix_server(rosemary: &UsedRosemary) {
    let mut stop_prefix_server = Command::new(&rosemary.executable);
    stop_prefix_server
        .args(["server", "--stop"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(prefix_directory) = &rosemary.prefix_directory {
        stop_prefix_server.env("ROSEMARY_PREFIX", prefix_directory);
    }
    if let Ok(mut stopping) = stop_prefix_server.spawn() {
        std::thread::spawn(move || stopping.wait());
    }
}

fn is_still_running(client: Client, process_group: i32) -> bool {
    RUNNING_ROBLOX.with_borrow(|running_roblox| {
        running_roblox
            .get(&client)
            .is_some_and(|running_roblox| running_roblox.process_group == process_group)
    })
}

fn signal_process_group(process_group: i32, signal: Signal) {
    let _ = killpg(Pid::from_raw(process_group), signal);
}

pub fn launch_wrapper_problem(wrapper: &str) -> Option<String> {
    match launch_wrapper_words(wrapper) {
        Err(error) => Some(error.to_string()),
        Ok(words) => {
            let program = words.first()?;
            let found = if program.contains('/') {
                is_executable_file(Path::new(program))
            } else {
                find_in_path(program).is_some()
            };
            (!found).then(|| {
                tr!(
                    "{program} isn't installed, or isn't in PATH.",
                    program = program
                )
            })
        }
    }
}

fn rosemary_command(state: &AppState, client: Client, rosemary: &Path) -> anyhow::Result<Command> {
    let mut command = wrapped_command(&launch_wrapper_for(state, client), rosemary)?;
    command.env_remove(GIO_MODULES_VARIABLE);
    Ok(command)
}

fn launch_wrapper_for(state: &AppState, client: Client) -> String {
    match client {
        Client::Player => state.launch_wrapper(),
        Client::Studio => state.studio_launch_wrapper(),
    }
}

fn wrapped_command(wrapper: &str, rosemary: &Path) -> anyhow::Result<Command> {
    let words = launch_wrapper_words(wrapper)?;
    let Some((program, arguments)) = words.split_first() else {
        return Ok(Command::new(rosemary));
    };
    let mut command = Command::new(program);
    command.args(arguments).arg(rosemary);
    Ok(command)
}

fn launch_wrapper_words(wrapper: &str) -> anyhow::Result<Vec<String>> {
    shlex::split(wrapper).context(tr!("The launch wrapper has a quote that's never closed."))
}

pub fn end_when_quadra_ends(command: &mut Command) {
    let quadra = Pid::from_raw(std::process::id() as i32);

    unsafe {
        command.pre_exec(move || {
            set_pdeathsig(Signal::SIGTERM)?;

            if getppid() != quadra {
                _ = raise(Signal::SIGTERM);
            }
            Ok(())
        });
    }
}

/// Zero asks Rosemary to detect it.
fn video_memory_value(megabytes: u32) -> Option<String> {
    (megabytes > 0).then(|| megabytes.to_string())
}

fn rosemary_environment(state: &AppState, client: Client) -> Vec<(String, String)> {
    let mut environment: Vec<(&str, String)> = Vec::new();

    if let Some(prefix_directory) = prefix::directory_for(&state.prefix()) {
        environment.push(("ROSEMARY_PREFIX", prefix_directory.display().to_string()));
        environment.push(("ROSEMARY_PREFIX_SETUP", "download".to_owned()));
    }

    if state.option_used_by::<Renderer>(client, "renderer") == Renderer::OpenGl {
        environment.push((VULKAN_DRIVERS_VARIABLE, "/dev/null".to_owned()));
        if let Some(swap_interval) =
            swap_interval_value(state.option_used_by(client, "opengl-swap-interval"))
        {
            environment.push(("ROSEMARY_SWAP_INTERVAL", swap_interval.to_owned()));
        }
    } else {
        if let Some(presentation_mode) =
            presentation_mode_value(state.option_used_by(client, "presentation-mode"))
        {
            environment.push((
                "ROSEMARY_METAL_PRESENTATION_MODE",
                presentation_mode.to_owned(),
            ));
        }
        if let Some(display_sync) = display_sync_value(state.option_used_by(client, "display-sync"))
        {
            environment.push(("ROSEMARY_METAL_DISPLAY_SYNC", display_sync.to_owned()));
        }
        environment.push((
            "ROSEMARY_METAL_MAP_MIX_TO_FMIX",
            switch_value(state.option_used_by(client, "fast-color-blending")).to_owned(),
        ));
        if let Some(desktop) =
            virtual_desktop_value(state.option_used_by(client, "virtual-desktop"))
        {
            environment.push((VIRTUAL_DESKTOP_VARIABLE, desktop.to_owned()));
        }
        environment.extend(gpu_environment(
            &state.option_used_by::<String>(client, "gpu"),
        ));
    }

    if let Some(driver) =
        video_driver_value(state.option_used_by(client, "use-x11"), x11_is_available())
    {
        environment.push((VIDEO_DRIVER_VARIABLE, driver.to_owned()));
    }

    if let Some(megabytes) = video_memory_value(state.option_used_by(client, "video-memory-mb")) {
        environment.push(("ROSEMARY_VIDEO_MEMORY_MB", megabytes));
    }

    if state.option_used_by(client, "mangohud") {
        environment.push((MANGOHUD_VARIABLE, "1".to_owned()));
    }

    let refresh_rate: u32 = state.option_used_by(client, "refresh-rate");
    if refresh_rate != USE_MONITOR_REFRESH_RATE {
        environment.push(("ROSEMARY_SCREEN_REFRESH_RATE", refresh_rate.to_string()));
    }

    if state.block_telemetry() {
        environment.push((telemetry::BLOCK_HOST_VARIABLE, telemetry::blocked_hosts()));
    }

    environment.push((
        "ROSEMARY_DECORATIONS",
        decorations_value(state.option_used_by(client, "title-bar")).to_owned(),
    ));
    if let Some(menu) = menu_value(state.option_used_by(client, "show-menu-bar")) {
        environment.push(("ROSEMARY_MENU", menu.to_owned()));
    }
    environment.push((
        "ROSEMARY_COMMAND_KEY",
        command_key_value(
            state.option_used_by(client, "command-key"),
            state.option_used_by(client, "ctrl-for-edit-shortcuts"),
        ),
    ));
    environment.push((
        "ROSEMARY_PLAIN_CTRL_CLICK",
        switch_value(state.option_used_by(client, "plain-ctrl-click")).to_owned(),
    ));
    if state.option_used_by(client, "web-compositing") {
        environment.push(("WEBKIT_FORCE_COMPOSITING_MODE", "1".to_owned()));
    }

    let users_variables = match client {
        Client::Player => state.environment_variables(),
        Client::Studio => state.studio_environment_variables(),
    };
    with_users_variables(environment, &users_variables)
}

fn gpu_environment(gpu: &str) -> Vec<(&'static str, String)> {
    let Some(device) = gpus::device_select_value(gpu) else {
        return Vec::new();
    };
    vec![
        ("MESA_VK_DEVICE_SELECT", device.to_owned()),
        ("MESA_VK_DEVICE_SELECT_FORCE_DEFAULT_DEVICE", "1".to_owned()),
    ]
}

fn with_users_variables(
    environment: Vec<(&str, String)>,
    users_variables: &EnvironmentVariables,
) -> Vec<(String, String)> {
    let users_variables = users_variables
        .enabled()
        .map(|variable| (variable.name.clone(), variable.value.clone()));
    environment
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .chain(users_variables)
        .collect()
}

fn studio_arguments(state: &AppState, target: &StudioTarget) -> Vec<OsString> {
    match target {
        StudioTarget::StartPage => Vec::new(),
        StudioTarget::Link(link) => vec![PROTOCOL_STRING_ARGUMENT.into(), link.into()],
        StudioTarget::PlaceFile(place_file) => vec![
            "-task".into(),
            "EditFile".into(),
            "-localPlaceFile".into(),
            prefix::path_seen_from_macos(
                prefix::directory_for(&state.prefix()).as_deref(),
                place_file,
            )
            .into(),
        ],
    }
}

/// Rosemary renders as fast as it can unless told to pace Roblox to the display.
fn display_sync_value(on: bool) -> Option<&'static str> {
    on.then_some("1")
}

fn switch_value(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

fn presentation_mode_value(mode: PresentationMode) -> Option<&'static str> {
    match mode {
        PresentationMode::Default => None,
        PresentationMode::Immediate => Some("immediate"),
        PresentationMode::Fifo => Some("fifo"),
        PresentationMode::FifoRelaxed => Some("fifo_relaxed"),
        PresentationMode::Mailbox => Some("mailbox"),
    }
}

fn virtual_desktop_value(desktop: VirtualDesktop) -> Option<&'static str> {
    match desktop {
        VirtualDesktop::Off => None,
        VirtualDesktop::FullScreen => Some("fullscreen"),
        VirtualDesktop::Hd => Some("1280x720"),
        VirtualDesktop::HdPlus => Some("1600x900"),
        VirtualDesktop::FullHd => Some("1920x1080"),
        VirtualDesktop::QuadHd => Some("2560x1440"),
    }
}

fn video_driver_value(use_x11: bool, x11_is_available: bool) -> Option<&'static str> {
    (use_x11 && x11_is_available).then_some("x11")
}

fn swap_interval_value(interval: SwapInterval) -> Option<&'static str> {
    match interval {
        SwapInterval::Default => None,
        SwapInterval::Immediate => Some("0"),
        SwapInterval::VSync => Some("1"),
        SwapInterval::AdaptiveVSync => Some("-1"),
    }
}

fn decorations_value(title_bar: TitleBar) -> &'static str {
    match title_bar {
        TitleBar::MacStyle => "client",
        TitleBar::System => "server",
    }
}

fn menu_value(show_menu_bar: bool) -> Option<&'static str> {
    (!show_menu_bar).then_some("none")
}

fn command_key_value(command_key: CommandKey, ctrl_for_edit_shortcuts: bool) -> String {
    let key = match command_key {
        CommandKey::Super => "super",
        CommandKey::Ctrl => "ctrl",
        CommandKey::Alt => "alt",
    };
    if ctrl_for_edit_shortcuts && command_key != CommandKey::Ctrl {
        format!("{key}+ctrl:edit")
    } else {
        key.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::EnvironmentVariable;

    #[test]
    fn only_a_hidden_menu_bar_sets_the_rosemary_menu() {
        assert_eq!(menu_value(true), None);
        assert_eq!(menu_value(false), Some("none"));
    }

    #[test]
    fn only_a_limited_frame_rate_sets_rosemary_display_sync() {
        assert_eq!(display_sync_value(false), None);
        assert_eq!(display_sync_value(true), Some("1"));
    }

    fn sent_to_rosemary(state: &AppState, name: &str) -> Option<String> {
        rosemary_environment(state, Client::Player)
            .into_iter()
            .rev()
            .find(|(sent_name, _)| sent_name == name)
            .map(|(_, value)| value)
    }

    #[test]
    fn metal_blends_colors_fast_unless_turned_off() {
        const FAST_MIX: &str = "ROSEMARY_METAL_MAP_MIX_TO_FMIX";
        let state: AppState = gtk::glib::Object::new();

        state.set_fast_color_blending(true);
        assert_eq!(sent_to_rosemary(&state, FAST_MIX).as_deref(), Some("1"));
        state.set_fast_color_blending(false);
        assert_eq!(sent_to_rosemary(&state, FAST_MIX).as_deref(), Some("0"));

        state.set_renderer(Renderer::OpenGl);
        assert_eq!(sent_to_rosemary(&state, FAST_MIX), None);
    }

    #[test]
    fn a_virtual_desktop_needs_the_vulkan_renderer() {
        let state: AppState = gtk::glib::Object::new();
        let sent = |state: &AppState| sent_to_rosemary(state, VIRTUAL_DESKTOP_VARIABLE);
        assert_eq!(sent(&state), None);

        state.set_virtual_desktop(VirtualDesktop::FullScreen);
        assert_eq!(sent(&state).as_deref(), Some("fullscreen"));
        state.set_virtual_desktop(VirtualDesktop::HdPlus);
        assert_eq!(sent(&state).as_deref(), Some("1600x900"));

        state.set_renderer(Renderer::OpenGl);
        assert_eq!(sent(&state), None);
    }

    #[test]
    fn x11_is_only_forced_when_chosen_and_available() {
        assert_eq!(video_driver_value(true, true), Some("x11"));
        assert_eq!(video_driver_value(true, false), None);
        assert_eq!(video_driver_value(false, true), None);
    }

    #[test]
    fn studio_starts_with_its_own_options_unless_they_are_shared() {
        let state: AppState = gtk::glib::Object::new();
        state.set_mangohud(true);
        state.set_studio_shares_input(true);
        state.set_studio_plain_ctrl_click(false);
        state.set_plain_ctrl_click(true);
        let sent_to_studio = |name: &str| {
            rosemary_environment(&state, Client::Studio)
                .into_iter()
                .find(|(sent_name, _)| sent_name == name)
                .map(|(_, value)| value)
        };
        assert_eq!(sent_to_studio("MANGOHUD"), None);
        assert_eq!(
            sent_to_studio("ROSEMARY_PLAIN_CTRL_CLICK").as_deref(),
            Some("1")
        );
        state.set_studio_shares_graphics(true);
        assert_eq!(sent_to_studio("MANGOHUD").as_deref(), Some("1"));
    }

    #[test]
    fn tetra_gets_the_game_and_the_limits_it_understands() {
        let state: AppState = gtk::glib::Object::new();
        assert!(tetra_options(&state, None).is_empty());

        state.set_refresh_rate(144);
        assert_eq!(
            tetra_options(&state, Some(1818)),
            ["--fps", "144", "--place", "1818"]
        );
        state.set_refresh_rate(5);
        assert_eq!(tetra_options(&state, None), ["--fps", "15"]);
    }

    #[test]
    fn tetra_gets_the_users_variables_and_nothing_meant_for_rosemary() {
        let state: AppState = gtk::glib::Object::new();
        state.set_mangohud(true);
        state.set_renderer(Renderer::OpenGl);
        state.set_environment_variables(EnvironmentVariables(vec![EnvironmentVariable {
            name: "MINE".to_owned(),
            value: "yes".to_owned(),
            enabled: true,
        }]));

        let sent = tetra_environment(&state);
        let names: Vec<&str> = sent.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["MANGOHUD", "MINE"]);
    }

    #[test]
    fn only_a_chosen_video_memory_is_sent_to_rosemary() {
        assert_eq!(video_memory_value(0), None);
        assert_eq!(video_memory_value(2048).as_deref(), Some("2048"));
    }

    #[test]
    fn a_link_for_running_roblox_launches_its_app_again_in_the_same_prefix() {
        let rosemary = UsedRosemary {
            executable: PathBuf::from("/rosemary"),
            prefix_directory: Some(PathBuf::from("/prefix")),
        };
        let command = second_launch(
            &rosemary,
            Path::new("/RobloxPlayer.app"),
            "roblox://single-sign-on/login",
        );

        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["/RobloxPlayer.app", "roblox://single-sign-on/login"]
        );
        assert!(command.get_envs().any(|(name, value)| {
            name == "ROSEMARY_PREFIX" && value == Some("/prefix".as_ref())
        }));
    }

    #[test]
    fn the_mcp_server_shares_studios_prefix_and_outlives_its_prefix_server() {
        let state: AppState = gtk::glib::Object::new();
        state.set_prefix("Testing");
        state.set_studio_launch_wrapper("gamescope -f --");

        let command = studio_mcp_command(&state, Path::new("/rosemary"));
        let sent = |name: &str| {
            command
                .get_envs()
                .find(|(sent_name, _)| *sent_name == name)
                .and_then(|(_, value)| value)
        };

        assert_eq!(command.get_program(), "/rosemary");
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            [roblox::studio_mcp_server()]
        );
        assert_eq!(
            sent("ROSEMARY_PREFIX"),
            Some(
                paths::named_prefixes_directory()
                    .join("Testing")
                    .as_os_str()
            )
        );
        assert_eq!(sent("ROSEMARY_SERVER"), Some("off".as_ref()));
    }

    #[test]
    fn splits_the_wrapper_like_a_shell() {
        assert_eq!(
            launch_wrapper_words("gamemoderun gamescope -f -W 1920 --").unwrap(),
            ["gamemoderun", "gamescope", "-f", "-W", "1920", "--"]
        );
        assert_eq!(
            launch_wrapper_words("\"/opt/my tools/run\" 'a b'").unwrap(),
            ["/opt/my tools/run", "a b"]
        );
        assert!(launch_wrapper_words("").unwrap().is_empty());
    }

    #[test]
    fn reports_an_unclosed_quote() {
        assert!(launch_wrapper_words("gamescope \"-f").is_err());
        assert!(launch_wrapper_problem("gamescope \"-f").is_some());
    }

    #[test]
    fn an_empty_wrapper_has_no_problem() {
        assert_eq!(launch_wrapper_problem(""), None);
        assert_eq!(launch_wrapper_problem("   "), None);
    }
}
