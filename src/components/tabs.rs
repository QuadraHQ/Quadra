use super::page_title::PageTitle;
use crate::utils::scroll_into_view_once_shown;
use adw::prelude::*;
use gtk::glib;

const WHEEL_STEP: f64 = 48.0;
const LIST_WIDTH: i32 = 200;
const LIST_FITS_BESIDE_FROM: f64 = 600.0;

#[derive(Clone)]
pub struct PageParts {
    pub header: gtk::Widget,
    pub content: gtk::Widget,
}

pub struct Tab {
    name: String,
    title: &'static str,
    heading: Option<String>,
    icon: gtk::Image,
    content: gtk::Widget,
    above: Option<gtk::Widget>,
}

impl Tab {
    pub fn new(
        name: &str,
        title: &'static str,
        icon: gtk::Image,
        content: &impl IsA<gtk::Widget>,
    ) -> Self {
        Self {
            name: name.to_owned(),
            title,
            heading: None,
            icon,
            content: content.clone().upcast(),
            above: None,
        }
    }

    pub fn headed(mut self, heading: &str) -> Self {
        self.heading = Some(heading.to_owned());
        self
    }

    pub fn put_below(&mut self, widget: &impl IsA<gtk::Widget>) {
        self.above = Some(widget.clone().upcast());
    }
}

pub struct TabbedPage {
    pub parts: PageParts,
    pub stack: adw::ViewStack,
}

pub fn tabbed_page(title: &str, tabs: Vec<Tab>) -> TabbedPage {
    let stack = adw::ViewStack::builder()
        .vexpand(true)
        .hexpand(true)
        .build();
    let buttons = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(4)
        .css_classes(["tab-list"])
        .build();
    let mut first: Option<gtk::ToggleButton> = None;
    let heading = PageTitle::new(title);
    let mut between_tabs = None;
    for tab in tabs {
        let shown_title = tab.heading.as_deref().unwrap_or(tab.title);
        let page = stack.add_titled(&tab.content, Some(&tab.name), shown_title);
        show_heading_with(&stack, &tab, &heading, title);
        if let Some(above) = &tab.above {
            above.add_css_class("between-tabs");
            between_tabs = Some(BetweenTabs {
                widget: above.clone(),
                tab_before: buttons.last_child(),
            });
            buttons.append(above);
        }
        let button = tab_button(&stack, &tab);
        button.set_group(first.as_ref());
        first.get_or_insert_with(|| button.clone());
        page.bind_property("visible", &button, "visible")
            .sync_create()
            .build();
        buttons.append(&button);
    }
    let list = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .width_request(LIST_WIDTH)
        .child(&buttons)
        .build();
    scroll_sideways_with_wheel(&list);

    let beside_each_other = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    beside_each_other.append(&list);
    beside_each_other.append(&stack);
    let content = adw::BreakpointBin::builder()
        .width_request(320)
        .height_request(1)
        .child(&beside_each_other)
        .build();
    let narrow = list_on_top_when_narrow(&beside_each_other, &list, &buttons);
    if let Some(between_tabs) = between_tabs {
        between_tabs.move_above_list_when(&narrow, &beside_each_other, &buttons);
    }
    content.add_breakpoint(narrow);

    let parts = PageParts {
        header: heading.upcast(),
        content: content.upcast(),
    };
    TabbedPage { parts, stack }
}

struct BetweenTabs {
    widget: gtk::Widget,
    tab_before: Option<gtk::Widget>,
}

impl BetweenTabs {
    fn move_above_list_when(self, narrow: &adw::Breakpoint, page: &gtk::Box, buttons: &gtk::Box) {
        let Self { widget, tab_before } = self;
        narrow.connect_apply(glib::clone!(
            #[weak]
            page,
            #[weak]
            buttons,
            #[strong]
            widget,
            move |_| {
                buttons.remove(&widget);
                page.prepend(&widget);
            }
        ));
        narrow.connect_unapply(glib::clone!(
            #[weak]
            page,
            #[weak]
            buttons,
            move |_| {
                page.remove(&widget);
                buttons.insert_child_after(&widget, tab_before.as_ref());
            }
        ));
    }
}

fn show_heading_with(stack: &adw::ViewStack, tab: &Tab, heading: &PageTitle, page_title: &str) {
    let name = tab.name.clone();
    let text = tab.heading.clone().unwrap_or_else(|| page_title.to_owned());
    let show = glib::clone!(
        #[weak]
        heading,
        move |stack: &adw::ViewStack| {
            if stack.visible_child_name().as_deref() == Some(&name) {
                heading.set_title(&text);
            }
        }
    );
    show(stack);
    stack.connect_visible_child_name_notify(show);
}

fn list_on_top_when_narrow(
    page: &gtk::Box,
    list: &gtk::ScrolledWindow,
    buttons: &gtk::Box,
) -> adw::Breakpoint {
    let breakpoint = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
        adw::BreakpointConditionLengthType::MaxWidth,
        LIST_FITS_BESIDE_FROM,
        adw::LengthUnit::Px,
    ));
    let (down, across) = (gtk::Orientation::Vertical, gtk::Orientation::Horizontal);
    breakpoint.add_setter(page, "orientation", Some(&down.to_value()));
    breakpoint.add_setter(buttons, "orientation", Some(&across.to_value()));
    breakpoint.add_setter(
        buttons,
        "css-classes",
        Some(&["tab-list", "on-top"].to_value()),
    );
    breakpoint.add_setter(list, "width-request", Some(&(-1).to_value()));
    breakpoint.add_setter(
        list,
        "hscrollbar-policy",
        Some(&gtk::PolicyType::External.to_value()),
    );
    breakpoint.add_setter(
        list,
        "vscrollbar-policy",
        Some(&gtk::PolicyType::Never.to_value()),
    );
    breakpoint
}

fn scroll_sideways_with_wheel(list: &gtk::ScrolledWindow) {
    let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
    wheel.connect_scroll(glib::clone!(
        #[weak]
        list,
        #[upgrade_or]
        glib::Propagation::Proceed,
        move |_, _, down| {
            if list.hscrollbar_policy() == gtk::PolicyType::Never {
                return glib::Propagation::Proceed;
            }
            let sideways = list.hadjustment();
            sideways.set_value(sideways.value() + down * WHEEL_STEP);
            glib::Propagation::Stop
        }
    ));
    list.add_controller(wheel);
}

fn tab_button(stack: &adw::ViewStack, tab: &Tab) -> gtk::ToggleButton {
    let content = gtk::Box::builder().spacing(10).build();
    content.append(&tab.icon);
    content.append(&gtk::Label::new(Some(tab.title)));
    let button = gtk::ToggleButton::builder()
        .child(&content)
        .css_classes(["tab"])
        .build();
    button.update_property(&[gtk::accessible::Property::Label(tab.title)]);
    let name = tab.name.clone();
    let show = glib::clone!(
        #[weak]
        button,
        #[strong]
        name,
        move |stack: &adw::ViewStack| {
            button.set_active(stack.visible_child_name().as_deref() == Some(&name));
        }
    );
    show(stack);
    stack.connect_visible_child_name_notify(show);
    button.connect_toggled(glib::clone!(
        #[weak]
        stack,
        move |button| {
            if button.is_active() {
                stack.set_visible_child_name(&name);
                scroll_into_view_once_shown(button);
            }
        }
    ));
    button
}
