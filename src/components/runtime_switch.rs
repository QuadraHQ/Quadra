use super::bound_rows::{segments, show_segment};
use crate::state::{AppState, Choice, Client, Runtime};
use gtk::glib;
use gtk::prelude::*;

pub fn settings_runtime_switch(state: &AppState) -> gtk::Box {
    let switch = segments(
        Runtime::ALL,
        glib::clone!(
            #[strong]
            state,
            move |runtime| {
                if state.settings_runtime() != runtime {
                    state.set_settings_runtime(runtime);
                }
            }
        ),
    );
    switch.set_halign(gtk::Align::Start);
    switch.set_homogeneous(true);
    state.follow_properties(
        &["settings-runtime", "settings-client"],
        glib::clone!(
            #[weak]
            switch,
            move |state| {
                show_segment(&switch, state.settings_runtime());
                switch.set_visible(state.settings_client() == Client::Player);
            }
        ),
    );
    switch
}
