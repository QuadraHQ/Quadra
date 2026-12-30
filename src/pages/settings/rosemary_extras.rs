use crate::backend::rosemary_variables as variables;
use crate::components::bound_rows::{switch_row, text_row};
use crate::components::rosemary_option::{Need, RosemaryOption, rosemary_option};
use crate::i18n::{tr, tr_noop};
use crate::state::{AppState, MainThreadCore};
use adw::prelude::*;

pub fn rosemary_extras_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Rosemary extras"))
        .description(tr!("Start with your next game."))
        .build();
    group.add(&rosemary_option(
        text_row(state, "key-map", tr!("Key map"), variables::is_key_map),
        state,
        RosemaryOption {
            variable: variables::KEY_MAP,
            subtitle: tr_noop!("Makes keys and buttons act as others"),
            details: tr_noop!(
                "Inputs that act as others, by SDL number: 8:9 makes E act as F, mouse4:44 a side button as Space"
            ),
            needs: None,
        },
    ));
    group.add(&rosemary_option(
        text_row(state, "audio-input", tr!("Microphone"), |_| true),
        state,
        RosemaryOption {
            variable: variables::AUDIO_INPUT,
            subtitle: tr_noop!("Part of its name. Empty uses your system's default"),
            details: "",
            needs: None,
        },
    ));
    group.add(&rosemary_option(
        switch_row(state, "health-log", tr!("Health log")),
        state,
        RosemaryOption {
            variable: variables::HEALTH_LOG,
            subtitle: tr_noop!("Notes the frame rate in the log every minute"),
            details: tr_noop!(
                "Adds a line a minute to Roblox's log with the frame rate and what may limit it"
            ),
            needs: None,
        },
    ));
    group.add(&rosemary_option(
        switch_row(
            state,
            "pin-performance-cores",
            tr!("Keep Roblox on performance cores"),
        ),
        state,
        RosemaryOption {
            variable: variables::PIN_PERFORMANCE_CORES,
            subtitle: tr_noop!("For processors with two kinds of cores"),
            details: tr_noop!(
                "Only for CPUs with performance and efficiency cores. Not measured yet"
            ),
            needs: None,
        },
    ));
    group.add(&rosemary_option(
        switch_row(state, "memory-scout", tr!("Memory scout")),
        state,
        RosemaryOption {
            variable: variables::MEMORY_SCOUT,
            subtitle: tr_noop!("Fetches memory before the game needs it. Intel only"),
            details: tr_noop!(
                "Only on Intel and with a main thread core. Fetches memory the main thread is about to need"
            ),
            needs: Some(Need {
                decided_by: "main-thread-core",
                variable: variables::MAIN_THREAD_CORE,
                is_met: |state| state.main_thread_core() != MainThreadCore::Shared,
                otherwise: "",
            }),
        },
    ));
    group
}
