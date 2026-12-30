use crate::utils::scroll_into_view_once_shown;
use gtk::glib;
use gtk::prelude::*;

const WHEEL_STEP: f64 = 48.0;

#[derive(Clone)]
pub struct PageParts {
    pub header: gtk::Widget,
    pub content: gtk::Widget,
}

pub struct Tab {
    name: &'static str,
    title: &'static str,
    content: gtk::Widget,
}

impl Tab {
    pub fn new(name: &'static str, title: &'static str, content: &impl IsA<gtk::Widget>) -> Self {
        Self {
            name,
            title,
            content: content.clone().upcast(),
        }
    }
}

pub struct TabbedPage {
    pub parts: PageParts,
    pub stack: adw::ViewStack,
}

pub fn page_title(title: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(title)
        .halign(gtk::Align::Start)
        .css_classes(["page-title"])
        .build()
}

pub fn tabbed_page(title: &str, tabs: Vec<Tab>) -> TabbedPage {
    let stack = adw::ViewStack::builder()
        .vexpand(true)
        .hexpand(true)
        .build();
    let buttons = gtk::Box::builder()
        .spacing(4)
        .valign(gtk::Align::Center)
        .build();
    let mut first: Option<gtk::ToggleButton> = None;
    for tab in tabs {
        let page = stack.add_titled(&tab.content, Some(tab.name), tab.title);
        let button = tab_button(&stack, &tab);
        button.set_group(first.as_ref());
        first.get_or_insert_with(|| button.clone());
        page.bind_property("visible", &button, "visible")
            .sync_create()
            .build();
        buttons.append(&button);
    }
    let scroller = gtk::ScrolledWindow::builder()
        .vscrollbar_policy(gtk::PolicyType::Never)
        .hscrollbar_policy(gtk::PolicyType::External)
        .hexpand(true)
        .child(&buttons)
        .build();
    scroll_sideways_with_wheel(&scroller);

    let header = gtk::Box::builder()
        .spacing(16)
        .valign(gtk::Align::Center)
        .build();
    header.append(&page_title(title));
    header.append(&scroller);
    let parts = PageParts {
        header: header.upcast(),
        content: stack.clone().upcast(),
    };
    TabbedPage { parts, stack }
}

fn scroll_sideways_with_wheel(scroller: &gtk::ScrolledWindow) {
    let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
    let sideways = scroller.hadjustment();
    wheel.connect_scroll(move |_, _, down| {
        sideways.set_value(sideways.value() + down * WHEEL_STEP);
        glib::Propagation::Stop
    });
    scroller.add_controller(wheel);
}

fn tab_button(stack: &adw::ViewStack, tab: &Tab) -> gtk::ToggleButton {
    let button = gtk::ToggleButton::builder()
        .label(tab.title)
        .css_classes(["tab"])
        .build();
    let name = tab.name;
    let show = glib::clone!(
        #[weak]
        button,
        move |stack: &adw::ViewStack| {
            button.set_active(stack.visible_child_name().as_deref() == Some(name));
        }
    );
    show(stack);
    stack.connect_visible_child_name_notify(show);
    button.connect_toggled(glib::clone!(
        #[weak]
        stack,
        move |button| {
            if button.is_active() {
                stack.set_visible_child_name(name);
                scroll_into_view_once_shown(button);
            }
        }
    ));
    button
}
