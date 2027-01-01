use crate::backend;
use crate::components::boxes::boxes_page;
use crate::components::buttons::text_button;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const PROPERTIES_THAT_DECIDE_META_ACCOUNT: [&str; 2] = ["signed-in-to-meta", "busy"];
const PROPERTIES_THAT_DECIDE_OWN_SETTINGS: [&str; 3] =
    ["runtime", "roblox-installed", "android-store"];

pub fn tetra_tab(state: &AppState) -> gtk::ScrolledWindow {
    let group = adw::PreferencesGroup::builder()
        .title("Tetra")
        .description(tr!(
            "Tetra runs Roblox for Android and VR. Choose which Roblox to play on the Play page."
        ))
        .build();
    group.add(&own_settings_row(state));
    group.add(&meta_account_row(state));
    boxes_page(&[group])
}

fn meta_account_row(state: &AppState) -> adw::ActionRow {
    let sign_out = text_button(tr!("Sign out"));
    sign_out.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| backend::sign_out_of_meta(&state)
    ));
    let row = adw::ActionRow::builder()
        .title(tr!("Meta account"))
        .subtitle(tr!(
            "Signed in. Only used to download Roblox, and stored only on this computer"
        ))
        .build();
    row.add_suffix(&sign_out);
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_META_ACCOUNT,
        glib::clone!(
            #[weak]
            row,
            move |state| {
                row.set_visible(state.signed_in_to_meta());
                sign_out.set_sensitive(!state.busy());
            }
        ),
    );
    row
}

fn own_settings_row(state: &AppState) -> adw::ActionRow {
    let open = text_button(tr!("Open"));
    open.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| backend::open_tetras_own_settings(&state)
    ));
    let row = adw::ActionRow::builder()
        .title(tr!("Tetra's own settings"))
        .subtitle(tr!(
            "Graphics, mods, fast flags and in-game settings for Tetra"
        ))
        .build();
    row.add_suffix(&open);
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_OWN_SETTINGS,
        glib::clone!(
            #[weak]
            open,
            move |_| open.set_sensitive(backend::tetra_is_installed())
        ),
    );
    row
}
