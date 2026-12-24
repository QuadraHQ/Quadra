use gtk::prelude::*;
use overlay_config::{DockPosition, PanelId};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::app::{DockView, Overlay};
use crate::data::{Auth, Load};

pub fn build(overlay: &Rc<Overlay>) -> DockView {
    let container = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    container.add_css_class("overlay-dock");
    container.set_halign(gtk::Align::Center);
    container.set_valign(gtk::Align::End);
    container.set_can_target(true);

    let player = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let avatar = gtk::Box::new(gtk::Orientation::Vertical, 0);
    avatar.set_size_request(36, 36);
    avatar.set_valign(gtk::Align::Center);
    let avatar_image = gtk::Image::new();
    avatar_image.add_css_class("overlay-avatar");
    avatar_image.set_pixel_size(34);
    avatar.append(&avatar_image);
    player.append(&avatar);

    let identity = gtk::Box::new(gtk::Orientation::Vertical, 0);
    identity.set_valign(gtk::Align::Center);
    let player_name = gtk::Label::new(Some("Not signed in"));
    player_name.add_css_class("overlay-title");
    player_name.set_xalign(0.0);
    let player_handle = gtk::Label::new(Some("Roblox"));
    player_handle.add_css_class("overlay-caption");
    player_handle.set_xalign(0.0);
    identity.append(&player_name);
    identity.append(&player_handle);
    player.append(&identity);
    container.append(&player);

    let session_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    session_box.set_valign(gtk::Align::Center);
    session_box.set_margin_start(8);
    let game = gtk::Label::new(Some("No game running"));
    game.add_css_class("overlay-caption");
    game.set_xalign(0.0);
    game.set_ellipsize(gtk::pango::EllipsizeMode::End);
    let session = gtk::Label::new(Some(""));
    session.add_css_class("overlay-caption");
    session.set_xalign(0.0);
    session_box.append(&game);
    session_box.append(&session);
    container.append(&session_box);

    let separator = gtk::Separator::new(gtk::Orientation::Vertical);
    separator.add_css_class("overlay-separator");
    separator.set_margin_start(4);
    separator.set_margin_end(4);
    container.append(&separator);

    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    buttons.set_valign(gtk::Align::Center);
    let mut map = HashMap::new();
    for id in PanelId::ALL {
        let button = gtk::ToggleButton::new();
        button.set_icon_name(icon_for(id));
        button.set_tooltip_text(Some(id.title()));
        button.add_css_class("overlay-button");
        button.set_active(overlay.settings().open(id));
        button.connect_toggled(gtk::glib::clone!(
            #[strong]
            overlay,
            move |button| {
                if button.is_active() != overlay.settings().open(id) {
                    overlay.toggle_panel(id);
                }
            }
        ));
        buttons.append(&button);
        map.insert(id, button);
    }
    container.append(&buttons);

    let hide = gtk::Button::from_icon_name("window-close-symbolic");
    hide.set_tooltip_text(Some("Hide overlay"));
    hide.add_css_class("overlay-button");
    hide.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| overlay.hide()
    ));
    container.append(&hide);

    DockView {
        container,
        avatar: avatar_image,
        player_name,
        player_handle,
        game,
        session,
        buttons: map,
    }
}

pub fn refresh(overlay: &Overlay) {
    let dock_ref = overlay.dock.borrow();
    let Some(dock) = dock_ref.as_ref() else {
        return;
    };
    let settings = overlay.settings();
    dock.container.set_visible(settings.dock_visible);
    dock.container.set_valign(match settings.dock.position {
        DockPosition::Top => gtk::Align::Start,
        DockPosition::Bottom => gtk::Align::End,
    });
    let (surface_width, surface_height) = overlay.surface_size();
    let margin = (18.0 * overlay.scale()).round() as i32;
    let width = if settings.dock.width > 0.0 {
        ((settings.dock.width * overlay.scale()).round() as i32)
            .min((surface_width - margin * 2).max(0))
    } else {
        -1
    };
    let height = if settings.dock.height > 0.0 {
        ((settings.dock.height * overlay.scale()).round() as i32)
            .min((surface_height - margin * 2).max(0))
    } else {
        -1
    };
    dock.container.set_size_request(width, height);
    for (id, button) in &dock.buttons {
        let open = settings.open(*id);
        if button.is_active() != open {
            button.set_active(open);
        }
    }

    let snapshot = overlay.data.borrow();
    let artwork = overlay.artwork.borrow();
    dock.avatar.set_paintable(
        artwork
            .avatar
            .as_ref()
            .map(|texture| texture.upcast_ref::<gtk::gdk::Paintable>()),
    );
    drop(artwork);

    match &snapshot.auth {
        Auth::SignedIn(user) => {
            dock.player_name.set_text(&user.display_name);
            dock.player_handle.set_text(&format!("@{}", user.name));
        }
        Auth::Failed(error) => {
            dock.player_name.set_text("Session unavailable");
            dock.player_handle.set_text(error);
        }
        Auth::SignedOut => {
            dock.player_name.set_text("Not signed in");
            dock.player_handle.set_text("Open Roblox through Quadra");
        }
    }

    let game_name = snapshot.game_name().unwrap_or("Roblox");
    dock.game.set_text(game_name);
    if let Some(session) = &snapshot.session {
        let elapsed = session
            .started_at
            .map(|started| now_seconds().saturating_sub(started))
            .unwrap_or(0);
        let server = snapshot
            .current_server()
            .map(|server| format!(" · {} ms", server.ping))
            .unwrap_or_default();
        dock.session.set_text(&format!(
            "{} · {}{}",
            format_elapsed(elapsed),
            session_label(&snapshot),
            server
        ));
    } else if let Load::Ready(history) = &snapshot.history
        && let Some(game) = history.first()
    {
        dock.session.set_text(&format!("Last played {}", game.name));
    } else {
        dock.session.set_text("");
    }
}

fn session_label(snapshot: &crate::data::Snapshot) -> &'static str {
    if snapshot
        .session
        .as_ref()
        .and_then(|session| session.job_id.as_deref())
        .is_some()
    {
        "in game"
    } else {
        "in menu"
    }
}

fn now_seconds() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

fn format_elapsed(seconds: i64) -> String {
    let seconds = seconds.max(0);
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn icon_for(id: PanelId) -> &'static str {
    match id {
        PanelId::Servers => "network-server-symbolic",
        PanelId::Badges => "starred-symbolic",
        PanelId::Games => "applications-games-symbolic",
        PanelId::Notes => "accessories-text-editor-symbolic",
        PanelId::History => "document-open-recent-symbolic",
        PanelId::Settings => "emblem-system-symbolic",
        PanelId::Browser => "web-browser-symbolic",
        PanelId::Privacy => "system-users-symbolic",
    }
}
