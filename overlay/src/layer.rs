use gtk::prelude::*;
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use overlay_config::OverlayPosition;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerState {
    LayerShell,
    Fallback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchors {
    pub top: bool,
    pub right: bool,
    pub bottom: bool,
    pub left: bool,
}

impl Anchors {
    pub fn all() -> Self {
        Self {
            top: true,
            right: true,
            bottom: true,
            left: true,
        }
    }

    pub fn none() -> Self {
        Self {
            top: false,
            right: false,
            bottom: false,
            left: false,
        }
    }
}

pub fn anchors(position: OverlayPosition) -> Anchors {
    match position {
        OverlayPosition::Fill => Anchors::all(),
        OverlayPosition::Center => Anchors::none(),
        OverlayPosition::TopLeft => Anchors {
            top: true,
            left: true,
            ..Anchors::none()
        },
        OverlayPosition::TopCenter => Anchors {
            top: true,
            ..Anchors::none()
        },
        OverlayPosition::TopRight => Anchors {
            top: true,
            right: true,
            ..Anchors::none()
        },
        OverlayPosition::BottomLeft => Anchors {
            bottom: true,
            left: true,
            ..Anchors::none()
        },
        OverlayPosition::BottomCenter => Anchors {
            bottom: true,
            ..Anchors::none()
        },
        OverlayPosition::BottomRight => Anchors {
            bottom: true,
            right: true,
            ..Anchors::none()
        },
    }
}

pub fn initialize(window: &gtk::Window) -> LayerState {
    if gtk::prelude::WidgetExt::display(window).type_().name() != "GdkWaylandDisplay" {
        return LayerState::Fallback;
    }
    if !gtk4_layer_shell::is_supported() {
        return LayerState::Fallback;
    }
    window.init_layer_shell();
    window.set_namespace(Some("quadra-overlay"));
    window.set_layer(Layer::Overlay);
    window.set_exclusive_zone(0);
    window.set_keyboard_mode(KeyboardMode::OnDemand);
    window.set_respect_close(true);
    LayerState::LayerShell
}

pub fn fill_fallback(window: &gtk::Window) {
    if !window.is_layer_window() {
        window.maximize();
    }
}

pub fn apply_geometry(
    window: &gtk::Window,
    position: OverlayPosition,
    margin_x: i32,
    margin_y: i32,
    width: i32,
    height: i32,
    output: Option<&gtk::gdk::Monitor>,
) {
    if !window.is_layer_window() {
        return;
    }
    let anchors = anchors(position);
    window.set_anchor(Edge::Top, anchors.top);
    window.set_anchor(Edge::Right, anchors.right);
    window.set_anchor(Edge::Bottom, anchors.bottom);
    window.set_anchor(Edge::Left, anchors.left);
    window.set_margin(Edge::Top, if anchors.top { margin_y.max(0) } else { 0 });
    window.set_margin(Edge::Left, if anchors.left { margin_x.max(0) } else { 0 });
    window.set_margin(Edge::Right, if anchors.right { margin_x.max(0) } else { 0 });
    window.set_margin(
        Edge::Bottom,
        if anchors.bottom { margin_y.max(0) } else { 0 },
    );
    window.set_monitor(output);
    if position == OverlayPosition::Fill {
        window.set_default_size(-1, -1);
        window.set_size_request(-1, -1);
    } else {
        window.set_default_size(width, height);
        window.set_size_request(width, height);
    }
    window.queue_resize();
    window.queue_draw();
}

pub fn set_keyboard_interactive(window: &gtk::Window, interactive: bool) {
    if window.is_layer_window() {
        window.set_keyboard_mode(if interactive {
            KeyboardMode::OnDemand
        } else {
            KeyboardMode::None
        });
    }
}

pub fn set_input_region(
    window: &gtk::Window,
    rectangles: &[(i32, i32, i32, i32)],
    interactive: bool,
) {
    let Some(surface) = window.surface() else {
        return;
    };
    if interactive {
        let rectangles: Vec<gtk::cairo::RectangleInt> = rectangles
            .iter()
            .filter(|(_, _, width, height)| *width > 0 && *height > 0)
            .map(|(x, y, width, height)| gtk::cairo::RectangleInt::new(*x, *y, *width, *height))
            .collect();
        if rectangles.is_empty() {
            surface.set_input_region(None);
        } else {
            let region = gtk::cairo::Region::create_rectangles(&rectangles);
            surface.set_input_region(Some(&region));
        }
    } else {
        let region = gtk::cairo::Region::create();
        surface.set_input_region(Some(&region));
    }
}

pub fn monitor_for(window: &gtk::Window, name: &str) -> Option<gtk::gdk::Monitor> {
    let display = gtk::prelude::WidgetExt::display(window);
    let monitors = display.monitors();
    for index in 0..monitors.n_items() {
        let Some(monitor) = monitors
            .item(index)
            .and_then(|item| item.downcast::<gtk::gdk::Monitor>().ok())
        else {
            continue;
        };
        if !name.is_empty()
            && (monitor.connector().as_deref() == Some(name)
                || monitor.model().as_deref() == Some(name))
        {
            return Some(monitor);
        }
    }
    None
}

pub fn display_names(window: &gtk::Window) -> Vec<String> {
    let display = gtk::prelude::WidgetExt::display(window);
    let monitors = display.monitors();
    let mut names = Vec::new();
    for index in 0..monitors.n_items() {
        let Some(monitor) = monitors
            .item(index)
            .and_then(|item| item.downcast::<gtk::gdk::Monitor>().ok())
        else {
            continue;
        };
        if let Some(connector) = monitor.connector() {
            names.push(connector.to_string());
        } else if let Some(model) = monitor.model() {
            names.push(model.to_string());
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_position_has_the_expected_anchors() {
        assert_eq!(anchors(OverlayPosition::Fill), Anchors::all());
        assert_eq!(anchors(OverlayPosition::Center), Anchors::none());
        assert!(anchors(OverlayPosition::TopLeft).top);
        assert!(anchors(OverlayPosition::TopLeft).left);
        assert!(anchors(OverlayPosition::BottomRight).bottom);
        assert!(anchors(OverlayPosition::BottomRight).right);
        assert!(!anchors(OverlayPosition::TopCenter).left);
        assert!(!anchors(OverlayPosition::BottomCenter).right);
    }
}
