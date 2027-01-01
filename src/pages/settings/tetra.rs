use crate::backend;
use crate::components::bound_rows::{segments_row, show_when, switch_row};
use crate::components::boxes::boxes_page;
use crate::components::buttons::text_button;
use crate::i18n::tr;
use crate::state::{AndroidStore, AppState, Runtime, TETRA_SUPPORTS_VR};
use adw::prelude::*;
use gtk::glib;

const PROPERTIES_THAT_DECIDE_META_ACCOUNT: [&str; 4] =
    ["runtime", "android-store", "signed-in-to-meta", "busy"];
const PROPERTIES_THAT_DECIDE_OWN_SETTINGS: [&str; 3] =
    ["runtime", "roblox-installed", "android-store"];

pub fn tetra_tab(state: &AppState) -> gtk::ScrolledWindow {
    boxes_page(&[runtime_group(state), android_group(state)])
}

pub fn only_with_rosemary(widget: &impl IsA<gtk::Widget>, state: &AppState) {
    show_when(widget, state, "runtime", |runtime: Runtime| {
        runtime == Runtime::Rosemary
    });
}

fn only_with_tetra(widget: &impl IsA<gtk::Widget>, state: &AppState) {
    show_when(widget, state, "runtime", |runtime: Runtime| {
        runtime == Runtime::Tetra
    });
}

fn runtime_group(state: &AppState) -> adw::PreferencesGroup {
    let runtime_row = segments_row::<Runtime>(state, "runtime", tr!("Run Roblox with"));
    state
        .bind_property("runtime", &runtime_row, "subtitle")
        .transform_to(|_, runtime: Runtime| {
            Some(match runtime {
                Runtime::Rosemary => tr!("Roblox for macOS"),
                Runtime::Tetra => tr!("Roblox for Android"),
            })
        })
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title("Tetra")
        .description(tr!(
            "Tetra runs Roblox for Android instead of Roblox for macOS. Studio always uses Rosemary."
        ))
        .build();
    group.add(&runtime_row);
    group
}

fn android_group(state: &AppState) -> adw::PreferencesGroup {
    let store_row = segments_row::<AndroidStore>(state, "android-store", tr!("Get Roblox from"));
    state
        .bind_property("android-store", &store_row, "subtitle")
        .transform_to(|_, store: AndroidStore| Some(store_explanation(store)))
        .sync_create()
        .build();

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Roblox for Android"))
        .build();
    group.add(&store_row);
    group.add(&meta_account_row(state));
    if TETRA_SUPPORTS_VR {
        let vr_row = switch_row(state, "tetra-vr", tr!("Play in VR"));
        vr_row.set_subtitle(tr!(
            "Experimental. Needs a headset connected through WiVRn, SteamVR or ALVR"
        ));
        group.add(&vr_row);
    }
    group.add(&own_settings_row(state));
    only_with_tetra(&group, state);
    group
}

fn store_explanation(store: AndroidStore) -> &'static str {
    match store {
        AndroidStore::GooglePlay => tr!("No account needed to download it"),
        AndroidStore::MetaQuest => tr!("Needs a Meta account that has Roblox, which is free"),
    }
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
                let uses_meta = state.android_store() == AndroidStore::MetaQuest;
                row.set_visible(uses_meta && state.signed_in_to_meta());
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
