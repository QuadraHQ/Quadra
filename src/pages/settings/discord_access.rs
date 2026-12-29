use crate::backend::{self, MissingDiscordAccess};
use crate::components::command_dialog::show_command_dialog;
use crate::i18n::tr;

pub fn ask_for_discord_access_when_turned_on(row: &adw::SwitchRow) {
    row.connect_active_notify(|row| {
        if row.is_active()
            && let Some(missing) = backend::missing_discord_access()
        {
            show_discord_access_dialog(row, &missing);
        }
    });
}

fn show_discord_access_dialog(row: &adw::SwitchRow, missing: &MissingDiscordAccess) {
    let found = if missing.discords.is_empty() {
        tr!(
            "Quadra couldn't find Discord running, so this allows every Discord app it supports. \
         To allow only yours, open Discord and turn this on again."
        )
        .to_owned()
    } else {
        tr!(
            "Quadra found {value} running, but runs as a Flatpak, so it can't reach it yet.",
            value = missing.discords.join(tr!(" and "))
        )
    };

    show_command_dialog(
        row,
        tr!("Let Quadra reach Discord"),
        &tr!(
            "{found} Run this in a terminal to allow it, then restart Quadra:",
            found = found
        ),
        &missing.command,
    );
}
