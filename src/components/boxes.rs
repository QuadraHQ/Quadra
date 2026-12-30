use adw::prelude::*;

const GAP: i32 = 14;
const WIDEST: i32 = 1240;
const WIDEST_SINGLE_COLUMN: i32 = 720;
const TWO_COLUMNS_FROM: f64 = 760.0;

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

pub fn fold(label: &str, content: &impl IsA<gtk::Widget>) -> gtk::Box {
    let arrow = gtk::Image::builder().pixel_size(12).build();
    let title = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    title.append(&arrow);
    title.append(&gtk::Label::new(Some(label)));
    let toggle = gtk::ToggleButton::builder()
        .child(&title)
        .css_classes(["quiet"])
        .halign(gtk::Align::Start)
        .build();
    let revealer = gtk::Revealer::builder().child(content).build();
    toggle
        .bind_property("active", &revealer, "reveal-child")
        .sync_create()
        .build();
    toggle
        .bind_property("active", &arrow, "icon-name")
        .transform_to(|_, is_open: bool| {
            Some(if is_open {
                "quadra-caret-up-symbolic"
            } else {
                "quadra-caret-down-symbolic"
            })
        })
        .sync_create()
        .build();

    let fold = gtk::Box::new(gtk::Orientation::Vertical, GAP);
    fold.append(&toggle);
    fold.append(&revealer);
    fold
}

pub fn open_fold_around(widget: &gtk::Widget) {
    let revealer = widget
        .ancestor(gtk::Revealer::static_type())
        .and_downcast::<gtk::Revealer>();
    let toggle = revealer
        .and_then(|revealer| revealer.prev_sibling())
        .and_downcast::<gtk::ToggleButton>();
    if let Some(toggle) = toggle {
        toggle.set_active(true);
    }
}

pub fn boxes_page<W: IsA<gtk::Widget>>(parts: &[W]) -> gtk::ScrolledWindow {
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(GAP)
        .margin_top(4)
        .margin_bottom(28)
        .margin_start(28)
        .margin_end(28)
        .css_classes(["page-boxes"])
        .build();
    for part in parts {
        content.append(part);
    }
    let clamp = adw::Clamp::builder()
        .maximum_size(WIDEST + 56)
        .tightening_threshold(WIDEST + 56)
        .child(&content)
        .build();
    let responsive = adw::BreakpointBin::builder()
        .width_request(320)
        .height_request(1)
        .child(&clamp)
        .build();
    responsive.add_breakpoint(single_column_when_narrow(&content, &clamp));

    let viewport = gtk::Viewport::builder()
        .vscroll_policy(gtk::ScrollablePolicy::Natural)
        .child(&responsive)
        .build();
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&viewport)
        .vexpand(true)
        .build()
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
        Some(&(WIDEST_SINGLE_COLUMN + 32).to_value()),
    );
    for side in ["margin-start", "margin-end"] {
        breakpoint.add_setter(content, side, Some(&16.to_value()));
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
