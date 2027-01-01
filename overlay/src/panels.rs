use gtk::prelude::*;
use overlay_config::{
    DockPosition, KeyDevice, KeyPreset, KeyStyle, MouseParts, OverlayPosition, PanelId, ThemePreset,
};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::app::{Overlay, PanelView};
use crate::data::{Badge, Friend, Game, HistoryGame, Load, PrivateServer, Server, Snapshot};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServersTab {
    Public,
    Private,
}

pub fn build(overlay: &Rc<Overlay>, id: PanelId) -> PanelView {
    let frame = gtk::Overlay::new();
    frame.add_css_class("overlay-panel");
    frame.set_size_request(320, 220);

    let body = gtk::Box::new(gtk::Orientation::Vertical, 0);
    frame.set_child(Some(&body));

    let header = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    header.add_css_class("overlay-header");
    header.set_margin_start(8);
    header.set_margin_end(8);
    let title = gtk::Label::new(Some(id.title()));
    title.add_css_class("overlay-title");
    title.set_xalign(0.0);
    title.set_hexpand(true);
    title.set_ellipsize(gtk::pango::EllipsizeMode::End);
    header.append(&title);

    let close = gtk::Button::from_icon_name("window-close-symbolic");
    close.set_tooltip_text(Some("Close panel"));
    close.add_css_class("overlay-button");
    if id.has_chrome() {
        header.append(&close);
    }
    body.append(&header);

    let scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vscrollbar_policy(gtk::PolicyType::Automatic)
        .overlay_scrolling(false)
        .propagate_natural_height(false)
        .vexpand(true)
        .build();
    let content = gtk::Box::new(gtk::Orientation::Vertical, 8);
    content.set_margin_top(10);
    content.set_margin_bottom(10);
    content.set_margin_start(10);
    content.set_margin_end(10);
    scroll.set_child(Some(&content));
    body.append(&scroll);

    let grip = gtk::DrawingArea::new();
    grip.set_content_width(16);
    grip.set_content_height(16);
    grip.add_css_class("overlay-grip");
    grip.set_halign(gtk::Align::End);
    grip.set_valign(gtk::Align::End);
    grip.set_can_target(true);
    grip.set_tooltip_text(Some("Resize panel"));
    grip.set_cursor_from_name(Some("se-resize"));
    grip.set_draw_func(|grip, cr, width, height| {
        let color = grip.color();
        cr.set_source_rgba(
            f64::from(color.red()),
            f64::from(color.green()),
            f64::from(color.blue()),
            0.45,
        );
        cr.set_line_width(1.0);
        for offset in [4.0, 8.0, 12.0] {
            cr.move_to(f64::from(width) - offset, f64::from(height) - 1.0);
            cr.line_to(f64::from(width) - 1.0, f64::from(height) - offset);
            let _ = cr.stroke();
        }
    });
    frame.add_overlay(&grip);

    frame.set_focusable(false);
    header.set_focusable(false);
    scroll.set_focusable(false);
    content.set_focusable(false);
    grip.set_focusable(false);
    close.set_focusable(true);

    let mut view = PanelView {
        frame,
        scroll: scroll.clone(),
        content: content.clone(),
        dynamic: gtk::Box::new(gtk::Orientation::Vertical, 6),
        notes: None,
    };
    content.append(&view.dynamic);
    view.dynamic.set_spacing(6);

    wire_header(overlay, id, &title);
    wire_resize(overlay, id, &grip);
    close.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| overlay.close_panel(id)
    ));

    if id == PanelId::Games {
        build_games_header(overlay, &view);
    }
    if id == PanelId::Notes {
        build_notes(overlay, &mut view);
    }
    view
}

fn display_choice(index: u32, displays: &[String]) -> String {
    if index == 0 {
        String::new()
    } else {
        displays
            .get((index - 1) as usize)
            .cloned()
            .unwrap_or_default()
    }
}

fn dragged_value(start: f32, offset: f64, scale: f32, min: f32, max: f32) -> f32 {
    (start + offset as f32 / scale).clamp(min, max)
}

fn wire_header(overlay: &Rc<Overlay>, id: PanelId, title: &gtk::Label) {
    let gesture = gtk::GestureDrag::new();
    let origin = Rc::new(Cell::new((0.0_f32, 0.0_f32)));
    gesture.connect_drag_begin(gtk::glib::clone!(
        #[strong]
        overlay,
        #[strong]
        origin,
        move |_, _, _| {
            if let Some(panel) = overlay.settings.borrow_mut().panel_mut(id) {
                origin.set((panel.x, panel.y));
            }
        }
    ));
    gesture.connect_drag_update(gtk::glib::clone!(
        #[strong]
        overlay,
        #[strong]
        origin,
        move |_, dx, dy| {
            let scale = overlay.scale();
            let (start_x, start_y) = origin.get();
            if let Some(panel) = overlay.settings.borrow_mut().panel_mut(id) {
                panel.x = dragged_value(start_x, dx, scale, -400.0, crate::app::DESIGN_WIDTH);
                panel.y = dragged_value(start_y, dy, scale, -200.0, crate::app::DESIGN_HEIGHT);
            }
            overlay.relayout();
        }
    ));
    gesture.connect_drag_end(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_, _, _| overlay.schedule_save()
    ));
    title.add_controller(gesture);
}

fn wire_resize(overlay: &Rc<Overlay>, id: PanelId, grip: &gtk::DrawingArea) {
    let gesture = gtk::GestureDrag::new();
    let origin = Rc::new(Cell::new((0.0_f32, 0.0_f32)));
    gesture.connect_drag_begin(gtk::glib::clone!(
        #[strong]
        overlay,
        #[strong]
        origin,
        move |_, _, _| {
            if let Some(panel) = overlay.settings.borrow_mut().panel_mut(id) {
                origin.set((panel.width, panel.height));
            }
        }
    ));
    gesture.connect_drag_update(gtk::glib::clone!(
        #[strong]
        overlay,
        #[strong]
        origin,
        move |_, dx, dy| {
            let scale = overlay.scale();
            let (start_width, start_height) = origin.get();
            if let Some(panel) = overlay.settings.borrow_mut().panel_mut(id) {
                panel.width =
                    dragged_value(start_width, dx, scale, 160.0, crate::app::DESIGN_WIDTH);
                panel.height =
                    dragged_value(start_height, dy, scale, 90.0, crate::app::DESIGN_HEIGHT);
            }
            overlay.relayout();
        }
    ));
    gesture.connect_drag_end(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_, _, _| overlay.schedule_save()
    ));
    grip.add_controller(gesture);
}

fn build_games_header(overlay: &Rc<Overlay>, view: &PanelView) {
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some("Search Roblox games…"));
    search.add_css_class("overlay-entry");
    search.set_hexpand(true);
    view.content.prepend(&search);
    let generation = Rc::new(Cell::new(0_u64));
    search.connect_search_changed(gtk::glib::clone!(
        #[strong]
        overlay,
        #[strong]
        generation,
        move |search| {
            let current = generation.get() + 1;
            generation.set(current);
            let query = search.text().to_string();
            let overlay = overlay.clone();
            let generation = generation.clone();
            gtk::glib::timeout_add_local_once(std::time::Duration::from_millis(300), move || {
                if generation.get() == current {
                    overlay.search_games(query);
                }
            });
        }
    ));
}

fn build_notes(overlay: &Rc<Overlay>, view: &mut PanelView) {
    let editor = gtk::TextView::new();
    editor.set_wrap_mode(gtk::WrapMode::WordChar);
    editor.add_css_class("overlay-entry");
    editor.set_vexpand(true);
    editor.set_top_margin(8);
    editor.set_bottom_margin(8);
    editor.set_left_margin(8);
    editor.set_right_margin(8);
    let buffer = editor.buffer();
    buffer.set_text(&overlay.notes.borrow().text);
    buffer.connect_changed(gtk::glib::clone!(
        #[strong]
        overlay,
        move |buffer| {
            let text = buffer
                .text(&buffer.start_iter(), &buffer.end_iter(), false)
                .to_string();
            overlay.notes.borrow_mut().edit(text);
            overlay.schedule_notes_save();
        }
    ));
    view.content.prepend(&editor);
    view.notes = Some(editor);
    view.frame.set_size_request(320, 260);
}

pub fn refresh(overlay: &Rc<Overlay>, id: PanelId, view: &PanelView) {
    match id {
        PanelId::Servers => refresh_servers(overlay, view),
        PanelId::Badges => refresh_badges(overlay, view),
        PanelId::Games => refresh_games(overlay, view),
        PanelId::Notes => refresh_notes(overlay, view),
        PanelId::History => refresh_history(overlay, view),
        PanelId::Settings => refresh_settings(overlay, view),
        PanelId::Browser => refresh_browser(overlay, view),
        PanelId::Privacy => refresh_privacy(overlay, view),
    }
}

fn refresh_servers(overlay: &Rc<Overlay>, view: &PanelView) {
    clear(&view.dynamic);
    let snapshot = overlay.data.borrow().clone();
    let tabs = gtk::Box::new(gtk::Orientation::Horizontal, 4);
    let private = gtk::ToggleButton::with_label("Private");
    let public = gtk::ToggleButton::with_label("Public");
    public.set_group(Some(&private));
    for button in [&private, &public] {
        button.add_css_class("overlay-button");
    }
    private.set_active(overlay.servers_tab.get() == ServersTab::Private);
    public.set_active(overlay.servers_tab.get() == ServersTab::Public);
    tabs.append(&private);
    tabs.append(&public);
    view.dynamic.append(&tabs);

    let filters = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let most = gtk::CheckButton::with_label("Most players");
    most.set_active(overlay.servers_most_players.get());
    filters.append(&most);
    if overlay.servers_tab.get() == ServersTab::Public {
        view.dynamic.append(&filters);
    }

    private.connect_toggled(gtk::glib::clone!(
        #[strong]
        overlay,
        move |button| {
            if button.is_active() {
                overlay.servers_tab.set(ServersTab::Private);
                overlay.refresh_panel(PanelId::Servers);
            }
        }
    ));
    public.connect_toggled(gtk::glib::clone!(
        #[strong]
        overlay,
        move |button| {
            if button.is_active() {
                overlay.servers_tab.set(ServersTab::Public);
                overlay.refresh_panel(PanelId::Servers);
            }
        }
    ));
    most.connect_toggled(gtk::glib::clone!(
        #[strong]
        overlay,
        move |button| {
            overlay.servers_most_players.set(button.is_active());
            overlay.refresh_panel(PanelId::Servers);
        }
    ));

    match overlay.servers_tab.get() {
        ServersTab::Private => {
            match &snapshot.private_servers {
                Load::Loading => view.dynamic.append(&muted("Loading private servers…")),
                Load::Failed(error) => view.dynamic.append(&muted(error)),
                Load::Ready(servers) if servers.is_empty() => {
                    view.dynamic.append(&muted("No private servers available."))
                }
                Load::Ready(servers) => {
                    for server in servers {
                        view.dynamic.append(&private_server_row(overlay, server));
                    }
                }
            }
            if let Some(error) = &snapshot.private_servers_error {
                view.dynamic.append(&muted(error));
            }
        }
        ServersTab::Public => {
            match &snapshot.servers {
                Load::Loading => view.dynamic.append(&muted("Loading public servers…")),
                Load::Failed(error) => view.dynamic.append(&muted(error)),
                Load::Ready(page) => {
                    let mut servers: Vec<&Server> = page
                        .servers
                        .iter()
                        .filter(|server| {
                            server.max_players == 0 || server.playing < server.max_players
                        })
                        .collect();
                    if overlay.servers_most_players.get() {
                        servers.sort_by_key(|server| std::cmp::Reverse(server.playing));
                    }
                    if servers.is_empty() {
                        view.dynamic.append(&muted("No matching public servers."));
                    }
                    for server in servers {
                        view.dynamic
                            .append(&public_server_row(overlay, &snapshot, server));
                    }
                    let order = crate::data::ServerOrder::for_most_players(
                        overlay.servers_most_players.get(),
                    );
                    if page.has_more(order) {
                        let loading = overlay.servers_more_loading.get();
                        let more = gtk::Button::with_label(if loading {
                            "Loading more…"
                        } else {
                            "Load more"
                        });
                        more.add_css_class("overlay-button");
                        more.set_halign(gtk::Align::Center);
                        more.set_sensitive(!loading);
                        more.connect_clicked(gtk::glib::clone!(
                            #[strong]
                            overlay,
                            move |_| overlay.load_more_servers()
                        ));
                        view.dynamic.append(&more);
                    }
                }
            }
            let error = overlay.servers_more_error.borrow().clone();
            if let Some(error) = error {
                view.dynamic.append(&muted(&error));
            }
        }
    }
}

fn private_server_row(overlay: &Rc<Overlay>, server: &PrivateServer) -> gtk::Box {
    let card = card();
    let top = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let name = label(&server.name, "overlay-title");
    name.set_hexpand(true);
    name.set_xalign(0.0);
    top.append(&name);
    top.append(&chip(&format!("{}/{}", server.playing, server.max_players)));
    card.append(&top);
    let details = if server.game_name.trim().is_empty() {
        format!("{} ms ping · {}", server.ping, latency_label(server))
    } else {
        format!(
            "{} · {} ms ping · {}",
            server.game_name,
            server.ping,
            latency_label(server)
        )
    };
    card.append(&muted(&details));
    let join = gtk::Button::with_label("Join");
    join.add_css_class("overlay-button");
    join.set_halign(gtk::Align::End);
    let place_id = server.place_id;
    let access = server.access_code.clone();
    join.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| overlay.join(place_id, None, access.as_deref())
    ));
    card.append(&join);
    card
}

fn latency_label(server: &PrivateServer) -> &'static str {
    if server.ping < 60 {
        "excellent"
    } else if server.ping < 120 {
        "good"
    } else {
        "high latency"
    }
}

fn public_server_row(overlay: &Rc<Overlay>, snapshot: &Snapshot, server: &Server) -> gtk::Box {
    let card = card();
    let top = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let current = snapshot
        .current_server()
        .is_some_and(|current| current.id == server.id);
    let title = if current {
        "Current server".to_owned()
    } else {
        format!("Server {}", short_id(&server.id))
    };
    let name = label(&title, "overlay-title");
    name.set_hexpand(true);
    name.set_xalign(0.0);
    top.append(&name);
    top.append(&chip(&format!("{}/{}", server.playing, server.max_players)));
    card.append(&top);
    card.append(&muted(&format!(
        "{} ms ping · {:.0} FPS",
        server.ping, server.fps
    )));
    let join = gtk::Button::with_label(if current { "Rejoin" } else { "Join" });
    join.add_css_class("overlay-button");
    join.set_halign(gtk::Align::End);
    let place_id = session_place_id(snapshot);
    let id = server.id.clone();
    join.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| overlay.join(place_id, Some(&id), None)
    ));
    card.append(&join);
    if current {
        card.add_css_class("overlay-card-current");
    }
    card
}

fn refresh_badges(overlay: &Rc<Overlay>, view: &PanelView) {
    clear(&view.dynamic);
    let snapshot = overlay.data.borrow().clone();
    let artwork = overlay.artwork.borrow();
    match &snapshot.badges {
        Load::Loading => view.dynamic.append(&muted("Loading badges…")),
        Load::Failed(error) => view.dynamic.append(&muted(error)),
        Load::Ready(badges) if badges.is_empty() => view
            .dynamic
            .append(&muted("No badges earned in this game.")),
        Load::Ready(badges) => {
            for badge in badges {
                view.dynamic
                    .append(&badge_row(badge, artwork.badges.get(&badge.id)));
            }
        }
    }
    if let Some(error) = &snapshot.badge_awards_error {
        view.dynamic.append(&muted(error));
    }
}

fn badge_row(badge: &Badge, texture: Option<&gtk::gdk::Texture>) -> gtk::Box {
    let card = card();
    let top = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    top.append(&avatar(texture, &initials(&badge.name), 28));
    let names = gtk::Box::new(gtk::Orientation::Vertical, 1);
    names.set_hexpand(true);
    names.append(&label(&badge.name, "overlay-title"));
    names.append(&muted(&badge.description));
    top.append(&names);
    card.append(&top);
    card.append(&muted(&format!(
        "{:.1}% of players · {} awarded{}",
        badge.rarity,
        badge.awarded_count,
        badge
            .awarded_at
            .as_ref()
            .map(|date| format!(" · {date}"))
            .unwrap_or_default()
    )));
    card
}

fn refresh_games(overlay: &Rc<Overlay>, view: &PanelView) {
    clear(&view.dynamic);
    let snapshot = overlay.data.borrow().clone();
    let search = overlay.games_search.borrow().clone();
    let query = overlay.games_query.borrow().clone();
    let settings = overlay.settings();
    let games = if query.trim().is_empty() {
        snapshot.games.clone()
    } else {
        search
    };
    match &games {
        Load::Loading => view.dynamic.append(&muted("Loading games…")),
        Load::Failed(error) => view.dynamic.append(&muted(error)),
        Load::Ready(games) if games.is_empty() => view.dynamic.append(&muted("No games found.")),
        Load::Ready(games) => {
            let mut games: Vec<&Game> = games.iter().collect();
            games.sort_by_key(|game| {
                (
                    !settings.favorites.contains(&game.place_id),
                    game.name.to_lowercase(),
                )
            });
            for game in games {
                view.dynamic.append(&game_row(overlay, game));
            }
        }
    }
    if let Some(error) = &snapshot.games_error {
        view.dynamic.append(&muted(error));
    }
}

fn game_row(overlay: &Rc<Overlay>, game: &Game) -> gtk::Box {
    let card = card();
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let texture = overlay.artwork.borrow().places.get(&game.place_id).cloned();
    row.append(&avatar(texture.as_ref(), &initials(&game.name), 34));
    let text = gtk::Box::new(gtk::Orientation::Vertical, 1);
    text.set_hexpand(true);
    text.append(&label(&game.name, "overlay-title"));
    if let Some(playing) = game.playing {
        text.append(&muted(&format!("{playing} playing")));
    }
    row.append(&text);
    let favorite = gtk::ToggleButton::new();
    favorite.set_icon_name(if overlay.settings().favorites.contains(&game.place_id) {
        "starred-symbolic"
    } else {
        "non-starred-symbolic"
    });
    favorite.set_active(overlay.settings().favorites.contains(&game.place_id));
    favorite.add_css_class("overlay-button");
    favorite.set_tooltip_text(Some("Favorite"));
    let place_id = game.place_id;
    favorite.connect_toggled(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| overlay.toggle_favorite(place_id)
    ));
    row.append(&favorite);
    let join = gtk::Button::with_label("Join");
    join.add_css_class("overlay-button");
    join.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| overlay.join(place_id, None, None)
    ));
    row.append(&join);
    card.append(&row);
    card
}

fn refresh_notes(overlay: &Rc<Overlay>, view: &PanelView) {
    clear(&view.dynamic);
    let saved = overlay.notes.borrow().saved_label();
    view.dynamic.append(&muted(&saved));
    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let save = gtk::Button::with_label("Save now");
    save.add_css_class("overlay-button");
    save.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| overlay.save_notes()
    ));
    let clear_notes = gtk::Button::with_label("Clear");
    clear_notes.add_css_class("overlay-button");
    let view_notes = view.notes.clone();
    clear_notes.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        #[strong]
        view_notes,
        move |_| {
            overlay.notes.borrow_mut().clear();
            if let Some(editor) = &view_notes {
                editor.buffer().set_text("");
            }
            overlay.save_notes();
        }
    ));
    actions.append(&save);
    actions.append(&clear_notes);
    view.dynamic.append(&actions);
}

fn refresh_history(overlay: &Rc<Overlay>, view: &PanelView) {
    clear(&view.dynamic);
    let snapshot = overlay.data.borrow().clone();
    let settings = overlay.settings();
    match &snapshot.history {
        Load::Loading => view.dynamic.append(&muted("Loading history…")),
        Load::Failed(error) => view.dynamic.append(&muted(error)),
        Load::Ready(history) => {
            let visible: Vec<&HistoryGame> = history
                .iter()
                .filter(|game| !settings.hidden_history.contains(&game.place_id))
                .collect();
            if visible.is_empty() {
                view.dynamic.append(&muted("No recent games."));
            }
            for game in visible {
                view.dynamic.append(&history_row(overlay, game));
            }
            if !settings.hidden_history.is_empty() {
                let restore = gtk::Button::with_label("Show hidden history");
                restore.add_css_class("overlay-button");
                restore.connect_clicked(gtk::glib::clone!(
                    #[strong]
                    overlay,
                    move |_| overlay.restore_history()
                ));
                view.dynamic.append(&restore);
            }
            if !history.is_empty() {
                let clear_history = gtk::Button::with_label("Clear history");
                clear_history.add_css_class("overlay-button");
                clear_history.connect_clicked(gtk::glib::clone!(
                    #[strong]
                    overlay,
                    move |_| overlay.clear_history()
                ));
                view.dynamic.append(&clear_history);
            }
        }
    }
}

fn history_row(overlay: &Rc<Overlay>, game: &HistoryGame) -> gtk::Box {
    let card = card();
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let texture = overlay.artwork.borrow().places.get(&game.place_id).cloned();
    row.append(&avatar(texture.as_ref(), &initials(&game.name), 32));
    let text = gtk::Box::new(gtk::Orientation::Vertical, 1);
    text.set_hexpand(true);
    text.append(&label(&game.name, "overlay-title"));
    text.append(&muted(&format!(
        "{} · {} servers",
        time_ago(game.last_played_at),
        game.server_count
    )));
    row.append(&text);
    let join = gtk::Button::with_label("Join");
    join.add_css_class("overlay-button");
    let place_id = game.place_id;
    let job = game.last_job_id.clone();
    join.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| overlay.join(place_id, job.as_deref(), None)
    ));
    row.append(&join);
    let hide = gtk::Button::from_icon_name("window-close-symbolic");
    hide.add_css_class("overlay-button");
    hide.set_tooltip_text(Some("Hide from history"));
    let id = game.place_id;
    hide.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| overlay.hide_history(id)
    ));
    row.append(&hide);
    card.append(&row);
    card
}

fn refresh_settings(overlay: &Rc<Overlay>, view: &PanelView) {
    if view.dynamic.first_child().is_some() {
        return;
    }
    let settings = overlay.settings();
    let theme_box = form_row(
        "Theme",
        &dropdown(
            ThemePreset::ALL.map(ThemePreset::label),
            ThemePreset::ALL
                .iter()
                .position(|preset| *preset == settings.theme.preset)
                .unwrap_or(1) as u32,
            gtk::glib::clone!(
                #[strong]
                overlay,
                move |index| {
                    overlay.update_settings(|settings| {
                        settings.theme =
                            crate::theme::preset(ThemePreset::ALL[index as usize], &settings.theme);
                    });
                    let overlay = overlay.clone();
                    gtk::glib::idle_add_local_once(move || {
                        overlay.rebuild_panel(PanelId::Settings)
                    });
                }
            ),
        ),
    );
    view.dynamic.append(&theme_box);
    view.dynamic.append(&slider_row(
        "Opacity",
        0.35,
        1.0,
        0.01,
        settings.appearance.opacity as f64,
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |value| {
                overlay.update_settings(|settings| settings.appearance.opacity = value as f32);
            }
        ),
    ));
    view.dynamic.append(&slider_row(
        "Scale",
        0.8,
        1.4,
        0.01,
        settings.appearance.scale as f64,
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |value| {
                overlay.update_settings(|settings| settings.appearance.scale = value as f32);
            }
        ),
    ));
    view.dynamic.append(&slider_row(
        "Corner radius",
        0.0,
        20.0,
        1.0,
        settings.appearance.corner_radius as f64,
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |value| {
                overlay
                    .update_settings(|settings| settings.appearance.corner_radius = value as f32);
            }
        ),
    ));
    view.dynamic.append(&slider_row(
        "Border",
        0.0,
        4.0,
        0.5,
        settings.appearance.border_width as f64,
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |value| {
                overlay.update_settings(|settings| settings.appearance.border_width = value as f32);
            }
        ),
    ));
    view.dynamic.append(&switch_row(
        "Animations",
        settings.animations(),
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |active| {
                overlay.update_settings(|settings| settings.appearance.animations = active);
            }
        ),
    ));
    view.dynamic.append(&switch_row(
        "Shadow",
        settings.appearance.shadow,
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |active| {
                overlay.update_settings(|settings| settings.appearance.shadow = active);
            }
        ),
    ));
    view.dynamic.append(&separator());
    view.dynamic.append(&label("Position", "overlay-title"));
    view.dynamic.append(&form_row(
        "Anchor",
        &dropdown(
            OverlayPosition::ALL.map(OverlayPosition::label),
            OverlayPosition::ALL
                .iter()
                .position(|position| *position == settings.position)
                .unwrap_or(0) as u32,
            gtk::glib::clone!(
                #[strong]
                overlay,
                move |index| {
                    overlay.update_settings(|settings| {
                        settings.position = OverlayPosition::ALL[index as usize];
                    });
                }
            ),
        ),
    ));
    view.dynamic.append(&spin_row(
        "Margin X",
        0.0,
        800.0,
        1.0,
        settings.margin_x as f64,
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |value| {
                overlay.update_settings(|settings| settings.margin_x = value as f32);
            }
        ),
    ));
    view.dynamic.append(&spin_row(
        "Margin Y",
        0.0,
        800.0,
        1.0,
        settings.margin_y as f64,
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |value| {
                overlay.update_settings(|settings| settings.margin_y = value as f32);
            }
        ),
    ));
    let displays = crate::layer::display_names(&overlay.window);
    let mut display_labels: Vec<String> = vec!["Primary output".to_owned()];
    display_labels.extend(displays.iter().cloned());
    let selected = displays
        .iter()
        .position(|display| display == &settings.display)
        .map(|index| index as u32 + 1)
        .unwrap_or(0);
    view.dynamic.append(&form_row(
        "Display",
        &dropdown(
            &display_labels,
            selected,
            gtk::glib::clone!(
                #[strong]
                overlay,
                move |index| {
                    let display =
                        display_choice(index, &crate::layer::display_names(&overlay.window));
                    overlay.update_settings(|settings| settings.display = display);
                }
            ),
        ),
    ));
    view.dynamic.append(&separator());
    view.dynamic.append(&label("Interaction", "overlay-title"));
    view.dynamic.append(&switch_row(
        "Dock visible",
        settings.dock_visible,
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |active| {
                overlay.update_settings(|settings| settings.dock_visible = active);
                if let Some(dock) = overlay.dock.borrow().as_ref() {
                    dock.container.set_visible(active);
                }
                overlay.schedule_input_region();
            }
        ),
    ));
    view.dynamic.append(&form_row(
        "Dock side",
        &dropdown(
            DockPosition::ALL.map(DockPosition::label),
            DockPosition::ALL
                .iter()
                .position(|position| *position == settings.dock.position)
                .unwrap_or(0) as u32,
            gtk::glib::clone!(
                #[strong]
                overlay,
                move |index| {
                    overlay.update_settings(|settings| {
                        settings.dock.position = DockPosition::ALL[index as usize];
                    });
                }
            ),
        ),
    ));
    let click_through = switch_row(
        "Click-through",
        overlay.passive.get(),
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |active| overlay.set_passive(active)
        ),
    );
    if overlay.layer_state != crate::layer::LayerState::LayerShell
        && let Some(control) = click_through.last_child()
    {
        control.set_sensitive(false);
    }
    view.dynamic.append(&click_through);
    view.dynamic.append(&muted(
        if overlay.layer_state == crate::layer::LayerState::LayerShell {
            "Click-through lets the game receive mouse input. Use the shortcut or DBus to turn it off."
        } else {
            "Click-through needs a Wayland layer surface. The normal GTK window always receives mouse input."
        },
    ));
    let shortcut = form_row(
        "KWin shortcut",
        &label("System Settings → Shortcuts", "overlay-secondary"),
    );
    view.dynamic.append(&shortcut);
    let note = muted(
        if overlay.layer_state == crate::layer::LayerState::LayerShell {
            "Runs above Roblox on Wayland."
        } else {
            "Opens as a normal window on this desktop."
        },
    );
    view.dynamic.append(&note);
    view.dynamic.append(&separator());
    view.dynamic
        .append(&label("Keys and mouse", "overlay-title"));
    view.dynamic.append(&switch_row(
        "Show keys and mouse",
        settings.keys.enabled,
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |active| {
                overlay.update_settings(|settings| settings.keys.enabled = active);
            }
        ),
    ));
    view.dynamic.append(&form_row(
        "Style",
        &dropdown(
            KeyStyle::ALL.map(KeyStyle::label),
            KeyStyle::ALL
                .iter()
                .position(|style| *style == settings.keys.style)
                .unwrap_or(0) as u32,
            gtk::glib::clone!(
                #[strong]
                overlay,
                move |index| {
                    let style = KeyStyle::ALL[index as usize];
                    overlay.update_settings(|settings| settings.keys.style = style);
                }
            ),
        ),
    ));
    view.dynamic.append(&form_row(
        "Keys",
        &dropdown(
            KeyPreset::ALL.map(KeyPreset::label),
            KeyPreset::ALL
                .iter()
                .position(|preset| *preset == settings.keys.preset)
                .unwrap_or(1) as u32,
            gtk::glib::clone!(
                #[strong]
                overlay,
                move |index| {
                    let preset = KeyPreset::ALL[index as usize];
                    overlay.update_settings(|settings| settings.keys.preset = preset);
                }
            ),
        ),
    ));
    view.dynamic.append(&form_row(
        "Mouse",
        &dropdown(
            MouseParts::ALL.map(MouseParts::label),
            MouseParts::ALL
                .iter()
                .position(|mouse| *mouse == settings.keys.mouse)
                .unwrap_or(2) as u32,
            gtk::glib::clone!(
                #[strong]
                overlay,
                move |index| {
                    let mouse = MouseParts::ALL[index as usize];
                    overlay.update_settings(|settings| settings.keys.mouse = mouse);
                }
            ),
        ),
    ));
    view.dynamic.append(&form_row(
        "Device",
        &dropdown(
            KeyDevice::ALL.map(KeyDevice::label),
            KeyDevice::ALL
                .iter()
                .position(|device| *device == settings.keys.device)
                .unwrap_or(0) as u32,
            gtk::glib::clone!(
                #[strong]
                overlay,
                move |index| {
                    let device = KeyDevice::ALL[index as usize];
                    overlay.update_settings(|settings| settings.keys.device = device);
                }
            ),
        ),
    ));
    let edit_keys = gtk::Button::with_label("Edit overlays");
    edit_keys.add_css_class("overlay-button");
    edit_keys.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| overlay.set_editing(true)
    ));
    view.dynamic.append(&edit_keys);
    let input_devices = overlay
        .input
        .devices
        .load(std::sync::atomic::Ordering::Relaxed);
    view.dynamic.append(&muted(
        if input_devices > 0 {
            "Press F8 in game to move, resize and switch overlays. Hover the keys to change them."
        } else {
            "Press F8 in game to edit. Quadra needs read access to /dev/input to show keys while Roblox has focus."
        },
    ));
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let restore = gtk::Button::with_label("Reset panels");
    restore.add_css_class("overlay-button");
    restore.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| {
            overlay.settings.borrow_mut().restore_default_panels();
            overlay.apply_settings();
            overlay.rebuild_panel(PanelId::Settings);
            overlay.schedule_save();
        }
    ));
    let hide = gtk::Button::with_label("Hide overlay");
    hide.add_css_class("overlay-button");
    hide.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| overlay.hide()
    ));
    buttons.append(&restore);
    buttons.append(&hide);
    view.dynamic.append(&buttons);
}

fn refresh_browser(overlay: &Rc<Overlay>, view: &PanelView) {
    if view.dynamic.first_child().is_some() {
        return;
    }
    let entry = gtk::Entry::new();
    entry.set_placeholder_text(Some("https://www.roblox.com"));
    entry.add_css_class("overlay-entry");
    entry.set_hexpand(true);
    let open = gtk::Button::with_label("Open");
    open.add_css_class("overlay-button");
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    bar.append(&entry);
    bar.append(&open);
    view.dynamic.append(&bar);
    view.dynamic.append(&muted(
        "The overlay can't host a browser surface without breaking its layer role. Addresses open in your default browser.",
    ));
    let overlay_open = overlay.clone();
    let entry_open = entry.clone();
    open.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay_open,
        move |_| open_address(&overlay_open, &entry_open.text())
    ));
    entry.connect_activate(gtk::glib::clone!(
        #[strong]
        overlay_open,
        move |entry| open_address(&overlay_open, &entry.text())
    ));
}

fn open_address(overlay: &Rc<Overlay>, address: &str) {
    let address = address.trim();
    if address.is_empty() {
        return;
    }
    let url = if address.starts_with("http://") || address.starts_with("https://") {
        address.to_owned()
    } else {
        format!("https://{address}")
    };
    match std::process::Command::new("xdg-open").arg(&url).spawn() {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
        Err(error) => overlay.toast(&format!("Couldn't open browser: {error}")),
    }
}

fn refresh_privacy(overlay: &Rc<Overlay>, view: &PanelView) {
    clear(&view.dynamic);
    let snapshot = overlay.data.borrow().clone();
    view.dynamic.append(&muted(
        "Roblox controls who can see that you're online. Quadra and this overlay don't change that setting.",
    ));
    let link = gtk::LinkButton::with_label(
        "https://www.roblox.com/my/account#!/privacy",
        "Roblox privacy settings",
    );
    link.add_css_class("overlay-button");
    view.dynamic.append(&link);
    view.dynamic.append(&separator());
    view.dynamic
        .append(&label("Online friends", "overlay-title"));
    match &snapshot.friends {
        Load::Loading => view.dynamic.append(&muted("Loading friends…")),
        Load::Failed(error) => view.dynamic.append(&muted(error)),
        Load::Ready(friends) if friends.is_empty() => {
            view.dynamic.append(&muted("No friends online."))
        }
        Load::Ready(friends) => {
            for friend in friends {
                view.dynamic.append(&friend_row(overlay, friend));
            }
        }
    }
}

fn friend_row(overlay: &Rc<Overlay>, friend: &Friend) -> gtk::Box {
    let card = card();
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let texture = overlay.artwork.borrow().friends.get(&friend.id).cloned();
    row.append(&avatar(
        texture.as_ref(),
        &initials(&friend.display_name),
        28,
    ));
    let text = gtk::Box::new(gtk::Orientation::Vertical, 1);
    text.set_hexpand(true);
    text.append(&label(&friend.display_name, "overlay-title"));
    text.append(&muted(
        &friend
            .location
            .clone()
            .unwrap_or_else(|| friend.presence.clone()),
    ));
    row.append(&text);
    if let (Some(place_id), Some(job_id)) = (friend.place_id, friend.job_id.clone()) {
        let join = gtk::Button::with_label("Join");
        join.add_css_class("overlay-button");
        join.connect_clicked(gtk::glib::clone!(
            #[strong]
            overlay,
            move |_| overlay.join(place_id, Some(&job_id), None)
        ));
        row.append(&join);
    }
    card.append(&row);
    card
}

fn form_row(text: &str, control: &impl IsA<gtk::Widget>) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let label = label(text, "overlay-secondary");
    label.set_xalign(0.0);
    label.set_hexpand(true);
    row.append(&label);
    row.append(control);
    row
}

fn dropdown(
    labels: impl IntoIterator<Item = impl AsRef<str>>,
    selected: u32,
    change: impl Fn(u32) + 'static,
) -> gtk::DropDown {
    let labels: Vec<String> = labels
        .into_iter()
        .map(|label| label.as_ref().to_owned())
        .collect();
    let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
    let dropdown = gtk::DropDown::from_strings(&refs);
    dropdown.set_selected(selected);
    dropdown.add_css_class("overlay-entry");
    dropdown.connect_selected_notify(move |dropdown| change(dropdown.selected()));
    dropdown
}

fn slider_row(
    title: &str,
    min: f64,
    max: f64,
    step: f64,
    value: f64,
    change: impl Fn(f64) + 'static,
) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let label = label(title, "overlay-secondary");
    label.set_xalign(0.0);
    row.append(&label);
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, min, max, step);
    scale.set_value(value);
    scale.set_draw_value(false);
    scale.set_hexpand(true);
    scale.add_css_class("overlay-scale");
    scale.connect_value_changed(move |scale| change(scale.value()));
    row.append(&scale);
    row
}

fn spin_row(
    title: &str,
    min: f64,
    max: f64,
    step: f64,
    value: f64,
    change: impl Fn(f64) + 'static,
) -> gtk::Box {
    let spin = gtk::SpinButton::with_range(min, max, step);
    spin.set_value(value);
    spin.set_numeric(true);
    spin.add_css_class("overlay-entry");
    spin.connect_value_changed(move |spin| change(spin.value()));
    form_row(title, &spin)
}

fn switch_row(title: &str, active: bool, change: impl Fn(bool) + 'static) -> gtk::Box {
    let switch = gtk::Switch::new();
    switch.set_active(active);
    switch.set_halign(gtk::Align::End);
    switch.connect_active_notify(move |switch| change(switch.is_active()));
    form_row(title, &switch)
}

fn card() -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 4);
    card.add_css_class("overlay-card");
    card.set_margin_top(2);
    card.set_margin_bottom(2);
    card
}

fn chip(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("overlay-chip");
    label
}

fn label(text: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.add_css_class(class);
    label.set_wrap(true);
    label.set_xalign(0.0);
    label
}

fn muted(text: &str) -> gtk::Label {
    label(text, "overlay-caption")
}

fn separator() -> gtk::Separator {
    let separator = gtk::Separator::new(gtk::Orientation::Horizontal);
    separator.add_css_class("overlay-separator");
    separator
}

fn avatar(texture: Option<&gtk::gdk::Texture>, initials: &str, size: i32) -> gtk::Widget {
    if let Some(texture) = texture {
        let image = gtk::Image::from_paintable(Some(texture));
        image.set_pixel_size(size);
        image.add_css_class("overlay-avatar");
        image.upcast()
    } else {
        let label = gtk::Label::new(Some(initials));
        label.add_css_class("overlay-avatar-fallback");
        label.set_size_request(size, size);
        label.upcast()
    }
}

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

fn short_id(id: &str) -> String {
    id.chars().take(8).collect()
}

fn session_place_id(snapshot: &Snapshot) -> u64 {
    snapshot
        .session
        .as_ref()
        .map(|session| session.place_id)
        .or_else(|| snapshot.game.as_ref().map(|game| game.place_id))
        .unwrap_or(0)
}

fn time_ago(timestamp: i64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(timestamp);
    let seconds = (now - timestamp).max(0);
    if seconds < 60 {
        "just now".to_owned()
    } else if seconds < 3_600 {
        format!("{}m ago", seconds / 60)
    } else if seconds < 86_400 {
        format!("{}h ago", seconds / 3_600)
    } else {
        format!("{}d ago", seconds / 86_400)
    }
}

#[cfg(test)]
mod drag_tests {
    use super::dragged_value;

    #[test]
    fn primary_output_choice_selects_an_empty_display_name() {
        let displays = vec!["DP-1".to_owned(), "HDMI-A-1".to_owned()];
        assert_eq!(super::display_choice(0, &displays), "");
        assert_eq!(super::display_choice(1, &displays), "DP-1");
        assert_eq!(super::display_choice(2, &displays), "HDMI-A-1");
        assert_eq!(super::display_choice(9, &displays), "");
    }

    #[test]
    fn drag_updates_use_the_start_value() {
        assert_eq!(dragged_value(100.0, 10.0, 1.0, -400.0, 1600.0), 110.0);
        assert_eq!(dragged_value(100.0, 20.0, 1.0, -400.0, 1600.0), 120.0);
    }

    #[test]
    fn drag_updates_follow_scale_and_clamp() {
        assert_eq!(dragged_value(100.0, 20.0, 2.0, -400.0, 1600.0), 110.0);
        assert_eq!(dragged_value(1590.0, 100.0, 1.0, -400.0, 1600.0), 1600.0);
        assert_eq!(dragged_value(170.0, -100.0, 1.0, 160.0, 1600.0), 160.0);
    }
}
