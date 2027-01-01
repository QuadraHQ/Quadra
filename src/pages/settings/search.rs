//! Search across the settings pages.
//!
//! Typing hides rows and groups that don't match, in every visible tab, and
//! moves to the first tab with a match. Rows keep their own `visible`
//! bindings, so each widget's visibility is remembered when a search starts
//! and put back when it ends.

use crate::i18n::tr;
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::rc::Rc;

struct Row {
    widget: gtk::Widget,
    was_visible: bool,
    text: String,
}

struct Group {
    widget: gtk::Widget,
    was_visible: bool,
    title: String,
    page: String,
    rows: Vec<Row>,
}

type Snapshot = Rc<RefCell<Option<Vec<Group>>>>;

pub fn search_entry(stack: &adw::ViewStack) -> gtk::Box {
    let entry = gtk::SearchEntry::builder()
        .placeholder_text(tr!("Search settings"))
        .margin_top(8)
        .margin_bottom(4)
        .margin_start(12)
        .margin_end(12)
        .build();
    let nothing_found = gtk::Label::builder()
        .css_classes(["dim-label"])
        .margin_bottom(8)
        .visible(false)
        .build();

    let snapshot: Snapshot = Rc::default();
    entry.connect_search_changed(glib::clone!(
        #[weak]
        stack,
        #[weak]
        nothing_found,
        #[strong]
        snapshot,
        move |entry| search(&stack, &snapshot, &nothing_found, &entry.text())
    ));
    entry.connect_stop_search(|entry| entry.set_text(""));

    let bar = gtk::Box::new(gtk::Orientation::Vertical, 0);
    bar.append(&entry);
    bar.append(&nothing_found);

    let focus = gtk::ShortcutController::new();
    focus.set_scope(gtk::ShortcutScope::Global);
    focus.add_shortcut(gtk::Shortcut::new(
        gtk::ShortcutTrigger::parse_string("<Control>f"),
        Some(gtk::CallbackAction::new(glib::clone!(
            #[weak]
            entry,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, _| {
                if entry.is_mapped() {
                    entry.grab_focus();
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                }
            }
        ))),
    ));
    bar.add_controller(focus);
    bar
}

fn search(stack: &adw::ViewStack, snapshot: &Snapshot, nothing_found: &gtk::Label, query: &str) {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        restore(snapshot);
        nothing_found.set_visible(false);
        return;
    }
    if snapshot.borrow().is_none() {
        snapshot.replace(Some(collect(stack)));
    }

    let mut first_match: Option<String> = None;
    let mut current_page_matches = false;
    let current_page = stack.visible_child_name().map(|name| name.to_string());
    if let Some(groups) = snapshot.borrow().as_ref() {
        for group in groups {
            let whole_group = group.title.contains(&query);
            let mut any_row = false;
            for row in &group.rows {
                let shown = row.was_visible && (whole_group || row.text.contains(&query));
                any_row |= shown;
                row.widget.set_visible(shown);
            }
            let group_shown =
                group.was_visible && (any_row || (whole_group && group.rows.is_empty()));
            group.widget.set_visible(group_shown);
            if group_shown {
                first_match.get_or_insert_with(|| group.page.clone());
                current_page_matches |= current_page.as_deref() == Some(group.page.as_str());
            }
        }
    }

    match first_match {
        Some(page) => {
            nothing_found.set_visible(false);
            if !current_page_matches {
                stack.set_visible_child_name(&page);
            }
        }
        None => {
            nothing_found.set_label(&tr!("No settings match “{query}”", query = query));
            nothing_found.set_visible(true);
        }
    }
}

fn restore(snapshot: &Snapshot) {
    if let Some(groups) = snapshot.take() {
        for group in groups {
            group.widget.set_visible(group.was_visible);
            for row in group.rows {
                row.widget.set_visible(row.was_visible);
            }
        }
    }
}

fn collect(stack: &adw::ViewStack) -> Vec<Group> {
    let mut groups = Vec::new();
    let pages = stack.pages();
    for position in 0..pages.n_items() {
        let Some(page) = pages
            .item(position)
            .and_downcast::<adw::ViewStackPage>()
            .filter(|page| page.is_visible())
        else {
            continue;
        };
        let name = page.name().map(|name| name.to_string()).unwrap_or_default();
        find_groups(&page.child(), &name, &mut groups);
    }
    groups
}

fn find_groups(widget: &gtk::Widget, page: &str, groups: &mut Vec<Group>) {
    if let Some(group) = widget.downcast_ref::<adw::PreferencesGroup>() {
        let mut rows = Vec::new();
        find_rows(widget, &mut rows);
        groups.push(Group {
            widget: widget.clone(),
            was_visible: widget.is_visible(),
            title: group.title().to_lowercase(),
            page: page.to_owned(),
            rows,
        });
        return;
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        find_groups(&current, page, groups);
        child = current.next_sibling();
    }
}

fn find_rows(widget: &gtk::Widget, rows: &mut Vec<Row>) {
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Some(row) = current.downcast_ref::<adw::PreferencesRow>() {
            let mut text = row_text(row);
            collect_nested_text(&current, &mut text);
            rows.push(Row {
                widget: current.clone(),
                was_visible: current.is_visible(),
                text: text.to_lowercase(),
            });
        } else {
            find_rows(&current, rows);
        }
        child = current.next_sibling();
    }
}

fn collect_nested_text(widget: &gtk::Widget, text: &mut String) {
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Some(row) = current.downcast_ref::<adw::PreferencesRow>() {
            text.push(' ');
            text.push_str(&row_text(row));
        }
        collect_nested_text(&current, text);
        child = current.next_sibling();
    }
}

fn row_text(row: &adw::PreferencesRow) -> String {
    let subtitle = if let Some(row) = row.downcast_ref::<adw::ActionRow>() {
        row.subtitle().unwrap_or_default().to_string()
    } else if let Some(row) = row.downcast_ref::<adw::ExpanderRow>() {
        row.subtitle().to_string()
    } else {
        String::new()
    };
    format!("{} {}", row.title(), subtitle)
}
