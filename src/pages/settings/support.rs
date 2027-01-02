use super::about::show_about;
use crate::backend;
use crate::components::buttons::text_button;
use crate::components::logs_dialog::logs_dialog;
use crate::i18n::{tr, tr_noop};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;

const BYTES_PER_MEGABYTE: u64 = 1_000_000;
const CACHE_SUBTITLE: &str = tr_noop!("Helps when Roblox looks broken. You stay signed in");

pub fn support_group(state: &AppState) -> adw::PreferencesGroup {
    let collect_button = gtk::Button::builder()
        .label(tr!("Collect"))
        .valign(gtk::Align::Center)
        .build();
    collect_button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| backend::collect_diagnostics_in_background(&state)
    ));
    state
        .bind_property("busy", &collect_button, "sensitive")
        .transform_to(|_, busy: bool| Some(!busy))
        .sync_create()
        .build();

    let diagnostics_row = adw::ActionRow::builder()
        .title(tr!("Diagnostics"))
        .subtitle(tr!("Everything needed for a bug report, without passwords"))
        .tooltip_text(tr!(
            "Save your settings, hardware details and recent Roblox log for a bug report. Cookies and join tickets are removed"
        ))
        .build();
    diagnostics_row.add_suffix(&collect_button);

    let cache_button = gtk::Button::builder()
        .label(tr!("Clear"))
        .valign(gtk::Align::Center)
        .build();
    let cache_row = adw::ActionRow::builder()
        .title(tr!("Roblox cache"))
        .subtitle(crate::i18n::translate(CACHE_SUBTITLE))
        .build();
    cache_row.add_suffix(&cache_button);
    cache_button.connect_clicked(glib::clone!(
        #[strong]
        state,
        #[weak]
        cache_row,
        move |_| backend::clear_roblox_cache(&state, move |freed| {
            cache_row.set_subtitle(&tr!(
                "Cleared {bytes_per_megabyte} MB",
                bytes_per_megabyte = freed / BYTES_PER_MEGABYTE
            ));
        })
    ));
    state
        .bind_property("busy", &cache_button, "sensitive")
        .transform_to(|_, busy: bool| Some(!busy))
        .sync_create()
        .build();

    let about_button = text_button(tr!("Show"));
    about_button.connect_clicked(show_about);
    let about_row = adw::ActionRow::builder().title(tr!("About Quadra")).build();
    about_row.add_suffix(&about_button);

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Support"))
        .build();
    group.add(&log_row(state));
    group.add(&diagnostics_row);
    group.add(&cache_row);
    group.add(&about_row);
    group
}

fn log_row(state: &AppState) -> adw::ActionRow {
    let show_button = text_button(tr!("Show"));
    show_button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |button| logs_dialog(&state, state.selected_client()).present(Some(button))
    ));
    let row = adw::ActionRow::builder()
        .title(tr!("Roblox log"))
        .subtitle(tr!("See what went wrong"))
        .build();
    row.add_suffix(&show_button);
    row
}
