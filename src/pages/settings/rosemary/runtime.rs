use crate::backend;
use crate::components::bound_rows::{ChoiceAction, named_choice_row};
use crate::i18n::tr;
use crate::pages::settings::butter_access::butter_access_row;
use crate::pages::settings::kernel_module_access::kernel_module_access_row;
use crate::state::{AppState, QUADRA_RUNNER};
use adw::prelude::*;
use gtk::glib;

const PROPERTIES_THAT_DECIDE_ROSEMARY_INSTALL_ROW: [&str; 4] =
    ["rosemary-installed", "runner", "first-launch", "busy"];
const PROPERTIES_THAT_DECIDE_ROSEMARY_UPDATE_ROW: [&str; 5] = [
    "newer-quadra-rosemary",
    "rosemary-installed",
    "runner",
    "busy",
    "running",
];
const PROPERTIES_THAT_DECIDE_RUNNER_DESCRIPTION: [&str; 2] = ["rosemary-installed", "runner"];

pub fn rosemary_runtime_group(state: &AppState) -> adw::PreferencesGroup {
    let choose_custom_runner = ChoiceAction {
        label: tr!("Choose a file or AppImage…"),
        perform: Box::new(glib::clone!(
            #[weak]
            state,
            move |row| choose_custom_runner(&state, row)
        )),
    };
    let runner_row = named_choice_row(
        state,
        "runner",
        "available-runners",
        tr!("Runner for Roblox"),
        backend::runner_label,
        Some(choose_custom_runner),
    );
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_RUNNER_DESCRIPTION,
        glib::clone!(
            #[weak]
            runner_row,
            move |state| runner_row.set_subtitle(&runner_description(state))
        ),
    );

    let studio_runner_row = named_choice_row(
        state,
        "studio-runner",
        "available-studio-runners",
        tr!("Runner for Studio"),
        backend::runner_label,
        None,
    );
    studio_runner_row.set_subtitle(tr!("The Rosemary that runs Roblox Studio."));

    let group = adw::PreferencesGroup::builder()
        .title(tr!("Rosemary"))
        .description(tr!("Which Rosemary runs Roblox and Studio."))
        .build();
    group.add(&rosemary_install_row(state));
    group.add(&rosemary_update_row(state));
    group.add(&runner_row);
    group.add(&studio_runner_row);
    if let Some(butter_access_row) = butter_access_row() {
        group.add(&butter_access_row);
    }
    if let Some(kernel_module_access_row) = kernel_module_access_row() {
        group.add(&kernel_module_access_row);
    }

    group
}

fn rosemary_install_row(state: &AppState) -> adw::ActionRow {
    let install_button = gtk::Button::builder()
        .label(tr!("Install"))
        .css_classes(["suggested-action"])
        .valign(gtk::Align::Center)
        .build();
    install_button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| backend::install_rosemary(&state)
    ));

    let row = adw::ActionRow::builder()
        .title(tr!("Rosemary isn't installed"))
        .subtitle(tr!("Install the latest Quadra's Rosemary to run Roblox."))
        .build();
    row.add_suffix(&install_button);

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_ROSEMARY_INSTALL_ROW,
        glib::clone!(
            #[weak]
            row,
            #[weak]
            install_button,
            move |state| show_rosemary_install_row(&row, &install_button, state)
        ),
    );

    row
}

fn rosemary_update_row(state: &AppState) -> adw::ActionRow {
    let update_button = gtk::Button::builder()
        .label(tr!("Update"))
        .css_classes(["suggested-action"])
        .valign(gtk::Align::Center)
        .build();
    update_button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| backend::update_quadra_rosemary(&state)
    ));

    let row = adw::ActionRow::builder()
        .title(tr!("A newer Rosemary is available"))
        .build();
    row.add_suffix(&update_button);

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_ROSEMARY_UPDATE_ROW,
        glib::clone!(
            #[weak]
            row,
            #[weak]
            update_button,
            move |state| show_rosemary_update_row(&row, &update_button, state)
        ),
    );

    row
}

fn show_rosemary_update_row(row: &adw::ActionRow, update_button: &gtk::Button, state: &AppState) {
    let newer_version = state.newer_quadra_rosemary();
    let quadra_rosemary_is_in_use = state.runner() == QUADRA_RUNNER && state.rosemary_installed();
    row.set_visible(quadra_rosemary_is_in_use && !newer_version.is_empty());
    row.set_subtitle(&tr!(
        "Rosemary {newer_version} installs when you play, or update now.",
        newer_version = newer_version
    ));
    update_button.set_sensitive(!state.busy() && !state.running());
}

fn show_rosemary_install_row(row: &adw::ActionRow, install_button: &gtk::Button, state: &AppState) {
    row.set_visible(quadra_rosemary_is_selected_but_missing(state) && !state.first_launch());
    install_button.set_sensitive(!state.busy());
}

fn choose_custom_runner(state: &AppState, row: &adw::ComboRow) {
    let dialog = gtk::FileDialog::builder()
        .title(tr!("Choose a Rosemary runner"))
        .accept_label(tr!("Use as runner"))
        .modal(true)
        .build();
    let window = row.root().and_downcast::<gtk::Window>();

    dialog.open(
        window.as_ref(),
        gtk::gio::Cancellable::NONE,
        glib::clone!(
            #[weak]
            state,
            move |chosen_file| {
                if let Some(executable) = chosen_file.ok().and_then(|file| file.path()) {
                    backend::use_custom_runner(&state, &executable);
                }
            }
        ),
    );
}

fn quadra_rosemary_is_selected_but_missing(state: &AppState) -> bool {
    state.runner() == QUADRA_RUNNER && !state.rosemary_installed()
}

fn runner_description(state: &AppState) -> String {
    if quadra_rosemary_is_selected_but_missing(state) {
        tr!("The latest Quadra's Rosemary will be installed when you play.").to_owned()
    } else {
        tr!("The Rosemary build that runs Roblox.").to_owned()
    }
}
