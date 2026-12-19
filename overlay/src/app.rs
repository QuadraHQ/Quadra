use gtk::gdk::prelude::SurfaceExt;
use gtk::prelude::*;
use overlay_config::{DockPosition, OverlaySettings, PanelId};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::data::{self, ArtworkBytes, Auth, Game, Load, Snapshot};
use crate::layer::{self, LayerState};
use crate::notes::Notes;
use crate::panels;

pub const DESIGN_WIDTH: f32 = 1600.0;
pub const DESIGN_HEIGHT: f32 = 900.0;

pub struct PanelView {
    pub frame: gtk::Overlay,
    pub scroll: gtk::ScrolledWindow,
    pub content: gtk::Box,
    pub dynamic: gtk::Box,
    pub notes: Option<gtk::TextView>,
}

#[derive(Default)]
pub struct Artwork {
    pub avatar: Option<gtk::gdk::Texture>,
    pub badges: HashMap<u64, gtk::gdk::Texture>,
    pub places: HashMap<u64, gtk::gdk::Texture>,
    pub friends: HashMap<u64, gtk::gdk::Texture>,
}

impl Artwork {
    fn from_bytes(bytes: ArtworkBytes) -> Self {
        let texture = |bytes: Vec<u8>| {
            gtk::gdk::Texture::from_bytes(&gtk::glib::Bytes::from(bytes.as_slice())).ok()
        };
        Self {
            avatar: bytes.avatar.and_then(texture),
            badges: bytes
                .badges
                .into_iter()
                .filter_map(|(id, bytes)| texture(bytes).map(|texture| (id, texture)))
                .collect(),
            places: bytes
                .places
                .into_iter()
                .filter_map(|(id, bytes)| texture(bytes).map(|texture| (id, texture)))
                .collect(),
            friends: bytes
                .friends
                .into_iter()
                .filter_map(|(id, bytes)| texture(bytes).map(|texture| (id, texture)))
                .collect(),
        }
    }
}

pub struct DockView {
    pub container: gtk::Box,
    pub avatar: gtk::Image,
    pub player_name: gtk::Label,
    pub player_handle: gtk::Label,
    pub game: gtk::Label,
    pub session: gtk::Label,
    pub buttons: HashMap<PanelId, gtk::ToggleButton>,
}

pub struct Overlay {
    pub window: gtk::Window,
    pub root: gtk::Overlay,
    pub canvas: gtk::Fixed,
    pub dock: RefCell<Option<DockView>>,
    pub panels: RefCell<HashMap<PanelId, PanelView>>,
    pub settings: RefCell<OverlaySettings>,
    pub data: RefCell<Snapshot>,
    pub artwork: RefCell<Artwork>,
    pub notes: RefCell<Notes>,
    pub shown: Cell<bool>,
    pub passive: Cell<bool>,
    pub preview: bool,
    pub layer_state: LayerState,
    pub provider: gtk::CssProvider,
    pub pending_save: RefCell<Option<gtk::glib::SourceId>>,
    pub pending_notes: RefCell<Option<gtk::glib::SourceId>>,
    pub loading: Cell<bool>,
    pub last_refresh: Cell<Instant>,
    pub games_search: RefCell<Load<Vec<Game>>>,
    pub games_query: RefCell<String>,
    pub games_generation: Cell<u64>,
    pub servers_tab: Cell<panels::ServersTab>,
    pub servers_hide_full: Cell<bool>,
    pub servers_most_players: Cell<bool>,
    pub toast: RefCell<Option<gtk::glib::SourceId>>,
    pub toast_widget: RefCell<Option<gtk::Box>>,
}

pub fn run() -> gtk::glib::ExitCode {
    if cli_install_kwin_script() {
        return gtk::glib::ExitCode::SUCCESS;
    }
    if crate::cli::quit_only() {
        return quit_running_overlay();
    }
    if crate::cli::show_only() {
        return show_running_overlay();
    }
    if crate::cli::toggle_only() {
        return toggle_running_overlay();
    }
    let force = std::env::var_os("QUADRA_OVERLAY_FORCE").is_some();
    if !force && !crate::cli::preview() && crate::kwin::send(crate::kwin::Command::Show).is_ok() {
        return gtk::glib::ExitCode::SUCCESS;
    }
    if let Err(error) = crate::kwin::start() {
        eprintln!("Couldn't start the overlay's DBus service: {error}");
    }
    let application_id = if force {
        "org.quadrahq.QuadraOverlay.Dev"
    } else {
        "org.quadrahq.QuadraOverlay"
    };
    let app = gtk::Application::builder()
        .application_id(application_id)
        .flags(gtk::gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.connect_activate(build);
    app.run_with_args(&["quadra-overlay"])
}

fn quit_running_overlay() -> gtk::glib::ExitCode {
    match crate::kwin::send(crate::kwin::Command::Quit) {
        Ok(()) => gtk::glib::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Quadra's overlay isn't running: {error}");
            gtk::glib::ExitCode::FAILURE
        }
    }
}

fn show_running_overlay() -> gtk::glib::ExitCode {
    match crate::kwin::send(crate::kwin::Command::Show) {
        Ok(()) => gtk::glib::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Quadra's overlay isn't running: {error}");
            gtk::glib::ExitCode::FAILURE
        }
    }
}

fn toggle_running_overlay() -> gtk::glib::ExitCode {
    if crate::kwin::send(crate::kwin::Command::Toggle).is_ok()
        || crate::kwin::send(crate::kwin::Command::Show).is_ok()
    {
        gtk::glib::ExitCode::SUCCESS
    } else {
        eprintln!("Quadra's overlay isn't running");
        gtk::glib::ExitCode::FAILURE
    }
}

fn cli_install_kwin_script() -> bool {
    if !crate::cli::install_kwin_script() {
        return false;
    }
    let settings = OverlaySettings::load();
    let Some(shortcut) = overlay_config::Shortcut::parse(&settings.shortcut)
        .filter(overlay_config::Shortcut::is_safe)
    else {
        eprintln!("Pick a shortcut with Ctrl or Alt and a letter");
        std::process::exit(1);
    };
    match crate::kwin::install_script(&shortcut.to_string(), &settings.display) {
        Ok(path) => {
            println!("{}", path.display());
            std::process::exit(0);
        }
        Err(error) => {
            eprintln!("Couldn't install the KWin script: {error}");
            std::process::exit(1);
        }
    }
}

fn build(app: &gtk::Application) {
    let settings = OverlaySettings::load();
    let preview = crate::cli::preview();
    let window = gtk::Window::builder()
        .application(app)
        .title("Quadra Overlay")
        .decorated(false)
        .default_width(1600)
        .default_height(900)
        .hide_on_close(true)
        .build();
    window.add_css_class("quadra-overlay-root");
    window.set_opacity(0.999);
    let layer_state = layer::initialize(&window);

    let canvas = gtk::Fixed::new();
    canvas.set_hexpand(true);
    canvas.set_vexpand(true);
    let root = gtk::Overlay::new();
    root.set_child(Some(&canvas));
    root.set_hexpand(true);
    root.set_vexpand(true);
    window.set_child(Some(&root));

    let provider = gtk::CssProvider::new();
    install_css(&window, &provider, &settings);
    window.set_decorated(false);
    window.queue_resize();
    let overlay = Rc::new(Overlay {
        window,
        root: root.clone(),
        canvas,
        dock: RefCell::new(None),
        panels: RefCell::new(HashMap::new()),
        settings: RefCell::new(settings),
        data: RefCell::new(if preview {
            mock_snapshot()
        } else {
            Snapshot::loading()
        }),
        artwork: RefCell::new(Artwork::default()),
        notes: RefCell::new(Notes::load()),
        shown: Cell::new(false),
        passive: Cell::new(false),
        preview,
        layer_state,
        provider,
        pending_save: RefCell::new(None),
        pending_notes: RefCell::new(None),
        loading: Cell::new(false),
        last_refresh: Cell::new(Instant::now() - Duration::from_secs(60)),
        games_search: RefCell::new(Load::Ready(Vec::new())),
        games_query: RefCell::new(String::new()),
        games_generation: Cell::new(0),
        servers_tab: Cell::new(panels::ServersTab::Private),
        servers_hide_full: Cell::new(false),
        servers_most_players: Cell::new(true),
        toast: RefCell::new(None),
        toast_widget: RefCell::new(None),
    });

    overlay.build_panels();
    overlay.build_dock();
    overlay.wire_window();
    overlay.wire_dbus();
    overlay.show();
    overlay.refresh_data();
    overlay.schedule_save();
    overlay.start_timers();
    eprintln!("{}", overlay.diagnostic());
}

impl Overlay {
    fn diagnostic(&self) -> String {
        match self.layer_state {
            LayerState::LayerShell => format!(
                "Quadra overlay: layer-surface layer=overlay exclusive-zone=0 keyboard=on-demand anchor={:?}",
                self.settings.borrow().position
            ),
            LayerState::Fallback => "Quadra overlay: normal GTK toplevel fallback".to_owned(),
        }
    }

    pub fn settings(&self) -> OverlaySettings {
        self.settings.borrow().clone()
    }

    pub fn update_settings(self: &Rc<Self>, change: impl FnOnce(&mut OverlaySettings)) {
        change(&mut self.settings.borrow_mut());
        self.settings.borrow_mut().clamp();
        self.apply_settings();
        self.schedule_save();
    }

    pub fn apply_settings(self: &Rc<Self>) {
        install_css(&self.window, &self.provider, &self.settings.borrow());
        self.apply_layer_geometry();
        self.fit_panels();
        self.relayout();
        self.refresh_dock();
    }

    fn apply_layer_geometry(&self) {
        let settings = self.settings.borrow();
        let scale = self.scale();
        let margin_x = (settings.margin_x * scale).round() as i32;
        let margin_y = (settings.margin_y * scale).round() as i32;
        let monitor = layer::monitor_for(&self.window, &settings.display);
        layer::apply_geometry(
            &self.window,
            settings.position,
            margin_x,
            margin_y,
            (DESIGN_WIDTH * scale).round() as i32,
            (DESIGN_HEIGHT * scale).round() as i32,
            monitor.as_ref(),
        );
    }

    pub fn surface_size(&self) -> (i32, i32) {
        if let Some(surface) = self.window.surface()
            && surface.width() > 1
            && surface.height() > 1
        {
            return (surface.width(), surface.height());
        }
        let width = self.window.width();
        let height = self.window.height();
        if width > 1 && height > 1 {
            (width, height)
        } else {
            (1600, 900)
        }
    }

    pub fn scale(&self) -> f32 {
        let (width, height) = self.surface_size();
        ((width as f32 / DESIGN_WIDTH).min(height as f32 / DESIGN_HEIGHT)
            * self.settings.borrow().appearance.scale)
            .clamp(0.45, 3.0)
    }

    pub fn fit_panels(&self) {
        let (width, height) = self.surface_size();
        let scale = self.scale();
        let max_width = (width as f32 / scale)
            .clamp(160.0, DESIGN_WIDTH);
        let max_height = (height as f32 / scale - 24.0)
            .clamp(90.0, DESIGN_HEIGHT);
        let mut settings = self.settings.borrow_mut();
        for panel in settings.panels.iter_mut() {
            panel.width = panel.width.clamp(160.0, max_width);
            panel.height = panel.height.clamp(90.0, max_height);
            panel.x = panel
                .x
                .clamp(0.0, (width as f32 / scale - panel.width).max(0.0));
            panel.y = panel
                .y
                .clamp(0.0, (height as f32 / scale - panel.height - 24.0).max(0.0));
        }
    }

    pub fn relayout(self: &Rc<Self>) {
        let (width, height) = self.surface_size();
        let scale = self.scale();
        let settings = self.settings.borrow();
        for panel in &settings.panels {
            if let Some(view) = self.panels.borrow().get(&panel.id) {
                let panel_width = (panel.width * scale).round() as i32;
                let panel_x = (panel.x * scale).round() as i32;
                let panel_y = (panel.y * scale).round() as i32;
                let bottom_margin = (24.0 * scale).round() as i32;
                let min_height = (90.0 * scale).round() as i32;
                let available_height = (height - panel_y - bottom_margin).max(min_height);
                let panel_height = ((panel.height * scale).round() as i32).min(available_height);
                if panel.id == PanelId::Settings {
                    let scroll_inset =
                        ((settings.appearance.header_height + 20.0) * scale).round() as i32;
                    view.scroll
                        .set_max_content_height((panel_height - scroll_inset).max(1));
                }
                view.frame.set_size_request(panel_width, panel_height);
                self.canvas
                    .move_(&view.frame, f64::from(panel_x), f64::from(panel_y));
                view.frame.set_visible(panel.open);
            }
        }
        drop(settings);
        self.relayout_dock(width, height, scale);
        self.schedule_input_region();
    }

    fn relayout_dock(&self, width: i32, height: i32, scale: f32) {
        let dock_ref = self.dock.borrow();
        let Some(dock) = dock_ref.as_ref() else {
            return;
        };
        let settings = self.settings.borrow();
        let margin = (18.0 * scale).round() as i32;
        let dock_width = if settings.dock.width > 0.0 {
            ((settings.dock.width * scale).round() as i32).min((width - margin * 2).max(0))
        } else {
            -1
        };
        let dock_height = if settings.dock.height > 0.0 {
            ((settings.dock.height * scale).round() as i32).min((height - margin * 2).max(0))
        } else {
            -1
        };
        dock.container.set_size_request(dock_width, dock_height);
        dock.container.set_margin_start(margin);
        dock.container.set_margin_end(margin);
        dock.container
            .set_margin_top(if settings.dock.position == DockPosition::Top {
                margin
            } else {
                0
            });
        dock.container
            .set_margin_bottom(if settings.dock.position == DockPosition::Bottom {
                margin
            } else {
                0
            });
    }

    pub fn schedule_input_region(self: &Rc<Self>) {
        gtk::glib::idle_add_local_once(gtk::glib::clone!(
            #[strong(rename_to = overlay)]
            self,
            move || overlay.update_input_region()
        ));
    }

    pub fn update_input_region(self: &Rc<Self>) {
        if self.layer_state != LayerState::LayerShell {
            return;
        }
        if !self.shown.get() || self.passive.get() {
            layer::set_input_region(&self.window, &[], false);
            return;
        }
        let mut rectangles = Vec::new();
        for view in self.panels.borrow().values() {
            if view.frame.is_visible()
                && let Some(bounds) = view.frame.compute_bounds(&self.root)
            {
                rectangles.push((
                    bounds.x().round() as i32,
                    bounds.y().round() as i32,
                    bounds.width().round() as i32,
                    bounds.height().round() as i32,
                ));
            }
        }
        if let Some(dock) = self.dock.borrow().as_ref()
            && dock.container.is_visible()
            && let Some(bounds) = dock.container.compute_bounds(&self.root)
        {
            rectangles.push((
                bounds.x().round() as i32,
                bounds.y().round() as i32,
                bounds.width().round() as i32,
                bounds.height().round() as i32,
            ));
        }
        if let Some(toast) = self.toast_widget.borrow().as_ref()
            && toast.is_visible()
            && let Some(bounds) = toast.compute_bounds(&self.root)
        {
            rectangles.push((
                bounds.x().round() as i32,
                bounds.y().round() as i32,
                bounds.width().round() as i32,
                bounds.height().round() as i32,
            ));
        }
        layer::set_input_region(&self.window, &rectangles, true);
    }

    pub fn set_passive(self: &Rc<Self>, passive: bool) {
        self.passive.set(passive);
        layer::set_keyboard_interactive(&self.window, !passive && self.shown.get());
        self.update_input_region();
    }

    pub fn show(self: &Rc<Self>) {
        self.passive.set(false);
        layer::set_keyboard_interactive(&self.window, true);
        self.apply_layer_geometry();
        self.window.present();
        self.shown.set(true);
        self.fit_panels();
        self.relayout();
        self.schedule_input_region();
        if self.last_refresh.get().elapsed() > Duration::from_secs(20) {
            self.refresh_data();
        }
    }

    pub fn hide(self: &Rc<Self>) {
        layer::set_keyboard_interactive(&self.window, false);
        layer::set_input_region(&self.window, &[], false);
        self.window.set_visible(false);
        self.shown.set(false);
    }

    pub fn toggle(self: &Rc<Self>) {
        if self.shown.get() {
            self.hide();
        } else {
            self.show();
        }
    }

    pub fn save_and_quit(self: &Rc<Self>) {
        if let Err(error) = self.settings.borrow().save_now() {
            eprintln!("Couldn't save the overlay settings: {error}");
        }
        if let Err(error) = self.notes.borrow_mut().save() {
            eprintln!("Couldn't save overlay notes: {error}");
        }
        if let Some(application) = self.window.application() {
            application.quit();
        }
    }

    pub fn toggle_panel(self: &Rc<Self>, id: PanelId) {
        let open = !self.settings.borrow().open(id);
        self.settings.borrow_mut().set_open(id, open);
        if open {
            self.refresh_panel(id);
        }
        self.relayout();
        self.refresh_dock();
        self.schedule_save();
    }

    pub fn close_panel(self: &Rc<Self>, id: PanelId) {
        self.settings.borrow_mut().set_open(id, false);
        self.relayout();
        self.refresh_dock();
        self.schedule_save();
    }

    pub fn refresh_panel(self: &Rc<Self>, id: PanelId) {
        if let Some(view) = self.panels.borrow().get(&id) {
            panels::refresh(self, id, view);
        }
    }

    pub fn refresh_data_panels(self: &Rc<Self>) {
        for id in [
            PanelId::Servers,
            PanelId::Badges,
            PanelId::Games,
            PanelId::History,
            PanelId::Privacy,
        ] {
            self.refresh_panel(id);
        }
        self.refresh_dock();
    }

    pub fn apply_data(self: &Rc<Self>, snapshot: Snapshot, artwork: ArtworkBytes) {
        *self.data.borrow_mut() = snapshot;
        *self.artwork.borrow_mut() = Artwork::from_bytes(artwork);
        self.last_refresh.set(Instant::now());
        self.refresh_data_panels();
        self.refresh_panel(PanelId::Settings);
    }

    pub fn refresh_data(self: &Rc<Self>) {
        if self.preview || self.loading.replace(true) {
            return;
        }
        let (sender, receiver) = async_channel::bounded(1);
        std::thread::spawn(move || {
            let snapshot = data::load();
            let artwork = data::load_artwork(&snapshot);
            let _ = sender.send_blocking((snapshot, artwork));
        });
        let overlay = self.clone();
        gtk::glib::spawn_future_local(async move {
            if let Ok((snapshot, artwork)) = receiver.recv().await {
                overlay.apply_data(snapshot, artwork);
            }
            overlay.loading.set(false);
        });
    }

    pub fn search_games(self: &Rc<Self>, query: String) {
        *self.games_query.borrow_mut() = query.clone();
        if self.preview {
            let games = preview_games();
            let filtered = games
                .into_iter()
                .filter(|game| game.name.to_lowercase().contains(&query.to_lowercase()))
                .collect();
            *self.games_search.borrow_mut() = Load::Ready(filtered);
            self.refresh_panel(PanelId::Games);
            return;
        }
        let generation = self.games_generation.get() + 1;
        self.games_generation.set(generation);
        *self.games_search.borrow_mut() = Load::Loading;
        self.refresh_panel(PanelId::Games);
        let (sender, receiver) = async_channel::bounded(1);
        std::thread::spawn(move || {
            let result = data::search_games(&query).map_err(|error| error.to_string());
            let _ = sender.send_blocking(result);
        });
        let overlay = self.clone();
        gtk::glib::spawn_future_local(async move {
            if let Ok(result) = receiver.recv().await
                && overlay.games_generation.get() == generation
            {
                *overlay.games_search.borrow_mut() = match result {
                    Ok(games) => Load::Ready(games),
                    Err(error) => Load::Failed(error),
                };
                overlay.refresh_panel(PanelId::Games);
            }
        });
    }

    pub fn toggle_favorite(self: &Rc<Self>, place_id: u64) {
        let mut settings = self.settings.borrow_mut();
        if let Some(index) = settings.favorites.iter().position(|id| *id == place_id) {
            settings.favorites.remove(index);
        } else {
            settings.favorites.push(place_id);
            settings.favorites.sort_unstable();
            settings.favorites.dedup();
        }
        drop(settings);
        self.refresh_panel(PanelId::Games);
        self.schedule_save();
    }

    pub fn join(self: &Rc<Self>, place_id: u64, job_id: Option<&str>, access_code: Option<&str>) {
        let mut uri = format!("roblox://experiences/start?placeId={place_id}");
        if let Some(job_id) = job_id {
            uri.push_str("&gameInstanceId=");
            uri.push_str(job_id);
        }
        if let Some(access_code) = access_code {
            uri.push_str("&accessCode=");
            uri.push_str(access_code);
        }
        match std::process::Command::new("xdg-open").arg(&uri).spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                self.toast("Joining Roblox…")
            }
            Err(error) => self.toast(&format!("Couldn't launch Roblox: {error}")),
        }
    }

    pub fn hide_history(self: &Rc<Self>, place_id: u64) {
        let mut settings = self.settings.borrow_mut();
        if !settings.hidden_history.contains(&place_id) {
            settings.hidden_history.push(place_id);
        }
        drop(settings);
        self.refresh_panel(PanelId::History);
        self.schedule_save();
    }

    pub fn clear_history(self: &Rc<Self>) {
        let snapshot = self.data.borrow();
        if let Load::Ready(history) = &snapshot.history {
            let ids: Vec<u64> = history.iter().map(|game| game.place_id).collect();
            drop(snapshot);
            let mut settings = self.settings.borrow_mut();
            settings.hidden_history.extend(ids);
            settings.hidden_history.sort_unstable();
            settings.hidden_history.dedup();
        }
        self.refresh_panel(PanelId::History);
        self.schedule_save();
    }

    pub fn restore_history(self: &Rc<Self>) {
        self.settings.borrow_mut().hidden_history.clear();
        self.refresh_panel(PanelId::History);
        self.schedule_save();
    }

    pub fn toast(self: &Rc<Self>, message: &str) {
        if let Some(source) = self.toast.borrow_mut().take() {
            source.remove();
        }
        if let Some(widget) = self.toast_widget.borrow_mut().take() {
            self.root.remove_overlay(&widget);
        }
        let toast = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        toast.add_css_class("overlay-toast");
        let label = gtk::Label::new(Some(message));
        label.set_wrap(true);
        toast.append(&label);
        let close = gtk::Button::from_icon_name("window-close-symbolic");
        close.add_css_class("flat");
        close.connect_clicked(gtk::glib::clone!(
            #[strong(rename_to = overlay)]
            self,
            move |_| overlay.dismiss_toast()
        ));
        toast.append(&close);
        toast.set_halign(gtk::Align::End);
        toast.set_valign(gtk::Align::Start);
        toast.set_margin_end(24);
        toast.set_margin_top(24);
        self.root.add_overlay(&toast);
        *self.toast_widget.borrow_mut() = Some(toast);
        self.schedule_input_region();
        let settings = self.settings.borrow();
        let duration = settings.toast.duration_seconds.max(2);
        drop(settings);
        let overlay = self.clone();
        let source = gtk::glib::timeout_add_seconds_local_once(duration, move || {
            overlay.dismiss_toast();
        });
        *self.toast.borrow_mut() = Some(source);
    }

    fn dismiss_toast(self: &Rc<Self>) {
        if let Some(source) = self.toast.borrow_mut().take() {
            source.remove();
        }
        if let Some(widget) = self.toast_widget.borrow_mut().take() {
            self.root.remove_overlay(&widget);
        }
        self.schedule_input_region();
    }

    pub fn schedule_save(self: &Rc<Self>) {
        if let Some(previous) = self.pending_save.borrow_mut().take() {
            previous.remove();
        }
        let overlay = self.clone();
        let source = gtk::glib::timeout_add_local_once(Duration::from_millis(350), move || {
            overlay.pending_save.borrow_mut().take();
            if let Err(error) = overlay.settings.borrow().save_now() {
                eprintln!("Couldn't save the overlay settings: {error}");
            }
        });
        *self.pending_save.borrow_mut() = Some(source);
    }

    pub fn save_notes(self: &Rc<Self>) {
        if let Some(source) = self.pending_notes.borrow_mut().take() {
            source.remove();
        }
        if let Err(error) = self.notes.borrow_mut().save() {
            eprintln!("Couldn't save overlay notes: {error}");
        }
        self.refresh_panel(PanelId::Notes);
    }

    pub fn schedule_notes_save(self: &Rc<Self>) {
        if let Some(previous) = self.pending_notes.borrow_mut().take() {
            previous.remove();
        }
        let overlay = self.clone();
        let source = gtk::glib::timeout_add_local_once(Duration::from_millis(700), move || {
            overlay.pending_notes.borrow_mut().take();
            overlay.save_notes();
        });
        *self.pending_notes.borrow_mut() = Some(source);
    }

    pub fn build_panels(self: &Rc<Self>) {
        for id in PanelId::ALL {
            let view = panels::build(self, id);
            self.canvas.put(&view.frame, 0.0, 0.0);
            self.panels.borrow_mut().insert(id, view);
        }
        for id in PanelId::ALL {
            self.refresh_panel(id);
        }
        self.relayout();
    }

    pub fn rebuild_panel(self: &Rc<Self>, id: PanelId) {
        if let Some(old) = self.panels.borrow_mut().remove(&id) {
            self.canvas.remove(&old.frame);
        }
        let view = panels::build(self, id);
        self.canvas.put(&view.frame, 0.0, 0.0);
        self.panels.borrow_mut().insert(id, view);
        self.refresh_panel(id);
        self.relayout();
    }

    fn build_dock(self: &Rc<Self>) {
        let dock = crate::dock::build(self);
        self.root.add_overlay(&dock.container);
        *self.dock.borrow_mut() = Some(dock);
        self.refresh_dock();
        self.relayout_dock(1600, 900, self.scale());
    }

    pub fn refresh_dock(self: &Rc<Self>) {
        crate::dock::refresh(self);
    }

    fn wire_window(self: &Rc<Self>) {
        self.window.connect_close_request(gtk::glib::clone!(
            #[strong(rename_to = overlay)]
            self,
            move |_| {
                overlay.hide();
                gtk::glib::Propagation::Stop
            }
        ));
        self.window.connect_map(gtk::glib::clone!(
            #[strong(rename_to = overlay)]
            self,
            move |_| {
                layer::fill_fallback(&overlay.window);
                overlay.apply_layer_geometry();
                overlay.fit_panels();
                overlay.relayout();
                overlay.schedule_input_region();
            }
        ));
        self.window.connect_realize(gtk::glib::clone!(
            #[strong(rename_to = overlay)]
            self,
            move |window| {
                if let Some(surface) = window.surface() {
                    surface.connect_width_notify(gtk::glib::clone!(
                        #[strong]
                        overlay,
                        move |_| {
                            overlay.fit_panels();
                            overlay.relayout();
                        }
                    ));
                    surface.connect_height_notify(gtk::glib::clone!(
                        #[strong]
                        overlay,
                        move |_| {
                            overlay.fit_panels();
                            overlay.relayout();
                        }
                    ));
                }
            }
        ));
        let monitors = gtk::prelude::WidgetExt::display(&self.window).monitors();
        monitors.connect_items_changed(gtk::glib::clone!(
            #[strong(rename_to = overlay)]
            self,
            move |_, _, _, _| {
                overlay.apply_layer_geometry();
                overlay.fit_panels();
                overlay.relayout();
            }
        ));
    }

    fn wire_dbus(self: &Rc<Self>) {
        let Some(receiver) = crate::kwin::stream() else {
            return;
        };
        gtk::glib::timeout_add_local(
            Duration::from_millis(120),
            gtk::glib::clone!(
                #[strong(rename_to = overlay)]
                self,
                move || {
                    while let Ok(command) = receiver.try_recv() {
                        match command {
                            crate::kwin::Command::Show => overlay.show(),
                            crate::kwin::Command::Hide => overlay.hide(),
                            crate::kwin::Command::Toggle => overlay.toggle(),
                            crate::kwin::Command::Reload => {
                                *overlay.settings.borrow_mut() = OverlaySettings::load();
                                overlay.apply_settings();
                                overlay.refresh_data_panels();
                                overlay.rebuild_panel(PanelId::Settings);
                            }
                            crate::kwin::Command::SetPassive(passive) => {
                                overlay.set_passive(passive);
                            }
                            crate::kwin::Command::Quit => overlay.save_and_quit(),
                        }
                    }
                    gtk::glib::ControlFlow::Continue
                }
            ),
        );
    }

    fn start_timers(self: &Rc<Self>) {
        let overlay = self.clone();
        gtk::glib::timeout_add_seconds_local(30, move || {
            if overlay.shown.get() {
                overlay.refresh_data();
            }
            gtk::glib::ControlFlow::Continue
        });
        let overlay = self.clone();
        gtk::glib::timeout_add_seconds_local(1, move || {
            if overlay.shown.get() {
                overlay.refresh_dock();
            }
            gtk::glib::ControlFlow::Continue
        });
    }
}

fn install_css(window: &gtk::Window, provider: &gtk::CssProvider, settings: &OverlaySettings) {
    provider.load_from_string(&crate::theme::css(&settings.theme, &settings.appearance));
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            provider,
            gtk::STYLE_PROVIDER_PRIORITY_USER + 1,
        );
        window.queue_draw();
    }
}

pub fn mock_snapshot() -> Snapshot {
    Snapshot {
        auth: Auth::SignedIn(data::User {
            id: 1,
            name: crate::mock::PLAYER_NAME.to_owned(),
            display_name: crate::mock::PLAYER_NAME.to_owned(),
        }),
        session: Some(data::Session {
            place_id: crate::mock::PLACE_ID,
            job_id: Some("preview".to_owned()),
            started_at: Some(data::seconds_since_epoch() - 296),
        }),
        game: Some(Game {
            place_id: crate::mock::PLACE_ID,
            universe_id: None,
            name: crate::mock::PLACE_NAME.to_owned(),
            playing: Some(12_345),
        }),
        servers: Load::Ready(data::ServerPage {
            servers: (0..4)
                .map(|index| data::Server {
                    id: format!("preview-{index}"),
                    playing: 14 + index * 3,
                    max_players: 25,
                    ping: 42 + index * 7,
                    fps: 60.0,
                })
                .collect(),
        }),
        private_servers: Load::Ready(vec![data::PrivateServer {
            name: "Preview private server".to_owned(),
            playing: 4,
            max_players: 25,
            ping: 48,
            access_code: None,
        }]),
        badges: Load::Ready(
            crate::mock::BADGES
                .iter()
                .map(|badge| data::Badge {
                    id: badge.id,
                    name: badge.name.to_owned(),
                    description: badge.description.to_owned(),
                    rarity: 12.5,
                    awarded_count: 1_000,
                    awarded_at: badge.earned_on.map(str::to_owned),
                })
                .collect(),
        ),
        badge_awards_error: None,
        games: Load::Ready(preview_games()),
        games_error: None,
        history: Load::Ready(vec![data::HistoryGame {
            place_id: crate::mock::PLACE_ID,
            name: crate::mock::PLACE_NAME.to_owned(),
            last_played_at: data::seconds_since_epoch() - 296,
            server_count: 4,
            last_job_id: Some("preview".to_owned()),
        }]),
        friends: Load::Ready(vec![]),
    }
}

pub fn preview_games() -> Vec<Game> {
    crate::mock::GAMES
        .iter()
        .map(|game| Game {
            place_id: game.id,
            universe_id: None,
            name: game.name.to_owned(),
            playing: game
                .playing
                .trim_end_matches('K')
                .parse::<u64>()
                .ok()
                .map(|value| value * 1_000),
        })
        .collect()
}
