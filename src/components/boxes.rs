use adw::prelude::*;

const GAP: i32 = 14;
const WIDEST: i32 = 1800;
const WIDEST_WHEN_NARROW: i32 = 720;
const ROOMY_FROM: f64 = 760.0;
const PADDING: i32 = 16;
const NARROW_PADDING: i32 = 12;

pub struct PagePadding {
    pub sides: i32,
    pub bottom: i32,
}

pub fn page_padding(width: i32) -> PagePadding {
    let (padding, widest) = if f64::from(width) <= ROOMY_FROM {
        (NARROW_PADDING, WIDEST_WHEN_NARROW)
    } else {
        (PADDING, WIDEST)
    };
    PagePadding {
        sides: padding.max((width - widest) / 2),
        bottom: padding,
    }
}

pub fn column<W: IsA<gtk::Widget>>(parts: &[W]) -> gtk::Box {
    let column = gtk::Box::new(gtk::Orientation::Vertical, GAP);
    for part in parts {
        column.append(part);
    }
    column
}

pub fn boxes_page<W: IsA<gtk::Widget>>(parts: &[W]) -> gtk::ScrolledWindow {
    let content = column(parts);
    content.add_css_class("page-boxes");
    let clamp = adw::Clamp::builder()
        .maximum_size(WIDEST + 2 * PADDING)
        .tightening_threshold(WIDEST + 2 * PADDING)
        .child(&content)
        .build();
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&clamp)
        .vexpand(true)
        .build()
}
