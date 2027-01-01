mod clients;
mod footer;
mod frame_rate;
mod tour;
mod welcome;

use crate::backend;
use crate::components::place_bar::Place;
use crate::components::window_buttons::{Side, window_buttons};
use crate::i18n::tr;
use crate::state::{AppState, Client};
use clients::ClientsToInstall;
use footer::Footer;
use frame_rate::FrameRate;
use gtk::glib;
use gtk::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

const WIDEST: i32 = 560;
const GAP: i32 = 14;
const PROPERTIES_THAT_DECIDE_NEXT: [&str; 3] = ["busy", "roblox-installed", "studio-installed"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Welcome,
    Clients,
    FrameRate,
    Tour,
}

impl Step {
    const ALL: [Self; 4] = [Self::Welcome, Self::Clients, Self::FrameRate, Self::Tour];

    fn name(self) -> &'static str {
        match self {
            Self::Welcome => "welcome",
            Self::Clients => "clients",
            Self::FrameRate => "frame-rate",
            Self::Tour => "tour",
        }
    }

    fn position(self) -> usize {
        Self::ALL
            .iter()
            .position(|&step| step == self)
            .unwrap_or_default()
    }

    fn next(self) -> Option<Self> {
        Self::ALL.get(self.position() + 1).copied()
    }

    fn previous(self) -> Option<Self> {
        Self::ALL.get(self.position().checked_sub(1)?).copied()
    }
}

struct Onboarding {
    state: AppState,
    step: Cell<Step>,
    pages: gtk::Stack,
    clients: ClientsToInstall,
    frame_rate: FrameRate,
    footer: Footer,
}

pub fn onboarding_page(
    state: &AppState,
    window: &impl IsA<gtk::Window>,
    places: &[Place],
) -> gtk::Box {
    let clients = ClientsToInstall::new(state);
    let frame_rate = FrameRate::new(state);
    let pages = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::SlideLeftRight)
        .vexpand(true)
        .build();
    pages.add_named(&step_page(&welcome::welcome()), Some(Step::Welcome.name()));
    pages.add_named(&step_page(&clients.widget), Some(Step::Clients.name()));
    pages.add_named(&step_page(&frame_rate.widget), Some(Step::FrameRate.name()));
    pages.add_named(&step_page(&tour::tour(places)), Some(Step::Tour.name()));

    let onboarding = Rc::new(Onboarding {
        state: state.clone(),
        step: Cell::new(Step::Welcome),
        pages,
        clients,
        frame_rate,
        footer: Footer::new(state),
    });
    onboarding.connect();

    let page = gtk::Box::new(gtk::Orientation::Vertical, 0);
    page.append(&title_bar(window));
    page.append(&onboarding.pages);
    page.append(&onboarding.footer.widget);
    page
}

fn title_bar(window: &impl IsA<gtk::Window>) -> gtk::WindowHandle {
    let bar = gtk::Box::builder().css_classes(["title-bar"]).build();
    bar.append(&window_buttons(window, Side::Start));
    bar.append(&gtk::Box::builder().hexpand(true).build());
    bar.append(&window_buttons(window, Side::End));
    gtk::WindowHandle::builder().child(&bar).build()
}

fn step_page(content: &gtk::Box) -> gtk::ScrolledWindow {
    content.add_css_class("page-boxes");
    content.set_spacing(GAP);
    content.set_valign(gtk::Align::Center);
    let clamp = adw::Clamp::builder()
        .maximum_size(WIDEST)
        .tightening_threshold(WIDEST)
        .child(content)
        .build();
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&clamp)
        .build()
}

fn explained(title: &str, explanation: &str) -> gtk::Box {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    for (text, style) in [(title, "title-1"), (explanation, "dimmed")] {
        content.append(
            &gtk::Label::builder()
                .label(text)
                .css_classes([style])
                .wrap(true)
                .xalign(0.0)
                .build(),
        );
    }
    content
}

impl Onboarding {
    fn connect(self: &Rc<Self>) {
        self.footer.next.connect_clicked(glib::clone!(
            #[weak(rename_to = onboarding)]
            self,
            move |_| onboarding.go_on()
        ));
        self.footer.back.connect_clicked(glib::clone!(
            #[weak(rename_to = onboarding)]
            self,
            move |_| {
                if let Some(previous) = onboarding.previous_step() {
                    onboarding.show(previous);
                }
            }
        ));
        self.footer.skip.connect_clicked(glib::clone!(
            #[strong(rename_to = onboarding)]
            self,
            move |_| onboarding.state.set_onboarded(true)
        ));
        self.clients.connect_changed(glib::clone!(
            #[weak(rename_to = onboarding)]
            self,
            move || onboarding.show(onboarding.step.get())
        ));
        self.state.follow_properties(
            &PROPERTIES_THAT_DECIDE_NEXT,
            glib::clone!(
                #[weak(rename_to = onboarding)]
                self,
                move |_| onboarding.show(onboarding.step.get())
            ),
        );
    }

    fn show(&self, step: Step) {
        self.step.set(step);
        self.pages.set_visible_child_name(step.name());
        self.footer.next.set_label(self.next_label(step));
        self.footer.back.set_visible(step != Step::Welcome);
        self.footer.skip.set_visible(step == Step::Welcome);
    }

    fn next_label(&self, step: Step) -> &'static str {
        match step {
            Step::Welcome => tr!("Get started"),
            Step::Clients if self.will_install() => tr!("Install"),
            Step::Clients | Step::FrameRate => tr!("Continue"),
            Step::Tour => tr!("Done"),
        }
    }

    fn will_install(&self) -> bool {
        !self.state.busy() && !self.clients.missing(&self.state).is_empty()
    }

    fn is_needed(&self, step: Step) -> bool {
        step != Step::FrameRate || self.clients.includes(Client::Player)
    }

    fn next_step(&self) -> Option<Step> {
        std::iter::successors(self.step.get().next(), |step| step.next())
            .find(|&step| self.is_needed(step))
    }

    fn previous_step(&self) -> Option<Step> {
        std::iter::successors(self.step.get().previous(), |step| step.previous())
            .find(|&step| self.is_needed(step))
    }

    fn go_on(&self) {
        let step = self.step.get();
        if step == Step::FrameRate && !self.frame_rate.is_valid() {
            return;
        }
        if step == Step::Clients && self.will_install() {
            let missing = self.clients.missing(&self.state);
            self.state.set_selected_client(missing[0]);
            backend::install_all(&self.state, missing);
        }
        match self.next_step() {
            Some(next) => self.show(next),
            None => self.state.set_onboarded(true),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_steps_lead_from_the_welcome_to_the_tour_and_back() {
        assert_eq!(Step::Welcome.previous(), None);
        assert_eq!(Step::Welcome.next(), Some(Step::Clients));
        assert_eq!(Step::Clients.next(), Some(Step::FrameRate));
        assert_eq!(Step::Tour.previous(), Some(Step::FrameRate));
        assert_eq!(Step::Tour.next(), None);
    }
}
