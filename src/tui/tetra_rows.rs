use super::rows::{self, CommandToRun, Notices, Row};
use crate::backend;
use crate::i18n::tr;
use crate::state::{AndroidStore, AppState, Runtime, TETRA_SUPPORTS_VR};

pub fn rows(state: &AppState) -> Vec<Row> {
    let mut rows = vec![
        Row::header(tr!("tetra")),
        rows::choice::<Runtime>(state, tr!("run roblox with"), "runtime").hint(tr!(
            "tetra runs roblox for android, rosemary runs roblox for macos"
        )),
    ];
    if state.runtime() == Runtime::Rosemary {
        return rows;
    }

    rows.push(Row::header(tr!("roblox for android")));
    rows.push(
        rows::choice::<AndroidStore>(state, tr!("get roblox from"), "android-store").hint(tr!(
            "meta quest needs a meta account that has roblox, which is free"
        )),
    );
    if state.android_store() == AndroidStore::MetaQuest && state.signed_in_to_meta() {
        rows.push(
            Row::action(
                tr!("sign out of meta"),
                tr!("signed in"),
                Some(tr!(
                    "sign out of meta? you'll sign in again to download roblox."
                )),
                |state, _| backend::sign_out_of_meta(state),
            )
            .disabled_when(state.busy()),
        );
    }
    if TETRA_SUPPORTS_VR {
        rows.push(
            rows::toggle(state, tr!("play in vr"), "tetra-vr")
                .hint(tr!("experimental. needs a connected headset"))
                .after_adjusting(show_missing_vr_access),
        );
    }
    rows.push(
        Row::action(tr!("open tetra's own settings"), "", None, |state, _| {
            backend::open_tetras_own_settings(state);
        })
        .hint(tr!(
            "graphics, mods, fast flags and in-game settings for tetra"
        ))
        .disabled_when(!backend::tetra_is_installed()),
    );
    rows
}

fn show_missing_vr_access(state: &AppState, notices: &Notices) {
    if state.tetra_vr()
        && let Some(command) = backend::missing_vr_access()
    {
        notices.show_command(CommandToRun {
            reason: tr!("quadra runs as a flatpak, so it can't reach this computer's vr software yet. run this in a terminal to let it find wivrn or monado and talk to it, then restart quadra:").to_owned(),
            command,
        });
    }
}
