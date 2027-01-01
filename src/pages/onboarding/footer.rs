use super::{GAP, WIDEST};
use crate::components::buttons::text_button;
use crate::components::roblox_status::{PROPERTIES_THAT_DECIDE_STATUS, status_text};
use crate::i18n::tr;
use crate::state::AppState;
use gtk::prelude::*;
use gtk::{glib, pango};

pub struct Footer {
    pub widget: adw::Clamp,
    pub back: gtk::Button,
    pub skip: gtk::Button,
    pub next: gtk::Button,
}

impl Footer {
    pub fn new(state: &AppState) -> Self {
        let back = text_button(tr!("Back"));
        let skip = text_button(tr!("Skip setup"));
        let next = text_button(tr!("Get started"));
        next.add_css_class("suggested-action");
        let same_size = gtk::SizeGroup::new(gtk::SizeGroupMode::Both);
        for button in [&back, &skip, &next] {
            same_size.add_widget(button);
        }

        let buttons = gtk::Box::builder().spacing(10).build();
        buttons.append(&back);
        buttons.append(&skip);
        buttons.append(&gtk::Box::builder().hexpand(true).build());
        buttons.append(&next);

        let content = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(GAP)
            .margin_top(GAP)
            .css_classes(["page-boxes"])
            .build();
        content.append(&progress(state));
        content.append(&buttons);
        let widget = adw::Clamp::builder()
            .maximum_size(WIDEST)
            .tightening_threshold(WIDEST)
            .child(&content)
            .build();
        Self {
            widget,
            back,
            skip,
            next,
        }
    }
}

fn progress(state: &AppState) -> gtk::Box {
    let status = gtk::Label::builder()
        .css_classes(["dimmed"])
        .ellipsize(pango::EllipsizeMode::End)
        .xalign(0.0)
        .build();
    let bar = gtk::ProgressBar::new();
    let progress = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(6)
        .build();
    progress.append(&status);
    progress.append(&bar);
    state.follow_properties(
        &PROPERTIES_THAT_DECIDE_STATUS,
        glib::clone!(
            #[weak]
            progress,
            #[weak]
            status,
            #[weak]
            bar,
            move |state| {
                progress.set_visible(state.busy());
                status.set_label(&status_text(state, state.current_client()));
                bar.set_fraction(state.task_progress());
            }
        ),
    );
    progress
}
