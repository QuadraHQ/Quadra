use crate::state::AppState;
use gtk::gio::prelude::*;
use gtk::{gio, glib};

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const SETTINGS_INTERFACE: &str = "org.freedesktop.portal.Settings";
const APPEARANCE: &str = "org.freedesktop.appearance";
const COLOR_SCHEME: &str = "color-scheme";
const PREFERS_LIGHT: u32 = 2;

pub fn initialize(state: &AppState) {
    state.set_system_prefers_dark(true);
    state.follow_properties(
        &[
            "system-prefers-dark",
            "theme-follows-system",
            "day-theme",
            "night-theme",
        ],
        use_theme_of_the_hour,
    );
    glib::spawn_future_local(glib::clone!(
        #[strong]
        state,
        async move {
            if let Err(error) = follow_desktop(&state).await {
                eprintln!("Couldn't ask the desktop whether it is dark: {error}");
            }
        }
    ));
}

pub fn use_theme_of_the_hour(state: &AppState) {
    if !state.theme_follows_system() {
        return;
    }
    let theme = if state.system_prefers_dark() {
        state.night_theme()
    } else {
        state.day_theme()
    };
    if state.theme() != theme {
        state.set_theme(theme);
    }
}

async fn follow_desktop(state: &AppState) -> Result<(), glib::Error> {
    let settings = gio::DBusProxy::for_bus_future(
        gio::BusType::Session,
        gio::DBusProxyFlags::DO_NOT_LOAD_PROPERTIES,
        None,
        PORTAL,
        PORTAL_PATH,
        SETTINGS_INTERFACE,
    )
    .await?;
    let (changes, changed) = async_channel::unbounded();
    settings.connect_g_signal(move |_, _, signal, parameters| {
        let change = parameters.get::<(String, String, glib::Variant)>();
        if let Some((namespace, key, value)) = change
            && signal == "SettingChanged"
            && namespace == APPEARANCE
            && key == COLOR_SCHEME
        {
            changes.try_send(value).ok();
        }
    });
    let answer = settings
        .call_future(
            "Read",
            Some(&(APPEARANCE, COLOR_SCHEME).to_variant()),
            gio::DBusCallFlags::NONE,
            -1,
        )
        .await?;
    show_preference(state, &answer.child_value(0));
    while let Ok(value) = changed.recv().await {
        show_preference(state, &value);
    }
    Ok(())
}

fn show_preference(state: &AppState, value: &glib::Variant) {
    let mut value = value.clone();
    while value.is_type(glib::VariantTy::VARIANT) {
        value = value.child_value(0);
    }
    if let Some(preference) = value.get::<u32>() {
        state.set_system_prefers_dark(preference != PREFERS_LIGHT);
    }
}
