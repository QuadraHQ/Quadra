use crate::i18n::tr;
use crate::state::{AppState, Client};
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::rc::Rc;

const EMPTY_PAGE: &str = "empty";
const LOG_PAGE: &str = "log";
const DISTANCE_THAT_STILL_COUNTS_AS_BOTTOM: f64 = 32.0;

#[derive(Clone)]
struct LiveLog {
    pages: gtk::Stack,
    buffer: gtk::TextBuffer,
}

impl LiveLog {
    fn new() -> Self {
        let buffer = gtk::TextBuffer::new(None);

        let text_view = gtk::TextView::builder()
            .buffer(&buffer)
            .editable(false)
            .cursor_visible(false)
            .monospace(true)
            .wrap_mode(gtk::WrapMode::WordChar)
            .top_margin(12)
            .bottom_margin(12)
            .left_margin(12)
            .right_margin(12)
            .build();

        let scrolled_window = gtk::ScrolledWindow::builder()
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&text_view)
            .vexpand(true)
            .build();
        stay_at_bottom(&scrolled_window.vadjustment());

        let empty_page = adw::StatusPage::builder()
            .icon_name("utilities-terminal-symbolic")
            .title(tr!("No Logs Yet"))
            .description(tr!("Roblox's output shows up here while it runs."))
            .build();

        let pages = gtk::Stack::new();
        pages.add_named(&empty_page, Some(EMPTY_PAGE));
        pages.add_named(&scrolled_window, Some(LOG_PAGE));

        Self { pages, buffer }
    }

    fn replace(&self, text: &str) {
        self.buffer.set_text(text);
        self.show_matching_page();
    }

    fn append(&self, text: &str) {
        self.buffer.insert(&mut self.buffer.end_iter(), text);
        self.show_matching_page();
    }

    fn show_matching_page(&self) {
        let page = if self.buffer.char_count() == 0 {
            EMPTY_PAGE
        } else {
            LOG_PAGE
        };
        self.pages.set_visible_child_name(page);
    }
}

fn stay_at_bottom(position: &gtk::Adjustment) {
    let is_at_bottom = Rc::new(Cell::new(true));
    position.connect_value_changed(glib::clone!(
        #[strong]
        is_at_bottom,
        move |position| {
            let distance_from_bottom = position.upper() - (position.value() + position.page_size());
            is_at_bottom.set(distance_from_bottom <= DISTANCE_THAT_STILL_COUNTS_AS_BOTTOM);
        }
    ));
    position.connect_changed(move |position| {
        if is_at_bottom.get() {
            scroll_to_bottom_after_layout(position);
        }
    });
}

fn scroll_to_bottom_after_layout(position: &gtk::Adjustment) {
    glib::idle_add_local_once(glib::clone!(
        #[weak]
        position,
        move || {
            let has_been_laid_out = position.page_size() > 0.0;
            if has_been_laid_out {
                position.set_value(position.upper());
            }
        }
    ));
}

pub fn logs_dialog(state: &AppState, client: Client) -> adw::Dialog {
    let live_log = LiveLog::new();
    live_log.replace(&state.log(client));

    let appended = state.connect_log_appended(glib::clone!(
        #[strong]
        live_log,
        move |_, appended_client, text| {
            if appended_client == client {
                live_log.append(text);
            }
        }
    ));
    let cleared = state.connect_log_cleared(glib::clone!(
        #[strong]
        live_log,
        move |_, cleared_client| {
            if cleared_client == client {
                live_log.replace("");
            }
        }
    ));

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&adw::HeaderBar::new());
    toolbar_view.set_content(Some(&live_log.pages));

    let dialog = adw::Dialog::builder()
        .title(tr!("Logs"))
        .content_width(720)
        .content_height(480)
        .child(&toolbar_view)
        .build();

    let handlers = Cell::new(Some([appended, cleared]));
    dialog.connect_closed(glib::clone!(
        #[strong]
        state,
        move |_| {
            for handler in handlers.take().into_iter().flatten() {
                state.disconnect(handler);
            }
        }
    ));

    dialog
}
