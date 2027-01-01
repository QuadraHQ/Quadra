use super::explained;
use crate::components::fps_limit_entry::fps_limit_entry;
use crate::i18n::tr;
use crate::state::{AppState, FpsLimit};
use adw::prelude::*;
use gtk::glib;

pub struct FrameRate {
    pub widget: gtk::Box,
    entry: gtk::Entry,
}

impl FrameRate {
    pub fn new(state: &AppState) -> Self {
        let row = adw::ActionRow::builder().title(tr!("FPS limit")).build();
        let entry = fps_limit_entry(
            state,
            glib::clone!(
                #[weak]
                row,
                move |hint| row.set_subtitle(hint)
            ),
        );
        row.add_suffix(&entry);
        row.set_activatable_widget(Some(&entry));
        let group = adw::PreferencesGroup::new();
        group.add(&row);

        let widget = explained(
            tr!("Set an FPS limit"),
            tr!(
                "Choose how many frames per second Roblox may draw. Your monitor's refresh rate is a good choice. Leave it empty for the default. You can change it later in Settings."
            ),
        );
        widget.append(&group);
        Self { widget, entry }
    }

    pub fn is_valid(&self) -> bool {
        FpsLimit::from_text(&self.entry.text()).is_some()
    }
}
