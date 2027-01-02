use crate::backend::{self, LaunchRequest};
use crate::components::background_picture::background_picture;
use crate::components::close_roblox_dialog::confirm_closing_roblox;
use crate::components::error_dialog::show_errors_from;
use crate::components::finder::{Places, show_finder};
use crate::components::grid_backdrop::grid_backdrop;
use crate::components::launch_window::launch_window;
use crate::components::line_field_backdrop::line_field_backdrop;
use crate::components::look_fade::look_fade;
use crate::components::place_bar::{Place, bottom_bar, side_bar};
use crate::components::play_action::PlayAction;
use crate::components::scene_backdrop::scene_backdrop;
use crate::components::tabs::PageParts;
use crate::components::title_bar::{mark_over_art, title_bar};
use crate::components::tray::{TrayIcon, TrayRequest};
use crate::components::update_banner::update_banner;
use crate::i18n::{is_right_to_left, tr};
use crate::pages::games::games_page;
use crate::pages::onboarding::onboarding_page;
use crate::pages::play::{
    PROPERTIES_THAT_DECIDE_BACKDROP, covers_the_background, play_page, shown_art,
};
use crate::pages::settings::settings_page;
use crate::pages::theme::theme_page;
use crate::state::{AppState, BarPlace, Client, LaunchMode, SYSTEM_LANGUAGE};
use crate::utils::{point_at_what_is_clickable, run_after_first_frame};
use adw::{Application, ApplicationWindow, ViewStack, prelude::*};
use gtk::glib;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const PROPERTIES_THAT_DECIDE_STAYING_OPEN: [&str; 5] = [
    "busy",
    "running",
    "run-in-background",
    "launch-mode",
    "hide-launcher-while-playing",
];
const DEFAULT_SIZE: (i32, i32) = (1100, 720);
const SMALLEST_SIZE: (i32, i32) = (400, 420);
const NARROW: f64 = 759.0;
const SEARCH_LABEL_FITS_FROM: f64 = 619.0;
const PROPERTIES_THAT_DECIDE_TRAY_ICON: [&str; 2] = ["run-in-background", "launch-mode"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Play,
    Games,
    Theme,
    Settings,
}

impl Page {
    const ALL: [Self; 4] = [Self::Play, Self::Games, Self::Theme, Self::Settings];

    fn name(self) -> &'static str {
        match self {
            Self::Play => "play",
            Self::Games => "games",
            Self::Theme => "theme",
            Self::Settings => "settings",
        }
    }

    fn place(self) -> Place {
        let (title, icon) = match self {
            Self::Play => (tr!("Play"), "media-playback-start-symbolic"),
            Self::Games => (tr!("Games"), "input-gaming-symbolic"),
            Self::Theme => (tr!("Theme"), "preferences-desktop-appearance-symbolic"),
            Self::Settings => (tr!("Settings"), "emblem-system-symbolic"),
        };
        let purpose = match self {
            Self::Play => tr!("Open Roblox or Studio, or go back to a recent game"),
            Self::Games => tr!("Rejoin a server, join by link and choose a region"),
            Self::Theme => tr!("Change the colors, fonts and background"),
            Self::Settings => tr!("Change graphics, controls, mods and more"),
        };
        Place {
            name: self.name(),
            title,
            icon,
            purpose,
        }
    }
}

pub struct Quadra {
    app: Application,
    state: AppState,
    window: ApplicationWindow,
    launch_window: RefCell<ApplicationWindow>,
    fade: gtk::Overlay,
    pages: RefCell<ViewStack>,
    tray_icon: RefCell<Option<TrayIcon>>,
    launched_directly: Cell<bool>,
    quits_once_roblox_exits: Cell<bool>,
    close_when_idle: Cell<bool>,
}

impl Quadra {
    pub fn start(app: &Application, state: &AppState) -> Rc<Self> {
        gtk::Widget::set_default_direction(reading_direction(state));
        let (window, fade) = main_window(app, state);
        let pages = fill_window(&window, &fade, state);
        let quadra = Rc::new(Self {
            app: app.clone(),
            state: state.clone(),
            window,
            launch_window: RefCell::new(launch_window(app, state)),
            fade,
            pages: RefCell::new(pages),
            tray_icon: RefCell::new(None),
            launched_directly: Cell::new(false),
            quits_once_roblox_exits: Cell::new(false),
            close_when_idle: Cell::new(false),
        });

        run_after_first_frame(
            &quadra.window,
            glib::clone!(
                #[strong]
                state,
                move || backend::list_gpus(&state)
            ),
        );

        quadra.window.connect_visible_notify(glib::clone!(
            #[weak]
            quadra,
            move |_| quadra.quit_if_nothing_keeps_it_open()
        ));
        quadra.window.connect_close_request(glib::clone!(
            #[weak]
            quadra,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_| quadra.close_window()
        ));
        state.connect_running_notify(glib::clone!(
            #[weak]
            quadra,
            move |_| quadra.adjust_window_to_running_roblox()
        ));
        state.connect_properties_notify(
            &["busy"],
            glib::clone!(
                #[weak]
                quadra,
                move |state| {
                    if !state.busy() && quadra.close_when_idle.replace(false) {
                        quadra.confirm_quit();
                    }
                }
            ),
        );
        state.connect_properties_notify(
            &PROPERTIES_THAT_DECIDE_STAYING_OPEN,
            glib::clone!(
                #[weak]
                quadra,
                move |_| quadra.quit_if_nothing_keeps_it_open()
            ),
        );
        state.connect_properties_settled(
            &["language"],
            glib::clone!(
                #[weak]
                quadra,
                move |_| quadra.show_in_new_language()
            ),
        );
        state.connect_properties_settled(
            &["classic-interface"],
            glib::clone!(
                #[weak]
                quadra,
                move |_| quadra.rebuild_window()
            ),
        );
        state.follow_properties(
            &PROPERTIES_THAT_DECIDE_TRAY_ICON,
            glib::clone!(
                #[weak]
                quadra,
                move |_| quadra.show_tray_icon_when_wanted()
            ),
        );

        quadra
    }

    pub fn activate(&self) {
        if self.state.launch_mode() == LaunchMode::LaunchRoblox {
            self.launch_directly(LaunchRequest::Roblox { link: None });
        } else {
            self.show(Page::Play);
        }
    }

    pub fn launch_directly(&self, request: LaunchRequest) {
        if backend::finish_sign_in(&self.state, &request) {
            return;
        }
        if self.state.is_running(request.client()) || self.state.busy() {
            self.show(Page::Play);
            return;
        }

        self.launched_directly.set(true);
        self.state.set_selected_client(request.client());
        backend::launch(&self.state, request);
        if self.state.busy() {
            self.launch_window.borrow().present();
        }
    }

    fn show(&self, page: Page) {
        self.launched_directly.set(false);
        let name = match (self.state.classic_interface(), page) {
            (false, page) => page.name(),
            (true, Page::Play) => "home",
            (true, Page::Games) => "servers",
            (true, Page::Theme) => "theme",
            (true, Page::Settings) => "settings",
        };
        self.pages.borrow().set_visible_child_name(name);
        self.window.present();
    }

    fn rebuild_window(&self) {
        let previous = self.pages.borrow().visible_child_name();
        let pages = fill_window(&self.window, &self.fade, &self.state);
        let valid_previous = previous.filter(|name| match self.state.classic_interface() {
            false => Page::ALL.iter().any(|page| page.name() == name.as_str()),
            true => ["home", "servers", "theme", "settings"].contains(&name.as_str()),
        });
        if let Some(previous) = valid_previous {
            pages.set_visible_child_name(previous.as_str());
        } else {
            pages.set_visible_child_name(match self.state.classic_interface() {
                false => Page::Play.name(),
                true => "home",
            });
        }
        self.pages.replace(pages);
    }

    fn show_in_new_language(self: &Rc<Self>) {
        gtk::Widget::set_default_direction(reading_direction(&self.state));
        let pages = fill_window(&self.window, &self.fade, &self.state);
        if let Some(shown) = self.pages.borrow().visible_child_name() {
            pages.set_visible_child_name(&shown);
        }
        self.pages.replace(pages);
        self.launch_window
            .replace(launch_window(&self.app, &self.state))
            .destroy();
        self.tray_icon.take();
        self.show_tray_icon_when_wanted();
    }

    fn handle(self: &Rc<Self>, request: TrayRequest) {
        match request {
            TrayRequest::OpenHome => self.show(Page::Play),
            TrayRequest::OpenSettings => self.show(Page::Settings),
            TrayRequest::PerformPlayAction => {
                let action = PlayAction::for_client(&self.state, self.state.current_client());
                if action.is_available(&self.state) {
                    action.perform(&self.state);
                }
            }
            TrayRequest::Quit => self.confirm_quit(),
        }
    }

    fn close_window(self: &Rc<Self>) -> glib::Propagation {
        if self.state.busy() {
            self.close_when_idle.set(true);
            self.window.set_visible(false);
        } else {
            self.confirm_quit();
        }
        glib::Propagation::Stop
    }

    fn confirm_quit(self: &Rc<Self>) {
        if !self.state.running() {
            self.app.quit();
            return;
        }
        self.window.present();
        let quadra = Rc::downgrade(self);
        confirm_closing_roblox(&self.window, move || {
            if let Some(quadra) = quadra.upgrade() {
                quadra.quit();
            }
        });
    }

    fn quit(&self) {
        if !self.state.running() {
            self.app.quit();
            return;
        }
        self.quits_once_roblox_exits.set(true);
        self.window.set_visible(false);
        for client in Client::ALL {
            backend::stop(&self.state, client);
        }
    }

    fn adjust_window_to_running_roblox(&self) {
        if self.quits_once_roblox_exits.get() && !self.state.running() {
            self.app.quit();
            return;
        }
        if self.state.running() && self.state.hide_launcher_while_playing() {
            self.window.set_visible(false);
        } else if !self.state.running() && self.state.open_after_exit() {
            self.show(Page::Play);
        }
    }

    fn wants_tray_icon(&self) -> bool {
        self.state.run_in_background() || self.state.launch_mode() == LaunchMode::LaunchRoblox
    }

    fn should_keep_running_without_window(&self) -> bool {
        let can_be_reopened_from_tray = self.tray_icon.borrow().is_some();
        let launches_without_window =
            self.state.launch_mode() == LaunchMode::LaunchRoblox || self.launched_directly.get();
        let is_launching_right_away =
            launches_without_window && (self.state.busy() || self.state.running());
        let is_hidden_while_playing =
            self.state.hide_launcher_while_playing() && self.state.running();
        let is_closing_roblox_first = self.quits_once_roblox_exits.get();

        (self.state.run_in_background() && can_be_reopened_from_tray)
            || is_launching_right_away
            || is_hidden_while_playing
            || is_closing_roblox_first
            || self.close_when_idle.get()
    }

    fn quit_if_nothing_keeps_it_open(&self) {
        if !self.window.is_visible() && !self.should_keep_running_without_window() {
            self.app.quit();
        }
    }

    fn show_tray_icon_when_wanted(self: &Rc<Self>) {
        let wants_tray_icon = self.wants_tray_icon();
        let has_tray_icon = self.tray_icon.borrow().is_some();

        if wants_tray_icon && !has_tray_icon {
            let quadra = Rc::downgrade(self);
            let tray_icon = TrayIcon::show(&self.state, move |request| {
                if let Some(quadra) = quadra.upgrade() {
                    quadra.handle(request);
                }
            });
            match tray_icon {
                Ok(tray_icon) => *self.tray_icon.borrow_mut() = Some(tray_icon),
                Err(error) => eprintln!("Failed to show the tray icon: {error}"),
            }
        } else if !wants_tray_icon && has_tray_icon {
            self.tray_icon.borrow_mut().take();
        }
    }
}

fn show_onboarding_first(
    state: &AppState,
    window: &ApplicationWindow,
    places: &[Place],
    layers: &gtk::Overlay,
    content: &gtk::Box,
) {
    if state.onboarded() {
        return;
    }
    let onboarding = onboarding_page(state, window, places);
    layers.add_overlay(&onboarding);
    layers.set_measure_overlay(&onboarding, true);
    content.set_visible(false);
    state.connect_onboarded_notify(glib::clone!(
        #[weak]
        layers,
        #[weak]
        content,
        move |_| {
            content.set_visible(true);
            layers.remove_overlay(&onboarding);
        }
    ));
}

fn reading_direction(state: &AppState) -> gtk::TextDirection {
    let language = state.language();
    if language == SYSTEM_LANGUAGE {
        gtk::locale_direction()
    } else if is_right_to_left(&language) {
        gtk::TextDirection::Rtl
    } else {
        gtk::TextDirection::Ltr
    }
}

fn main_window(app: &Application, state: &AppState) -> (ApplicationWindow, gtk::Overlay) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Quadra")
        .default_width(DEFAULT_SIZE.0)
        .default_height(DEFAULT_SIZE.1)
        .width_request(SMALLEST_SIZE.0)
        .height_request(SMALLEST_SIZE.1)
        .hide_on_close(true)
        .build();
    point_at_what_is_clickable(&window);
    let fade = look_fade(state);
    window.set_content(Some(&fade));
    state.connect_error_message_notify(glib::clone!(
        #[weak]
        window,
        move |_| window.present()
    ));
    show_errors_from(state, &window);
    (window, fade)
}

fn fill_window(window: &ApplicationWindow, fade: &gtk::Overlay, state: &AppState) -> ViewStack {
    match state.classic_interface() {
        false => fill_modern_window(window, fade, state),
        true => fill_classic_window(window, fade, state),
    }
}

fn fill_classic_window(
    _window: &ApplicationWindow,
    fade: &gtk::Overlay,
    state: &AppState,
) -> ViewStack {
    let pages = ViewStack::builder()
        .vexpand(true)
        .hexpand(true)
        .build();
    pages.add_titled_with_icon(
        &crate::pages::classic::home_page(state),
        Some("home"),
        tr!("Home"),
        "go-home-symbolic",
    );
    let servers = pages.add_titled_with_icon(
        &crate::pages::classic::servers_page(state),
        Some("servers"),
        tr!("Servers"),
        "network-server-symbolic",
    );
    state
        .bind_property("selected-client", &servers, "visible")
        .transform_to(|_, client: Client| Some(client == Client::Player))
        .sync_create()
        .build();
    let theme = crate::pages::theme::theme_page(state);
    pages.add_titled_with_icon(
        &theme.parts.content,
        Some("theme"),
        tr!("Theme"),
        "preferences-desktop-appearance-symbolic",
    );
    let settings = crate::pages::settings::settings_page(state);
    pages.add_titled_with_icon(
        &settings.parts.content,
        Some("settings"),
        tr!("Settings"),
        "emblem-system-symbolic",
    );

    let switcher = adw::ViewSwitcher::builder()
        .stack(&pages)
        .policy(adw::ViewSwitcherPolicy::Wide)
        .build();
    let header = adw::HeaderBar::builder().title_widget(&switcher).build();
    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.add_top_bar(&update_banner(state));
    toolbar.set_content(Some(&pages));

    let layers = gtk::Overlay::builder().child(&scenery(state)).build();
    layers.add_overlay(&toolbar);
    layers.set_measure_overlay(&toolbar, true);
    fade.set_child(Some(&layers));
    pages
}

fn fill_modern_window(
    window: &ApplicationWindow,
    fade: &gtk::Overlay,
    state: &AppState,
) -> ViewStack {
    let play = play_page(state);
    let theme = theme_page(state);
    let settings = settings_page(state);
    let tabbed = vec![
        (Page::Theme.place(), theme.stack),
        (Page::Settings.place(), settings.stack),
    ];
    let all = Page::ALL.map(Page::place);
    let parts: Vec<(Place, PageParts)> = all
        .into_iter()
        .zip([play.parts, games_page(state), theme.parts, settings.parts])
        .collect();
    let pages = ViewStack::builder()
        .vexpand(true)
        .hexpand(true)
        .vhomogeneous(false)
        .hhomogeneous(false)
        .build();
    for (place, parts) in &parts {
        pages.add_titled(&parts.content, Some(place.name), place.title);
    }

    let bar = title_bar(window, &pages, &parts);
    let places = Places {
        all: all.to_vec(),
        pages: pages.clone(),
        tabbed,
    };
    let layers = gtk::Overlay::new();
    open_finder_from(&bar.search, window, &layers, state, &places);

    let column = gtk::Box::new(gtk::Orientation::Vertical, 0);
    column.append(&bar.widget);
    column.append(&update_banner(state));
    column.append(&pages);
    let beside_bar = gtk::Overlay::builder().child(&play.backdrop).build();
    beside_bar.add_overlay(&column);
    beside_bar.set_measure_overlay(&column, true);
    beside_bar.set_clip_overlay(&column, true);

    let side = side_bar(&all, &pages);
    let bottom = bottom_bar(&all, &pages);
    let across = gtk::Box::builder().vexpand(true).build();
    beside_bar.set_hexpand(true);
    across.append(&side);
    across.append(&beside_bar);
    let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content.append(&across);
    content.append(&bottom);

    let scenery = scenery(state);
    layers.set_child(Some(&scenery));
    layers.add_overlay(&content);
    layers.set_measure_overlay(&content, true);
    show_onboarding_first(state, window, &all, &layers, &content);
    let sized = adw::BreakpointBin::builder()
        .width_request(SMALLEST_SIZE.0)
        .height_request(SMALLEST_SIZE.1)
        .child(&layers)
        .build();
    fade.set_child(Some(&sized));

    show_play_backdrop_on_play(state, &pages, &play.backdrop, &scenery, &bar.widget);
    fit_bars_to_width(window, &sized, state, side, bottom, bar.search_label);
    pages
}

fn scenery(state: &AppState) -> gtk::Overlay {
    let plain = gtk::Box::builder()
        .css_classes(["theme-backdrop"])
        .hexpand(true)
        .vexpand(true)
        .build();
    let picture = background_picture(state);
    let scrim = gtk::Box::builder()
        .css_classes(["picture-scrim"])
        .hexpand(true)
        .vexpand(true)
        .build();
    picture
        .bind_property("visible", &scrim, "visible")
        .sync_create()
        .build();

    let scenery = gtk::Overlay::builder()
        .child(&plain)
        .can_target(false)
        .build();
    scenery.add_overlay(&grid_backdrop(state));
    scenery.add_overlay(&line_field_backdrop(state));
    scenery.add_overlay(&picture);
    scenery.add_overlay(&scrim);
    scenery.add_overlay(&scene_backdrop(state));
    scenery
}

fn show_play_backdrop_on_play(
    state: &AppState,
    pages: &ViewStack,
    play_backdrop: &gtk::Widget,
    scenery: &gtk::Overlay,
    bar: &gtk::WindowHandle,
) {
    let show = glib::clone!(
        #[weak]
        state,
        #[weak]
        pages,
        #[weak]
        play_backdrop,
        #[weak]
        scenery,
        #[weak]
        bar,
        move || {
            let is_on_play = pages.visible_child_name().as_deref() == Some(Page::Play.name());
            play_backdrop.set_visible(is_on_play);
            scenery.set_visible(!(is_on_play && covers_the_background(&state)));
            mark_over_art(&bar, is_on_play && shown_art(&state).is_some());
        }
    );
    pages.connect_visible_child_name_notify(glib::clone!(
        #[strong]
        show,
        move |_| show()
    ));
    state.follow_properties(&PROPERTIES_THAT_DECIDE_BACKDROP, move |_| show());
}

fn fit_bars_to_width(
    window: &ApplicationWindow,
    sized: &adw::BreakpointBin,
    state: &AppState,
    side: gtk::Box,
    bottom: gtk::Box,
    search_label: gtk::Widget,
) {
    let is_narrow = Rc::new(Cell::new(false));
    let show = glib::clone!(
        #[strong]
        state,
        #[strong]
        is_narrow,
        #[weak]
        side,
        #[weak]
        bottom,
        move || {
            let is_at_bottom = is_narrow.get() || state.bar_place() == BarPlace::Bottom;
            side.set_visible(!is_at_bottom);
            bottom.set_visible(is_at_bottom);
        }
    );
    state.follow_properties(
        &["bar-place"],
        glib::clone!(
            #[strong]
            show,
            move |_| show()
        ),
    );

    let follow_width = |is_now_narrow: bool| {
        glib::clone!(
            #[strong]
            show,
            #[strong]
            is_narrow,
            #[weak]
            window,
            move |_: &adw::Breakpoint| {
                is_narrow.set(is_now_narrow);
                if is_now_narrow {
                    window.add_css_class("narrow");
                } else {
                    window.remove_css_class("narrow");
                }
                show();
            }
        )
    };
    let narrow = breakpoint_up_to(NARROW);
    let tight = breakpoint_up_to(SEARCH_LABEL_FITS_FROM);
    for breakpoint in [&narrow, &tight] {
        breakpoint.connect_apply(follow_width(true));
        breakpoint.connect_unapply(follow_width(false));
    }
    tight.connect_apply(glib::clone!(
        #[strong]
        search_label,
        move |_| search_label.set_visible(false)
    ));
    tight.connect_unapply(move |_| search_label.set_visible(true));
    sized.add_breakpoint(narrow);
    sized.add_breakpoint(tight);
}

fn breakpoint_up_to(width: f64) -> adw::Breakpoint {
    adw::Breakpoint::new(adw::BreakpointCondition::new_length(
        adw::BreakpointConditionLengthType::MaxWidth,
        width,
        adw::LengthUnit::Px,
    ))
}

fn open_finder_from(
    button: &gtk::Button,
    window: &ApplicationWindow,
    content: &gtk::Overlay,
    state: &AppState,
    places: &Places,
) {
    let open = glib::clone!(
        #[weak]
        window,
        #[strong]
        state,
        #[strong]
        places,
        move || {
            if state.onboarded() && window.visible_dialog().is_none() {
                show_finder(&window, &state, &places);
            }
        }
    );
    button.connect_clicked(glib::clone!(
        #[strong]
        open,
        move |_| open()
    ));
    let shortcuts = gtk::ShortcutController::new();
    shortcuts.set_scope(gtk::ShortcutScope::Global);
    for keys in ["<Control>k", "<Control>f"] {
        let open = open.clone();
        shortcuts.add_shortcut(gtk::Shortcut::new(
            gtk::ShortcutTrigger::parse_string(keys),
            Some(gtk::CallbackAction::new(move |_, _| {
                open();
                glib::Propagation::Stop
            })),
        ));
    }
    content.add_controller(shortcuts);
}
