use super::account::account_group;
use super::bound_rows::{choice_row, switch, switch_row};
use super::integration::integration_section;
use super::interface::interface_row;
use super::session::session_group;
use super::support::support_group;
use super::updates::launcher_version_row;
use super::{Settings, SettingsMessage};
use crate::components::boxes::{Part, halves};
use crate::components::preferences::{preference_group, preference_row};
use crate::components::style::Look;
use crate::quadra::Message;
use crate::state::AppState;
use crate::utils::is_running_in_flatpak;

pub fn system_section<'a>(settings: &'a Settings, state: &AppState, look: Look) -> Vec<Part<'a>> {
    let quadra_group = preference_group(look)
        .filled()
        .title("Quadra")
        .push(launcher_version_row(state, look))
        .push(
            choice_row(
                look,
                "When Quadra starts",
                state.launch_mode(),
                |state, mode| state.set_launch_mode(mode),
            )
            .subtitle("Settings stay available from the system tray"),
        )
        .push(interface_row(state, look))
        .push(
            switch_row(
                look,
                "Run in the background",
                state.run_in_background(),
                |state, on| state.set_run_in_background(on),
            )
            .subtitle("Keep Quadra in the system tray after its window closes"),
        );
    let quadra_group = quadra_group.push(
        switch_row(
            look,
            "Advanced settings",
            state.advanced_settings_visible(),
            |state, visible| state.set_advanced_settings_visible(visible),
        )
        .subtitle("Only enable if you know what you're doing."),
    );

    let discord_group = preference_group(look).title("Discord").push(
        preference_row(look, "Show what you're playing")
            .subtitle("Show the Roblox game you're in on your Discord profile")
            .suffix(switch(look, state.discord_rich_presence(), true, |on| {
                Message::Settings(SettingsMessage::DiscordPresenceToggled(on))
            })),
    );

    let mut right = vec![session_group(state, look)];
    if !is_running_in_flatpak() {
        right.extend(integration_section(settings, look));
    }
    vec![halves(
        vec![
            quadra_group.into(),
            discord_group.into(),
            account_group(state, look),
            support_group(settings, state, look),
        ],
        right,
    )]
}
