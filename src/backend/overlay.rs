use super::{background::run_quietly, paths, prefix};
use crate::state::AppState;
use crate::utils::{find_in_path, is_executable_file};
use anyhow::{Context, bail};
use std::cell::RefCell;
use std::fs::{self, OpenOptions};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const OVERLAY_EXECUTABLE: &str = "quadra-overlay";
const LOG_FILE: &str = "overlay.log";
const STOP_TIMEOUT: Duration = Duration::from_secs(1);

struct RunningOverlay {
    child: Child,
    executable: PathBuf,
}

thread_local! {
    static RUNNING_OVERLAY: RefCell<Option<RunningOverlay>> = const { RefCell::new(None) };
}

pub fn available() -> bool {
    executable().is_some()
}

pub fn start(state: &AppState) -> anyhow::Result<()> {
    if !state.overlay_enabled() {
        return Ok(());
    }
    open(state)
}

pub fn open(state: &AppState) -> anyhow::Result<()> {
    let executable =
        executable().context("Quadra couldn't find quadra-overlay next to Quadra or in PATH.")?;

    if running() {
        let state = state.clone();
        run_quietly(
            move || {
                let output = Command::new(executable)
                    .arg("--show")
                    .output()
                    .context("Quadra couldn't show the overlay.")?;
                if !output.status.success() {
                    bail!("{}", String::from_utf8_lossy(&output.stderr).trim());
                }
                Ok(())
            },
            move |result| {
                if let Err(error) = result {
                    state.report_error(&format!("Quadra couldn't show the overlay: {error:#}"));
                }
            },
        );
        return Ok(());
    }

    spawn(executable, state)
}

pub fn stop() {
    let Some(overlay) = RUNNING_OVERLAY.with_borrow_mut(Option::take) else {
        return;
    };
    let RunningOverlay {
        mut child,
        executable,
    } = overlay;
    if matches!(child.try_wait(), Ok(Some(_))) {
        return;
    }
    std::thread::spawn(move || {
        if let Ok(mut quitter) = Command::new(executable)
            .arg("--quit")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            std::thread::spawn(move || {
                let _ = quitter.wait();
            });
        }
        let stop_at = Instant::now() + STOP_TIMEOUT;
        while Instant::now() < stop_at {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = child.kill();
        let _ = child.wait();
    });
}

pub fn install_kwin_script(state: &AppState, on_success: impl FnOnce() + 'static) {
    let Some(executable) = executable() else {
        state.report_error("Quadra couldn't find quadra-overlay next to Quadra or in PATH.");
        return;
    };
    let state = state.clone();

    run_quietly(
        move || {
            let output = Command::new(executable)
                .arg("--install-kwin-script")
                .output()
                .context("Quadra couldn't start quadra-overlay.")?;
            if !output.status.success() {
                bail!("{}", String::from_utf8_lossy(&output.stderr).trim());
            }
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
        },
        move |result| match result {
            Ok(_) => on_success(),
            Err(error) => state.report_error(&format!(
                "Quadra couldn't install the overlay's KWin script: {error:#}"
            )),
        },
    );
}

fn executable() -> Option<PathBuf> {
    let next_to_quadra = std::env::current_exe().ok().and_then(|quadra| {
        quadra
            .parent()
            .map(|directory| directory.join(OVERLAY_EXECUTABLE))
    });
    next_to_quadra
        .filter(|candidate| is_executable_file(candidate))
        .or_else(|| find_in_path(OVERLAY_EXECUTABLE))
}

fn running() -> bool {
    RUNNING_OVERLAY.with_borrow_mut(|overlay| {
        overlay
            .as_mut()
            .is_some_and(|overlay| matches!(overlay.child.try_wait(), Ok(None)))
    })
}

fn spawn(executable: PathBuf, state: &AppState) -> anyhow::Result<()> {
    fs::create_dir_all(paths::logs_directory())?;
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(paths::logs_directory().join(LOG_FILE))?;
    let mut command = Command::new(&executable);
    command
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);

    if let Some(directory) = prefix::location_of(&state.prefix()) {
        command.env("QUADRA_OVERLAY_PREFIX", directory);
    }

    unsafe {
        command.pre_exec(|| {
            nix::sys::prctl::set_pdeathsig(nix::sys::signal::Signal::SIGTERM)?;
            Ok(())
        });
    }

    let overlay = command
        .spawn()
        .context("Quadra couldn't start the overlay.")?;
    RUNNING_OVERLAY.with_borrow_mut(|running| {
        *running = Some(RunningOverlay {
            child: overlay,
            executable,
        });
    });
    Ok(())
}
