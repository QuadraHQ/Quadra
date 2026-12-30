use adw::prelude::*;

const GAP: i32 = 14;
const WIDEST: i32 = 1800;
const WIDEST_SINGLE_COLUMN: i32 = 720;
const TWO_COLUMNS_FROM: f64 = 760.0;
const PADDING: i32 = 16;
const NARROW_PADDING: i32 = 12;

pub struct PagePadding {
    pub sides: i32,
    pub bottom: i32,
}

pub fn page_padding(width: i32) -> PagePadding {
    let (padding, widest) = if f64::from(width) <= TWO_COLUMNS_FROM {
        (NARROW_PADDING, WIDEST_SINGLE_COLUMN)
    } else {
        (PADDING, WIDEST)
    };
    PagePadding {
        sides: padding.max((width - widest) / 2),
        bottom: padding,
    }
}

pub fn halves<L, R>(left: &[L], right: &[R]) -> gtk::Box
where
    L: IsA<gtk::Widget>,
    R: IsA<gtk::Widget>,
{
    let halves = gtk::Box::builder()
        .homogeneous(true)
        .spacing(GAP)
        .css_classes(["halves"])
        .build();
    halves.append(&column(left));
    halves.append(&column(right));
    halves.set_vexpand(false);
    halves
}

pub fn alternating(groups: &[adw::PreferencesGroup]) -> gtk::Box {
    let on_the = |side: usize| -> Vec<adw::PreferencesGroup> {
        groups.iter().skip(side).step_by(2).cloned().collect()
    };
    halves(&on_the(0), &on_the(1))
}

fn column<W: IsA<gtk::Widget>>(groups: &[W]) -> gtk::Box {
    let column = gtk::Box::new(gtk::Orientation::Vertical, GAP);
    for group in groups {
        column.append(group);
    }
    if let Some(last) = groups.last() {
        last.set_vexpand(true);
    }
    column
}

pub fn boxes_page<W: IsA<gtk::Widget>>(parts: &[W]) -> adw::BreakpointBin {
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(GAP)
        .margin_bottom(PADDING)
        .margin_start(PADDING)
        .margin_end(PADDING)
        .css_classes(["page-boxes"])
        .build();
    for part in parts {
        content.append(part);
    }
    let clamp = adw::Clamp::builder()
        .maximum_size(WIDEST + 2 * PADDING)
        .tightening_threshold(WIDEST + 2 * PADDING)
        .child(&content)
        .build();
    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&clamp)
        .build();
    let page = adw::BreakpointBin::builder()
        .width_request(320)
        .height_request(1)
        .child(&scroller)
        .vexpand(true)
        .build();
    page.add_breakpoint(single_column_when_narrow(&content, &clamp));
    page
}

fn single_column_when_narrow(content: &gtk::Box, clamp: &adw::Clamp) -> adw::Breakpoint {
    let breakpoint = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
        adw::BreakpointConditionLengthType::MaxWidth,
        TWO_COLUMNS_FROM,
        adw::LengthUnit::Px,
    ));
    breakpoint.add_setter(
        clamp,
        "maximum-size",
        Some(&(WIDEST_SINGLE_COLUMN + 2 * NARROW_PADDING).to_value()),
    );
    for side in ["margin-start", "margin-end", "margin-bottom"] {
        breakpoint.add_setter(content, side, Some(&NARROW_PADDING.to_value()));
    }
    for halves in halves_in(content.upcast_ref()) {
        breakpoint.add_setter(
            &halves,
            "orientation",
            Some(&gtk::Orientation::Vertical.to_value()),
        );
        breakpoint.add_setter(&halves, "homogeneous", Some(&false.to_value()));
    }
    breakpoint
}

fn halves_in(widget: &gtk::Widget) -> Vec<gtk::Widget> {
    let mut found = Vec::new();
    if widget.has_css_class("halves") {
        found.push(widget.clone());
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        found.extend(halves_in(&current));
        child = current.next_sibling();
    }
    found
}
