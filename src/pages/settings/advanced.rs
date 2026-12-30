use super::fast_flags::fast_flags_groups;
use super::privacy::privacy_group;
use crate::components::boxes::{boxes_page, halves};
use crate::components::environment_variables::environment_variables_group;
use crate::components::launch_wrapper::launch_wrapper_group;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;

pub fn advanced_tab(state: &AppState) -> adw::BreakpointBin {
    boxes_page(&[
        warning_group().upcast::<gtk::Widget>(),
        halves(
            &[
                launch_wrapper_group(state, "launch-wrapper"),
                environment_variables_group(state, "environment-variables"),
                privacy_group(state),
            ],
            &fast_flags_groups(state),
        )
        .upcast(),
    ])
}

fn warning_group() -> adw::PreferencesGroup {
    let row = adw::ActionRow::builder()
        .title(tr!("These options can break Quadra or Roblox"))
        .subtitle(tr!("Only change them if you know what you're doing."))
        .build();
    row.add_prefix(
        &gtk::Image::builder()
            .icon_name("dialog-warning-symbolic")
            .css_classes(["warning"])
            .build(),
    );
    let group = adw::PreferencesGroup::new();
    group.add(&row);
    group
}
