use super::remove_button::remove_button;
use super::version_status::appimage_status;
use super::versions::text_button;
use crate::backend;
use crate::components::confirm_dialog::confirm_destruction;
use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::rc::Rc;

const PROPERTIES_THAT_DECIDE_APPIMAGE_ROWS: [&str; 4] =
    ["runner", "studio-runner", "busy", "running"];

struct AppImageRow {
    runner: String,
    row: adw::ActionRow,
    use_button: gtk::Button,
    remove_button: gtk::Button,
}

type AppImageRows = Rc<RefCell<Vec<AppImageRow>>>;

pub fn appimages_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title("AppImages")
        .description(tr!(
            "Rosemary AppImages you added. Quadra runs its own unpacked copy of each."
        ))
        .build();
    let rows = AppImageRows::default();

    state.follow_properties(
        &["available-runners"],
        glib::clone!(
            #[weak]
            group,
            #[strong]
            rows,
            move |state| show_appimages(&group, &rows, state)
        ),
    );
    state.connect_properties_notify(&PROPERTIES_THAT_DECIDE_APPIMAGE_ROWS, move |state| {
        rows.borrow().iter().for_each(|row| row.follow(state));
    });

    group
}

fn show_appimages(group: &adw::PreferencesGroup, rows: &AppImageRows, state: &AppState) {
    for shown in rows.borrow_mut().drain(..) {
        group.remove(&shown.row);
    }
    for runner in state.available_runners() {
        if let Some(name) = backend::appimage_name(&runner) {
            let shown = AppImageRow::new(state, &runner, name);
            group.add(&shown.row);
            rows.borrow_mut().push(shown);
        }
    }
    group.set_visible(!rows.borrow().is_empty());
}

impl AppImageRow {
    fn new(state: &AppState, runner: &str, name: &str) -> Self {
        let runner = runner.to_owned();
        let row = adw::ActionRow::builder()
            .use_markup(false)
            .title(name)
            .build();

        let use_button = text_button(tr!("Use"));
        use_button.connect_clicked(glib::clone!(
            #[weak]
            state,
            #[strong]
            runner,
            move |_| state.set_runner(runner.as_str())
        ));
        let remove_button = remove_button(&tr!("Remove {name}", name = name));
        remove_button.connect_clicked(glib::clone!(
            #[weak]
            state,
            #[strong]
            runner,
            #[to_owned]
            name,
            move |button| confirm_removal(button, &state, &runner, &name)
        ));
        row.add_suffix(&use_button);
        row.add_suffix(&remove_button);

        let appimage_row = Self {
            runner,
            row,
            use_button,
            remove_button,
        };
        appimage_row.follow(state);
        appimage_row
    }

    fn follow(&self, state: &AppState) {
        let is_idle = !state.busy() && !state.running();
        self.row.set_subtitle(appimage_status(state, &self.runner));
        self.use_button
            .set_sensitive(is_idle && state.runner() != self.runner);
        self.remove_button.set_sensitive(is_idle);
    }
}

fn confirm_removal(button: &gtk::Button, state: &AppState, runner: &str, name: &str) {
    let runner = runner.to_owned();
    confirm_destruction(
        button,
        &tr!("Remove {name}?", name = name),
        tr!("Only Quadra's unpacked copy is removed, not the AppImage you chose."),
        tr!("Remove"),
        glib::clone!(
            #[strong]
            state,
            move || backend::remove_appimage_runner(&state, &runner)
        ),
    );
}
