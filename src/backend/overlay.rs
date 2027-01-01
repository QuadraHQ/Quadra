use super::{background::run_quietly, prefix};
use crate::state::AppState;

pub fn start(state: &AppState) -> anyhow::Result<()> {
    if !state.overlay_enabled() {
        return Ok(());
    }
    open(state)
}

pub fn open(state: &AppState) -> anyhow::Result<()> {
    set_prefix(state);
    quadra_overlay::open().map_err(anyhow::Error::msg)
}

pub fn edit(state: &AppState) -> anyhow::Result<()> {
    set_prefix(state);
    quadra_overlay::edit().map_err(anyhow::Error::msg)
}

pub fn stop() {
    quadra_overlay::stop();
}

pub fn install_kwin_script(state: &AppState, on_success: impl FnOnce() + 'static) {
    let state = state.clone();
    run_quietly(
        move || quadra_overlay::install_kwin_script().map_err(anyhow::Error::msg),
        move |result| match result {
            Ok(_) => on_success(),
            Err(error) => state.report_error(&format!(
                "Quadra couldn't install the overlay's KWin script: {error:#}"
            )),
        },
    );
}

fn set_prefix(state: &AppState) {
    quadra_overlay::set_prefix(prefix::location_of(&state.prefix()));
}
