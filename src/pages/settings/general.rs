use super::account::account_group;
use super::discord_access::ask_for_discord_access_when_turned_on;
use super::integration::integration_groups;
use super::interface::interface_row;
use super::privacy::privacy_group;
use super::session::session_group;
use super::support::support_group;
use super::updates::launcher_version_row;
use crate::components::bound_rows::{choice_row, switch_row};
use crate::components::boxes::boxes_page;
use crate::components::language_row::language_row;
use crate::i18n::{language_can_be_chosen, tr};
use crate::state::{AppState, LaunchMode};
use crate::utils::is_running_in_flatpak;
use adw::prelude::*;

pub fn general_tab(state: &AppState) -> gtk::ScrolledWindow {
    let mut groups = vec![
        quadra_group(state),
        discord_group(state),
        account_group(state),
        session_group(state),
        privacy_group(state),
    ];
    if !is_running_in_flatpak() {
        groups.extend(integration_groups(state));
    }
    groups.push(support_group(state));
    boxes_page(&groups)
}

fn quadra_group(state: &AppState) -> adw::PreferencesGroup {
    let launch_mode_row = choice_row::<LaunchMode>(state, "launch-mode", tr!("When Quadra starts"));
    launch_mode_row.set_subtitle(tr!("Settings stay available from the system tray"));
    let run_in_background_row =
        switch_row(state, "run-in-background", tr!("Run in the background"));
    run_in_background_row.set_subtitle(tr!(
        "Keep Quadra in the system tray after its window closes"
    ));
    let advanced_row = switch_row(state, "advanced-settings-visible", tr!("Advanced settings"));
    advanced_row.set_subtitle(tr!("Only enable if you know what you're doing."));
    let classic_interface_row = switch_row(state, "classic-interface", tr!("Use classic interface"));
    classic_interface_row.set_subtitle(tr!("Use the Home, Servers and Settings tabs from before 0.56"));

    let group = adw::PreferencesGroup::builder()
        .title("Quadra")
        .css_classes(["filled"])
        .build();
    group.add(&launcher_version_row(state));
    if language_can_be_chosen() {
        group.add(&language_row(state));
    }
    group.add(&launch_mode_row);
    group.add(&interface_row(state));
    group.add(&classic_interface_row);
    group.add(&run_in_background_row);
    group.add(&advanced_row);
    group
}

fn discord_group(state: &AppState) -> adw::PreferencesGroup {
    let presence_row = switch_row(
        state,
        "discord-rich-presence",
        tr!("Show what you're playing"),
    );
    presence_row.set_subtitle(tr!(
        "Show the Roblox game you're in on your Discord profile"
    ));
    ask_for_discord_access_when_turned_on(&presence_row);
    let group = adw::PreferencesGroup::builder().title("Discord").build();
    group.add(&presence_row);
    group
}
