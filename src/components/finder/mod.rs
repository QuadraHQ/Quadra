mod entries;
mod matches;
mod places;
mod settings;

use crate::i18n::tr;
use crate::state::AppState;
use adw::prelude::*;
use entries::entries;
use gtk::{gdk, glib, pango};
use matches::{Entry, Group, matching};
pub use places::Places;
use std::cell::RefCell;
use std::rc::Rc;

const WIDTH: i32 = 620;
const TALLEST_RESULTS: i32 = 440;

struct Finder {
    dialog: adw::Dialog,
    results: gtk::ListBox,
    entries: Vec<Entry>,
    shown: RefCell<Vec<Entry>>,
}

pub fn show_finder(window: &impl IsA<gtk::Widget>, state: &AppState, places: &Places) {
    let field = gtk::SearchEntry::builder()
        .placeholder_text(tr!("Search games, settings and actions"))
        .css_classes(["finder-field"])
        .search_delay(0)
        .build();
    let results = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::Single)
        .css_classes(["finder-list"])
        .build();
    results.set_placeholder(Some(
        &gtk::Label::builder()
            .label(tr!("Nothing matches. Try a game, a setting or an action."))
            .css_classes(["dim-label"])
            .xalign(0.0)
            .wrap(true)
            .margin_start(20)
            .margin_end(20)
            .margin_top(9)
            .margin_bottom(9)
            .build(),
    ));
    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .max_content_height(TALLEST_RESULTS)
        .child(&results)
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.append(&field);
    content.append(&scroller);
    let dialog = adw::Dialog::builder()
        .title(tr!("Search"))
        .content_width(WIDTH)
        .child(&content)
        .focus_widget(&field)
        .build();

    let finder = Rc::new(Finder {
        entries: entries(state, places, window.upcast_ref()),
        dialog: dialog.clone(),
        results,
        shown: RefCell::default(),
    });
    finder.results.set_header_func(glib::clone!(
        #[weak]
        finder,
        move |row, _| row.set_header(finder.title_above(row).as_ref())
    ));
    finder.show("");
    finder.results.connect_row_activated(glib::clone!(
        #[weak]
        finder,
        move |_, row| finder.choose(row.index())
    ));
    field.connect_stop_search(glib::clone!(
        #[weak]
        dialog,
        move |_| {
            dialog.close();
        }
    ));
    field.connect_activate(glib::clone!(
        #[weak]
        finder,
        move |_| {
            if let Some(row) = finder.results.selected_row() {
                finder.choose(row.index());
            }
        }
    ));
    field.add_controller(moving_keys(&finder));
    field.connect_search_changed(move |field| finder.show(&field.text()));
    dialog.present(Some(window));
}

fn moving_keys(finder: &Rc<Finder>) -> gtk::EventControllerKey {
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(glib::clone!(
        #[weak]
        finder,
        #[upgrade_or]
        glib::Propagation::Proceed,
        move |_, key, _, _| {
            match key {
                gdk::Key::Up => finder.select_beside(-1),
                gdk::Key::Down => finder.select_beside(1),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        }
    ));
    keys
}

impl Finder {
    fn show(&self, query: &str) {
        let shown: Vec<Entry> = matching(&self.entries, query)
            .into_iter()
            .cloned()
            .collect();
        self.results.remove_all();
        let rows: Vec<gtk::Box> = shown.iter().map(result).collect();
        self.shown.replace(shown);
        for row in rows {
            self.results.append(&row);
        }
        self.results
            .select_row(self.results.row_at_index(0).as_ref());
    }

    fn title_above(&self, row: &gtk::ListBoxRow) -> Option<gtk::Label> {
        let shown = self.shown.borrow();
        let position = usize::try_from(row.index()).ok()?;
        let group = shown.get(position)?.group;
        let starts_group = position == 0 || shown[position - 1].group != group;
        starts_group.then(|| group_title(group))
    }

    fn choose(&self, position: i32) {
        let choose = usize::try_from(position)
            .ok()
            .and_then(|position| Some(self.shown.borrow().get(position)?.choose.clone()));
        if let Some(choose) = choose {
            self.dialog.close();
            choose();
        }
    }

    fn select_beside(&self, step: i32) {
        let count = self.shown.borrow().len() as i32;
        if count == 0 {
            return;
        }
        let selected = self.results.selected_row().map_or(0, |row| row.index());
        let row = self
            .results
            .row_at_index((selected + step).rem_euclid(count));
        self.results.select_row(row.as_ref());
        let viewport = self
            .results
            .ancestor(gtk::Viewport::static_type())
            .and_downcast::<gtk::Viewport>();
        if let (Some(viewport), Some(row)) = (viewport, row) {
            viewport.scroll_to(&row, None);
        }
    }
}

fn result(entry: &Entry) -> gtk::Box {
    let label = gtk::Label::builder()
        .label(&entry.label)
        .ellipsize(pango::EllipsizeMode::End)
        .xalign(0.0)
        .hexpand(true)
        .build();
    let detail = gtk::Label::builder()
        .label(&entry.detail)
        .css_classes(["dim-label"])
        .build();
    let content = gtk::Box::builder().spacing(10).build();
    content.append(&label);
    content.append(&detail);
    content
}

fn group_title(group: Group) -> gtk::Label {
    gtk::Label::builder()
        .label(group.title())
        .css_classes(["finder-group"])
        .xalign(0.0)
        .build()
}
