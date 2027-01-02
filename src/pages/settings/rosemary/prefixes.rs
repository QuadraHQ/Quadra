use crate::backend;
use crate::components::buttons::{TRASH_ICON, icon_button, text_button};
use crate::components::confirm_dialog::confirm_destruction;
use crate::components::field_row::FieldRow;
use crate::i18n::tr;
use crate::state::AppState;
use crate::utils::path_for_display;
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::rc::Rc;

const PROPERTIES_THAT_DECIDE_PREFIX_ROWS: [&str; 3] = ["prefix", "busy", "running"];
const PROPERTIES_THAT_DECIDE_PREFIX_STATUS: [&str; 4] = [
    "darwin-base-installed",
    "newer-darwin-base",
    "rosemary-installed",
    "busy",
];

struct PrefixRow {
    name: String,
    row: adw::ActionRow,
    selector: gtk::CheckButton,
    remove_button: gtk::Button,
}

type PrefixRows = Rc<RefCell<Vec<PrefixRow>>>;

pub fn prefix_groups(state: &AppState) -> [adw::PreferencesGroup; 2] {
    let list_group = adw::PreferencesGroup::builder()
        .title(tr!("Prefixes"))
        .description(tr!(
            "The Darwin filesystem Roblox runs in. Each one has its own Roblox sign-in, \
             settings and files."
        ))
        .build();
    let rows = PrefixRows::default();
    state.follow_properties(
        &["available-prefixes"],
        glib::clone!(
            #[weak]
            list_group,
            #[strong]
            rows,
            move |state| show_prefixes(&list_group, &rows, state)
        ),
    );
    state.connect_properties_notify(&PROPERTIES_THAT_DECIDE_PREFIX_ROWS, move |state| {
        rows.borrow().iter().for_each(|row| row.follow(state));
    });

    let selected_group = adw::PreferencesGroup::new();
    selected_group.add(&prefix_status_row(state));
    selected_group.add(&create_prefix_row(state));

    [list_group, selected_group]
}

fn show_prefixes(group: &adw::PreferencesGroup, rows: &PrefixRows, state: &AppState) {
    for shown in rows.borrow_mut().drain(..) {
        group.remove(&shown.row);
    }
    for name in state.available_prefixes() {
        let first_selector = rows.borrow().first().map(|first| first.selector.clone());
        let shown = PrefixRow::new(state, name, first_selector.as_ref());
        group.add(&shown.row);
        rows.borrow_mut().push(shown);
    }
}

impl PrefixRow {
    fn new(state: &AppState, name: String, first_selector: Option<&gtk::CheckButton>) -> Self {
        let selector = gtk::CheckButton::builder()
            .valign(gtk::Align::Center)
            .build();
        selector.set_group(first_selector);
        let remove_button = icon_button(TRASH_ICON, &tr!("Delete the prefix {name}", name = name));
        remove_button.set_visible(backend::prefix_can_be_removed(&name));

        let row = adw::ActionRow::builder()
            .use_markup(false)
            .activatable_widget(&selector)
            .build();
        row.set_title(crate::i18n::built_in(&name));
        if let Some(location) = backend::prefix_location(&name) {
            row.set_subtitle(&path_for_display(&location));
        }
        row.add_prefix(&selector);
        row.add_suffix(&remove_button);

        let prefix_row = Self {
            name,
            row,
            selector,
            remove_button,
        };
        prefix_row.follow(state);
        prefix_row.act_on(state);
        prefix_row
    }

    fn follow(&self, state: &AppState) {
        self.selector.set_active(state.prefix() == self.name);
        self.remove_button
            .set_sensitive(!state.busy() && !state.running());
    }

    fn act_on(&self, state: &AppState) {
        let name = self.name.clone();
        self.selector.connect_toggled(glib::clone!(
            #[weak]
            state,
            #[strong]
            name,
            move |selector| {
                if selector.is_active() && state.prefix() != name {
                    state.set_prefix(name.as_str());
                }
            }
        ));
        self.remove_button.connect_clicked(glib::clone!(
            #[weak]
            state,
            move |button| confirm_removal(button, &state, &name)
        ));
    }
}

fn confirm_removal(button: &gtk::Button, state: &AppState, name: &str) {
    let name = name.to_owned();
    confirm_destruction(
        button,
        &tr!("Delete the prefix {name}?", name = name),
        tr!("The Roblox sign-in, settings and files inside it are deleted."),
        tr!("Delete"),
        glib::clone!(
            #[strong]
            state,
            move || backend::remove_prefix(&state, &name)
        ),
    );
}

fn create_prefix_row(state: &AppState) -> adw::PreferencesRow {
    let field = FieldRow::new("", tr!("Create a prefix"));
    field.entry.remove_css_class("monospace");
    let create = text_button(tr!("Create"));
    field.add_suffix(&create);

    let start = glib::clone!(
        #[strong]
        state,
        #[weak(rename_to = entry)]
        field.entry,
        move || match backend::create_prefix(&state, &entry.text()) {
            Ok(()) => entry.set_text(""),
            Err(problem) => state.report_error(&problem.to_string()),
        }
    );
    create.connect_clicked(glib::clone!(
        #[strong]
        start,
        move |_| start()
    ));
    field.entry.connect_activate(move |_| start());
    field
        .entry
        .bind_property("text", &create, "sensitive")
        .transform_to(|_, name: &str| Some(!name.trim().is_empty()))
        .sync_create()
        .build();
    state
        .bind_property("busy", &field.row, "sensitive")
        .invert_boolean()
        .sync_create()
        .build();
    field.row
}

#[derive(Clone, Copy)]
enum PrefixAction {
    InstallDarwinBase,
    UpdateDarwinBase,
    RepairPrefix,
}

impl PrefixAction {
    fn for_state(state: &AppState) -> Self {
        if !state.darwin_base_installed() {
            Self::InstallDarwinBase
        } else if !state.newer_darwin_base().is_empty() {
            Self::UpdateDarwinBase
        } else {
            Self::RepairPrefix
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::InstallDarwinBase => tr!("Install"),
            Self::UpdateDarwinBase => tr!("Update"),
            Self::RepairPrefix => tr!("Repair"),
        }
    }
}

fn prefix_status_row(state: &AppState) -> adw::ActionRow {
    let status_icon = gtk::Image::new();
    let action_button = gtk::Button::builder().valign(gtk::Align::Center).build();

    let row = adw::ActionRow::builder()
        .title(tr!("Prefix status"))
        .build();
    row.add_prefix(&status_icon);
    row.add_suffix(&action_button);

    action_button.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| match PrefixAction::for_state(&state) {
            PrefixAction::InstallDarwinBase => backend::install_darwin_base(&state),
            PrefixAction::UpdateDarwinBase => backend::update_darwin_base(&state),
            PrefixAction::RepairPrefix => backend::repair_prefix(&state),
        }
    ));

    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_PREFIX_STATUS,
        glib::clone!(
            #[weak]
            row,
            #[weak]
            status_icon,
            #[weak]
            action_button,
            move |state| show_prefix_status(&row, &status_icon, &action_button, state)
        ),
    );

    row
}

fn show_prefix_status(
    row: &adw::ActionRow,
    status_icon: &gtk::Image,
    action_button: &gtk::Button,
    state: &AppState,
) {
    let action = PrefixAction::for_state(state);
    action_button.set_label(action.label());
    action_button.set_sensitive(state.rosemary_installed() && !state.busy());

    let (subtitle, icon_name, is_healthy) = match action {
        PrefixAction::InstallDarwinBase => (
            tr!("Darwin base not installed").to_owned(),
            "dialog-warning-symbolic",
            false,
        ),
        PrefixAction::UpdateDarwinBase => (
            tr!(
                "Darwin base {newer_darwin_base} is available, it installs when you play",
                newer_darwin_base = state.newer_darwin_base()
            ),
            "software-update-available-symbolic",
            true,
        ),
        PrefixAction::RepairPrefix => (
            tr!("Darwin base installed").to_owned(),
            "object-select-symbolic",
            true,
        ),
    };
    row.set_subtitle(&subtitle);
    status_icon.set_icon_name(Some(icon_name));
    if is_healthy {
        status_icon.remove_css_class("warning");
        status_icon.add_css_class("success");
    } else {
        status_icon.remove_css_class("success");
        status_icon.add_css_class("warning");
    }
}
