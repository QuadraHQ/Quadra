use super::account::account_group;
use super::appearance::appearance_group;
use super::bound_rows::{choice_row, switch_row};
use super::discord_access::ask_for_discord_access_when_turned_on;
use super::interface::interface_row;
use super::rosemary_options::{graphics_group, input_group};
use super::session::session_group;
use super::support::support_group;
use super::updates::launcher_version_row;
use crate::i18n::tr;
use crate::state::{AppState, Client, LaunchMode};
use adw::prelude::*;

pub fn general_section(state: &AppState) -> gtk::Box {
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Quadra"))
        .build();

    let launch_mode_row = choice_row::<LaunchMode>(state, "launch-mode", tr!("When Quadra starts"));
    launch_mode_row.set_subtitle(tr!("Settings stay available from the system tray"));

    let run_in_background_row =
        switch_row(state, "run-in-background", tr!("Run in the background"));
    run_in_background_row.set_subtitle(tr!(
        "Keep Quadra in the system tray after its window closes"
    ));

    let advanced_row = switch_row(state, "advanced-settings-visible", tr!("Advanced settings"));
    advanced_row.set_subtitle(tr!("Only enable if you know what you're doing."));

    group.add(&launcher_version_row(state));
    group.add(&launch_mode_row);
    group.add(&interface_row(state));
    group.add(&run_in_background_row);
    group.add(&advanced_row);

    let discord_rich_presence_row = switch_row(
        state,
        "discord-rich-presence",
        tr!("Show what you're playing"),
    );
    discord_rich_presence_row.set_subtitle(tr!(
        "Show the Roblox game you're in on your Discord profile"
    ));
    ask_for_discord_access_when_turned_on(&discord_rich_presence_row);

    let discord_group = adw::PreferencesGroup::builder()
        .title(tr!("Discord"))
        .build();
    discord_group.add(&discord_rich_presence_row);

    let section = gtk::Box::new(gtk::Orientation::Vertical, 12);
    section.append(&group);
    section.append(&appearance_group(state));
    section.append(&discord_group);
    section.append(&graphics_group(state));
    section.append(&input_group(state, Client::Player));

    section.append(&session_group(state));
    section.append(&account_group(state));
    section.append(&support_group(state));

    section
}
