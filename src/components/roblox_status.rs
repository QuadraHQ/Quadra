use crate::i18n::tr;
use crate::state::{AppState, Client, Session};

pub const PROPERTIES_THAT_DECIDE_STATUS: [&str; 10] = [
    "busy",
    "player-session",
    "studio-session",
    "selected-client",
    "task-description",
    "task-progress",
    "roblox-installed",
    "roblox-version",
    "studio-installed",
    "studio-version",
];

const QUADRA_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn status_text(state: &AppState, client: Client) -> String {
    let is_opening = state.session(client) == Session::Opening;

    if state.busy() {
        let desc = state.task_description();
        let desc = if desc.is_empty() {
            tr!("Starting…")
        } else {
            &desc
        };
        let percent = (state.task_progress() * 100.0).round();
        if percent > 0.0 {
            format!("{} ({percent}%)", desc)
        } else {
            format!("{}…", desc)
        }
    } else if is_opening {
        tr!("Opening {name}…", name = client.name())
    } else if state.is_installed(client) {
        format!(
            "{} {} • Quadra {}",
            client.name(),
            state.version_of(client),
            QUADRA_VERSION
        )
    } else {
        tr!("{name} isn't installed", name = client.name())
    }
}
