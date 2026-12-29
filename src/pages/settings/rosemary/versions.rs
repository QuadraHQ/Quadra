use super::remove_button::remove_button;
use super::version_status::{install_label, version_status};
use crate::backend;
use crate::components::confirm_dialog::confirm_destruction;
use crate::i18n::tr;
use crate::pages::settings::bound_rows::choice_row;
use crate::state::{AppState, PreferredPackage, RosemaryVersion};
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::rc::Rc;

const PROPERTIES_THAT_DECIDE_VERSION_ROWS: [&str; 5] = [
    "runner",
    "studio-runner",
    "rosemary-package",
    "busy",
    "running",
];

struct VersionRow {
    version: RosemaryVersion,
    row: adw::ActionRow,
    use_button: gtk::Button,
    install_button: gtk::Button,
    remove_button: gtk::Button,
}

type VersionRows = Rc<RefCell<Vec<VersionRow>>>;

pub fn versions_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr!("Versions"))
        .description(tr!(
            "Releases of Quadra's Rosemary. The Quadra runner uses the newest one installed \
             and updates itself. Use a version to stay on it."
        ))
        .build();
    group.add(&package_row(state));
    let rows = VersionRows::default();

    state.follow_properties(
        &["rosemary-versions"],
        glib::clone!(
            #[weak]
            group,
            #[strong]
            rows,
            move |state| show_versions(&group, &rows, state)
        ),
    );
    state.connect_properties_notify(&PROPERTIES_THAT_DECIDE_VERSION_ROWS, move |state| {
        rows.borrow().iter().for_each(|row| row.follow(state));
    });
    group.connect_map(glib::clone!(
        #[weak]
        state,
        move |_| backend::load_rosemary_releases(&state)
    ));

    group
}

fn package_row(state: &AppState) -> adw::ComboRow {
    let row = choice_row::<PreferredPackage>(state, "rosemary-package", tr!("Package"));
    state.follow_properties(
        &["rosemary-package"],
        glib::clone!(
            #[weak]
            row,
            move |state| row.set_subtitle(state.rosemary_package().description())
        ),
    );
    row
}

fn show_versions(group: &adw::PreferencesGroup, rows: &VersionRows, state: &AppState) {
    for shown in rows.borrow_mut().drain(..) {
        group.remove(&shown.row);
    }
    for version in state.rosemary_versions().0 {
        let shown = VersionRow::new(state, version);
        group.add(&shown.row);
        rows.borrow_mut().push(shown);
    }
}

impl VersionRow {
    fn new(state: &AppState, version: RosemaryVersion) -> Self {
        let name = version.name.clone();
        let row = adw::ActionRow::builder()
            .use_markup(false)
            .title(&name)
            .build();

        let use_button = text_button(tr!("Use"));
        use_button.connect_clicked(glib::clone!(
            #[weak]
            state,
            #[strong]
            name,
            move |_| state.set_runner(backend::pinned_runner_name(&name))
        ));
        let install_button = text_button(tr!("Install"));
        install_button.connect_clicked(glib::clone!(
            #[weak]
            state,
            #[strong]
            name,
            move |_| backend::install_rosemary_version(&state, &name)
        ));
        let remove_button = remove_button(&tr!("Remove Rosemary {name}", name = name));
        remove_button.connect_clicked(glib::clone!(
            #[weak]
            state,
            move |button| confirm_removal(button, &state, &name)
        ));

        use_button.set_visible(version.installed.is_some());
        remove_button.set_visible(version.installed.is_some());
        for button in [&install_button, &use_button, &remove_button] {
            row.add_suffix(button);
        }

        let version_row = Self {
            version,
            row,
            use_button,
            install_button,
            remove_button,
        };
        version_row.follow(state);
        version_row
    }

    fn follow(&self, state: &AppState) {
        let is_idle = !state.busy() && !state.running();
        let is_selected = state.runner() == backend::pinned_runner_name(&self.version.name);
        self.row.set_subtitle(&version_status(state, &self.version));
        self.install_button
            .set_label(&install_label(state, &self.version));
        self.install_button
            .set_visible(self.version.can_be_installed_as(state.rosemary_package()));
        self.use_button.set_sensitive(is_idle && !is_selected);
        self.install_button.set_sensitive(is_idle);
        self.remove_button.set_sensitive(is_idle);
    }
}

pub fn text_button(label: &str) -> gtk::Button {
    gtk::Button::builder()
        .label(label)
        .valign(gtk::Align::Center)
        .build()
}

fn confirm_removal(button: &gtk::Button, state: &AppState, version: &str) {
    let version = version.to_owned();
    confirm_destruction(
        button,
        &tr!("Remove Rosemary {version}?", version = version),
        tr!("You can install it again as long as it's in the list of releases."),
        tr!("Remove"),
        glib::clone!(
            #[strong]
            state,
            move || backend::remove_rosemary_version(&state, &version)
        ),
    );
}
