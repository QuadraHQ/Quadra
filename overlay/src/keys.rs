use gtk::prelude::*;
use overlay_config::{KeyDevice, KeyPreset, KeyStyle, KeysSettings, MouseParts, OverlaySettings};
use std::cell::{Cell, RefCell};
use std::f64::consts::PI;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::app::Overlay;
use crate::input::{
    self, KEY_A, KEY_COUNT, KEY_CTRL, KEY_D, KEY_E, KEY_F, KEY_FOUR, KEY_ONE, KEY_Q, KEY_R, KEY_S,
    KEY_SHIFT, KEY_SPACE, KEY_TAB, KEY_THREE, KEY_TWO, KEY_W, LastDevice, MOUSE_LEFT, MOUSE_MIDDLE,
    MOUSE_RIGHT, PAD_A, PAD_B, PAD_BUTTON_COUNT, PAD_DOWN, PAD_L3, PAD_LB, PAD_LEFT, PAD_R3,
    PAD_RB, PAD_RIGHT, PAD_SELECT, PAD_START, PAD_UP, PAD_X, PAD_Y,
};

const CAP: f32 = 44.0;
const GAP: f32 = 6.0;
const PITCH: f32 = CAP + GAP;
const CAP_RADIUS: f32 = 12.0;
const FONT: f32 = 15.0;
const LIT_INSET: f32 = 1.3;
const MOUSE_GAP: f32 = 14.0;
const MOUSE_HEIGHT: f32 = 144.0;
const MOUSE_WIDE: f32 = 86.0;
const PILL_PADDING: f32 = 18.0;
const PILL_GAP: f32 = 16.0;
const PILL_MOUSE: f32 = 28.0;
const GRID_CELL: f32 = 24.0;
const PAD_WIDTH: f32 = 280.0;
const PAD_HEIGHT: f32 = 176.0;

struct CapDef {
    key: usize,
    label: &'static str,
    wide: f32,
}

struct RowDef {
    indent: f32,
    caps: &'static [CapDef],
}

const MOVEMENT_ROWS: &[RowDef] = &[
    RowDef {
        indent: 1.0,
        caps: &[CapDef {
            key: KEY_W,
            label: "",
            wide: 1.0,
        }],
    },
    RowDef {
        indent: 0.0,
        caps: &[
            CapDef {
                key: KEY_A,
                label: "",
                wide: 1.0,
            },
            CapDef {
                key: KEY_S,
                label: "",
                wide: 1.0,
            },
            CapDef {
                key: KEY_D,
                label: "",
                wide: 1.0,
            },
        ],
    },
    RowDef {
        indent: 0.0,
        caps: &[CapDef {
            key: KEY_SPACE,
            label: "Space",
            wide: 3.0,
        }],
    },
];

const ACTION_ROWS: &[RowDef] = &[
    RowDef {
        indent: 1.5,
        caps: &[
            CapDef {
                key: KEY_Q,
                label: "",
                wide: 1.0,
            },
            CapDef {
                key: KEY_W,
                label: "",
                wide: 1.0,
            },
            CapDef {
                key: KEY_E,
                label: "",
                wide: 1.0,
            },
        ],
    },
    RowDef {
        indent: 0.0,
        caps: &[
            CapDef {
                key: KEY_SHIFT,
                label: "Shift",
                wide: 1.5,
            },
            CapDef {
                key: KEY_A,
                label: "",
                wide: 1.0,
            },
            CapDef {
                key: KEY_S,
                label: "",
                wide: 1.0,
            },
            CapDef {
                key: KEY_D,
                label: "",
                wide: 1.0,
            },
        ],
    },
    RowDef {
        indent: 0.0,
        caps: &[
            CapDef {
                key: KEY_CTRL,
                label: "Ctrl",
                wide: 1.5,
            },
            CapDef {
                key: KEY_SPACE,
                label: "Space",
                wide: 3.0,
            },
        ],
    },
];

const FULL_ROWS: &[RowDef] = &[
    RowDef {
        indent: 1.5,
        caps: &[
            CapDef {
                key: KEY_ONE,
                label: "1",
                wide: 1.0,
            },
            CapDef {
                key: KEY_TWO,
                label: "2",
                wide: 1.0,
            },
            CapDef {
                key: KEY_THREE,
                label: "3",
                wide: 1.0,
            },
            CapDef {
                key: KEY_FOUR,
                label: "4",
                wide: 1.0,
            },
        ],
    },
    RowDef {
        indent: 0.0,
        caps: &[
            CapDef {
                key: KEY_TAB,
                label: "Tab",
                wide: 1.5,
            },
            CapDef {
                key: KEY_Q,
                label: "",
                wide: 1.0,
            },
            CapDef {
                key: KEY_W,
                label: "",
                wide: 1.0,
            },
            CapDef {
                key: KEY_E,
                label: "",
                wide: 1.0,
            },
            CapDef {
                key: KEY_R,
                label: "",
                wide: 1.0,
            },
        ],
    },
    RowDef {
        indent: 0.0,
        caps: &[
            CapDef {
                key: KEY_SHIFT,
                label: "Shift",
                wide: 1.5,
            },
            CapDef {
                key: KEY_A,
                label: "",
                wide: 1.0,
            },
            CapDef {
                key: KEY_S,
                label: "",
                wide: 1.0,
            },
            CapDef {
                key: KEY_D,
                label: "",
                wide: 1.0,
            },
            CapDef {
                key: KEY_F,
                label: "",
                wide: 1.0,
            },
        ],
    },
    RowDef {
        indent: 0.0,
        caps: &[
            CapDef {
                key: KEY_CTRL,
                label: "Ctrl",
                wide: 1.5,
            },
            CapDef {
                key: KEY_SPACE,
                label: "Space",
                wide: 4.0,
            },
        ],
    },
];

const LETTERS: [&str; 8] = ["W", "A", "S", "D", "Q", "E", "R", "F"];

fn rows_for(preset: KeyPreset) -> &'static [RowDef] {
    match preset {
        KeyPreset::Movement => MOVEMENT_ROWS,
        KeyPreset::Action => ACTION_ROWS,
        KeyPreset::Full => FULL_ROWS,
    }
}

#[derive(Clone)]
pub struct CapBox {
    pub key: usize,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone)]
pub struct MouseBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub unit: f32,
}

#[derive(Clone)]
pub struct Layout {
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub pill: bool,
    pub pad: bool,
    pub caps: Vec<CapBox>,
    pub mouse: Option<MouseBox>,
}

impl Layout {
    fn empty() -> Self {
        Self {
            width: 220.0,
            height: 144.0,
            scale: 1.0,
            pill: false,
            pad: false,
            caps: Vec::new(),
            mouse: None,
        }
    }
}

fn cap_label(def: &CapDef) -> String {
    if def.label.is_empty() && def.key < LETTERS.len() {
        LETTERS[def.key].to_owned()
    } else {
        def.label.to_owned()
    }
}

pub fn compute(settings: &KeysSettings, overlay_scale: f32, pad: bool) -> Layout {
    let scale = (settings.size * overlay_scale).max(0.1);
    if pad {
        return Layout {
            width: (PAD_WIDTH * scale).ceil(),
            height: (PAD_HEIGHT * scale).ceil(),
            scale,
            pill: false,
            pad: true,
            caps: Vec::new(),
            mouse: None,
        };
    }
    let rows = rows_for(settings.preset);
    if settings.style == KeyStyle::Pill {
        return pill_layout(rows, settings.mouse, scale);
    }
    let gap = GAP * scale;
    let pitch = PITCH * scale;
    let cap_h = CAP * scale;
    let mut caps = Vec::new();
    let mut top = 0.0_f32;
    let mut wide = 0.0_f32;
    for row in rows {
        let mut left = row.indent * pitch;
        for def in row.caps {
            let width = def.wide * pitch - gap;
            caps.push(CapBox {
                key: def.key,
                label: cap_label(def),
                x: left,
                y: top,
                w: width,
                h: cap_h,
            });
            left += def.wide * pitch;
            wide = wide.max(left - gap);
        }
        top += pitch;
    }
    let keys_high = top - gap;
    let mut mouse = None;
    if !matches!(settings.mouse, MouseParts::Off) {
        let unit = scale;
        let mouse_w = MOUSE_WIDE * unit;
        let mouse_h = MOUSE_HEIGHT * unit;
        let left = wide + MOUSE_GAP * scale;
        mouse = Some(MouseBox {
            x: left,
            y: keys_high - mouse_h,
            w: mouse_w,
            h: mouse_h,
            unit,
        });
        wide = left + mouse_w;
    }
    Layout {
        width: wide.ceil(),
        height: keys_high.ceil(),
        scale,
        pill: false,
        pad: false,
        caps,
        mouse,
    }
}

fn pill_layout(rows: &[RowDef], mouse_parts: MouseParts, scale: f32) -> Layout {
    let high = CAP * scale;
    let font = FONT * scale;
    let mut caps = Vec::new();
    let mut left = PILL_PADDING * scale;
    for row in rows {
        for def in row.caps {
            let label = cap_label(def);
            let width = text_width(&label, font);
            caps.push(CapBox {
                key: def.key,
                label,
                x: left,
                y: 0.0,
                w: width,
                h: high,
            });
            left += width + PILL_GAP * scale;
        }
    }
    let mut mouse = None;
    let width;
    if !matches!(mouse_parts, MouseParts::Off) {
        let unit = (PILL_MOUSE / MOUSE_HEIGHT) * scale;
        let mouse_w = MOUSE_WIDE * unit;
        let mouse_h = PILL_MOUSE * scale;
        mouse = Some(MouseBox {
            x: left,
            y: (high - mouse_h) / 2.0,
            w: mouse_w,
            h: mouse_h,
            unit,
        });
        width = left + mouse_w + PILL_PADDING * scale;
    } else {
        left -= PILL_GAP * scale;
        width = left + PILL_PADDING * scale;
    }
    Layout {
        width: width.ceil(),
        height: high.ceil(),
        scale,
        pill: true,
        pad: false,
        caps,
        mouse,
    }
}

fn text_width(text: &str, size: f32) -> f32 {
    let fallback = text.chars().count() as f32 * size * 0.65;
    let Ok(surface) = gtk::cairo::ImageSurface::create(gtk::cairo::Format::ARgb32, 1, 1) else {
        return fallback;
    };
    let Ok(context) = gtk::cairo::Context::new(&surface) else {
        return fallback;
    };
    let layout = pangocairo::functions::create_layout(&context);
    let mut description = gtk::pango::FontDescription::from_string("Inter Bold");
    description.set_absolute_size(f64::from(size) * f64::from(gtk::pango::SCALE));
    layout.set_font_description(Some(&description));
    layout.set_text(text);
    let (width, _) = layout.pixel_size();
    width as f32
}

#[derive(Clone)]
struct Drag {
    start_x: f32,
    start_y: f32,
}

struct AnimState {
    lit: [f32; KEY_COUNT],
    pad_lit: [f32; PAD_BUTTON_COUNT],
    pull_x: f32,
    pull_y: f32,
    dot_x: f32,
    dot_y: f32,
    left_stick: (f32, f32),
    right_stick: (f32, f32),
    last: Instant,
}

impl AnimState {
    fn new() -> Self {
        Self {
            lit: [0.0; KEY_COUNT],
            pad_lit: [0.0; PAD_BUTTON_COUNT],
            pull_x: 0.0,
            pull_y: 0.0,
            dot_x: 0.0,
            dot_y: 0.0,
            left_stick: (0.0, 0.0),
            right_stick: (0.0, 0.0),
            last: Instant::now(),
        }
    }
}

pub struct KeysView {
    pub frame: gtk::DrawingArea,
    pub layer: gtk::Fixed,
    grid: gtk::DrawingArea,
    toolbar: gtk::Box,
    card: gtk::Box,
    card_switch: gtk::Switch,
    size_scale: gtk::Scale,
    size_value: gtk::Label,
    opacity_scale: gtk::Scale,
    opacity_value: gtk::Label,
    style_buttons: [gtk::ToggleButton; 3],
    preset_buttons: [gtk::ToggleButton; 3],
    mouse_buttons: [gtk::ToggleButton; 3],
    device_buttons: [gtk::ToggleButton; 3],
    layout: RefCell<Layout>,
    position: Cell<(f32, f32)>,
    state: RefCell<AnimState>,
    hovering: Cell<bool>,
    card_hovering: Cell<bool>,
    card_visible: Cell<bool>,
    hide_source: RefCell<Option<gtk::glib::SourceId>>,
    syncing: Rc<Cell<bool>>,
    shift: Cell<bool>,
    drag: RefCell<Option<Drag>>,
    scroll_acc: Cell<f64>,
}

pub fn use_pad(settings: &KeysSettings, device: LastDevice) -> bool {
    match settings.device {
        KeyDevice::Keys => false,
        KeyDevice::Controller => true,
        KeyDevice::Auto => device == LastDevice::Controller,
    }
}

pub fn key_index(key: gtk::gdk::Key) -> Option<usize> {
    match key {
        gtk::gdk::Key::Tab => Some(KEY_TAB),
        gtk::gdk::Key::space => Some(KEY_SPACE),
        gtk::gdk::Key::Shift_L | gtk::gdk::Key::Shift_R => Some(KEY_SHIFT),
        gtk::gdk::Key::Control_L | gtk::gdk::Key::Control_R => Some(KEY_CTRL),
        _ => {
            let character = key.to_unicode()?.to_ascii_lowercase();
            match character {
                'w' => Some(KEY_W),
                'a' => Some(KEY_A),
                's' => Some(KEY_S),
                'd' => Some(KEY_D),
                'q' => Some(KEY_Q),
                'e' => Some(KEY_E),
                'r' => Some(KEY_R),
                'f' => Some(KEY_F),
                '1' => Some(KEY_ONE),
                '2' => Some(KEY_TWO),
                '3' => Some(KEY_THREE),
                '4' => Some(KEY_FOUR),
                _ => None,
            }
        }
    }
}

pub fn mouse_button_index(button: u32) -> Option<usize> {
    match button {
        1 => Some(MOUSE_LEFT),
        2 => Some(MOUSE_MIDDLE),
        3 => Some(MOUSE_RIGHT),
        _ => None,
    }
}

pub fn build(overlay: &Rc<Overlay>) -> KeysView {
    let syncing = Rc::new(Cell::new(false));

    let frame = gtk::DrawingArea::new();
    frame.set_can_target(false);
    frame.set_focusable(false);
    frame.set_halign(gtk::Align::Start);
    frame.set_valign(gtk::Align::Start);
    let draw_overlay = overlay.clone();
    frame.set_draw_func(move |_area, cr, _width, _height| {
        let keys = draw_overlay.keys.borrow();
        let Some(view) = keys.as_ref() else {
            return;
        };
        let layout = view.layout.borrow().clone();
        let settings = draw_overlay.settings.borrow().keys.clone();
        let anim = view.state.borrow();
        draw_keys(cr, &layout, &settings, &anim);
        if draw_overlay.editing.get() {
            draw_edit_border(cr, &layout);
        }
    });

    let layer = gtk::Fixed::new();
    layer.set_hexpand(true);
    layer.set_vexpand(true);
    layer.set_can_target(false);
    layer.set_visible(false);

    let grid = gtk::DrawingArea::new();
    grid.set_can_target(false);
    grid.set_hexpand(true);
    grid.set_vexpand(true);
    let grid_overlay = overlay.clone();
    grid.set_draw_func(move |_area, cr, width, height| {
        let scale = grid_overlay.scale();
        let cell = GRID_CELL * scale;
        if cell <= 0.0 {
            return;
        }
        let center_x = width as f32 / 2.0;
        let center_y = height as f32 / 2.0;
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.2);
        cr.set_line_width(1.0);
        let columns = (center_x / cell).ceil() as i32 + 1;
        for index in -columns..=columns {
            let x = center_x + index as f32 * cell;
            if x >= 0.0 && x <= width as f32 {
                cr.move_to(f64::from(x), 0.0);
                cr.line_to(f64::from(x), f64::from(height));
            }
        }
        let rows = (center_y / cell).ceil() as i32 + 1;
        for index in -rows..=rows {
            let y = center_y + index as f32 * cell;
            if y >= 0.0 && y <= height as f32 {
                cr.move_to(0.0, f64::from(y));
                cr.line_to(f64::from(width), f64::from(y));
            }
        }
        let _ = cr.stroke();
        cr.set_source_rgba(1.0, 1.0, 1.0, 0.4);
        cr.move_to(f64::from(center_x), 0.0);
        cr.line_to(f64::from(center_x), f64::from(height));
        cr.move_to(0.0, f64::from(center_y));
        cr.line_to(f64::from(width), f64::from(center_y));
        let _ = cr.stroke();
    });
    grid.set_visible(false);
    layer.put(&grid, 0.0, 0.0);

    let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 14);
    toolbar.add_css_class("overlay-edit-toolbar");
    let hints = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let hint_main = gtk::Label::new(Some("Drag to move, scroll to resize"));
    hint_main.add_css_class("overlay-title");
    hint_main.set_xalign(0.0);
    let hint_sub = gtk::Label::new(Some("Hold Shift for a grid"));
    hint_sub.add_css_class("overlay-edit-hint");
    hint_sub.set_xalign(0.0);
    hints.append(&hint_main);
    hints.append(&hint_sub);
    toolbar.append(&hints);
    let reset = gtk::Button::with_label("Reset");
    reset.add_css_class("overlay-button");
    reset.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| reset_keys(&overlay)
    ));
    let close = gtk::Button::from_icon_name("window-close-symbolic");
    close.add_css_class("overlay-button");
    close.set_tooltip_text(Some("Close editor"));
    close.connect_clicked(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| overlay.set_editing(false)
    ));
    toolbar.append(&reset);
    toolbar.append(&close);
    toolbar.set_visible(false);
    toolbar.set_halign(gtk::Align::Start);
    toolbar.set_valign(gtk::Align::Start);

    let card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    card.add_css_class("overlay-keys-card");
    let settings_now = overlay.settings();

    let header = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let title = gtk::Label::new(Some("Keys and mouse"));
    title.add_css_class("overlay-title");
    title.set_xalign(0.0);
    title.set_hexpand(true);
    let card_switch = gtk::Switch::new();
    card_switch.set_halign(gtk::Align::End);
    card_switch.set_valign(gtk::Align::Center);
    card_switch.set_active(settings_now.keys.enabled);
    card_switch.connect_active_notify(gtk::glib::clone!(
        #[strong]
        overlay,
        #[strong]
        syncing,
        move |switch| {
            if syncing.get() {
                return;
            }
            let active = switch.is_active();
            overlay.update_settings(|settings| settings.keys.enabled = active);
        }
    ));
    header.append(&title);
    header.append(&card_switch);
    card.append(&header);

    let (size_row, size_scale, size_value) = make_slider(
        "Size",
        0.5,
        2.0,
        0.05,
        f64::from(settings_now.keys.size),
        true,
        gtk::glib::clone!(
            #[strong]
            overlay,
            #[strong]
            syncing,
            move |value| {
                if syncing.get() {
                    return;
                }
                overlay.update_settings(|settings| settings.keys.size = value as f32);
            }
        ),
    );
    card.append(&size_row);
    let (opacity_row, opacity_scale, opacity_value) = make_slider(
        "Opacity",
        0.25,
        1.0,
        0.01,
        f64::from(settings_now.keys.opacity),
        true,
        gtk::glib::clone!(
            #[strong]
            overlay,
            #[strong]
            syncing,
            move |value| {
                if syncing.get() {
                    return;
                }
                overlay.update_settings(|settings| settings.keys.opacity = value as f32);
            }
        ),
    );
    card.append(&opacity_row);

    let style_selected = KeyStyle::ALL
        .iter()
        .position(|value| *value == settings_now.keys.style)
        .unwrap_or(0);
    let (style_row, style_buttons) = choice_row(
        "Style",
        KeyStyle::ALL.map(KeyStyle::label),
        style_selected,
        syncing.clone(),
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |index| overlay
                .update_settings(|settings| settings.keys.style = KeyStyle::ALL[index])
        ),
    );
    card.append(&style_row);

    let preset_selected = KeyPreset::ALL
        .iter()
        .position(|value| *value == settings_now.keys.preset)
        .unwrap_or(1);
    let (preset_row, preset_buttons) = choice_row(
        "Keys",
        KeyPreset::ALL.map(KeyPreset::label),
        preset_selected,
        syncing.clone(),
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |index| overlay
                .update_settings(|settings| settings.keys.preset = KeyPreset::ALL[index])
        ),
    );
    card.append(&preset_row);

    let mouse_selected = MouseParts::ALL
        .iter()
        .position(|value| *value == settings_now.keys.mouse)
        .unwrap_or(2);
    let (mouse_row, mouse_buttons) = choice_row(
        "Mouse",
        MouseParts::ALL.map(MouseParts::label),
        mouse_selected,
        syncing.clone(),
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |index| overlay
                .update_settings(|settings| settings.keys.mouse = MouseParts::ALL[index])
        ),
    );
    card.append(&mouse_row);

    let device_selected = KeyDevice::ALL
        .iter()
        .position(|value| *value == settings_now.keys.device)
        .unwrap_or(0);
    let (device_row, device_buttons) = choice_row(
        "Device",
        KeyDevice::ALL.map(KeyDevice::label),
        device_selected,
        syncing.clone(),
        gtk::glib::clone!(
            #[strong]
            overlay,
            move |index| overlay
                .update_settings(|settings| settings.keys.device = KeyDevice::ALL[index])
        ),
    );
    card.append(&device_row);

    card.set_visible(false);
    card.set_halign(gtk::Align::Start);
    card.set_valign(gtk::Align::Start);

    overlay.canvas.put(&frame, 0.0, 0.0);
    overlay.root.add_overlay(&layer);
    overlay.root.add_overlay(&toolbar);
    overlay.root.add_overlay(&card);

    let hover = gtk::EventControllerMotion::new();
    hover.connect_enter(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_, _, _| hover_changed(&overlay, Some(true), None)
    ));
    hover.connect_leave(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| hover_changed(&overlay, Some(false), None)
    ));
    frame.add_controller(hover);

    let card_hover = gtk::EventControllerMotion::new();
    card_hover.connect_enter(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_, _, _| hover_changed(&overlay, None, Some(true))
    ));
    card_hover.connect_leave(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_| hover_changed(&overlay, None, Some(false))
    ));
    card.add_controller(card_hover);

    let drag = gtk::GestureDrag::new();
    drag.set_button(1);
    drag.connect_drag_begin(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_, _, _| drag_begin(&overlay)
    ));
    drag.connect_drag_update(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_, offset_x, offset_y| drag_update(&overlay, offset_x, offset_y)
    ));
    drag.connect_drag_end(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_, _, _| drag_end(&overlay)
    ));
    frame.add_controller(drag);

    let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    scroll.connect_scroll(gtk::glib::clone!(
        #[strong]
        overlay,
        move |_, _, dy| {
            scroll_resize(&overlay, dy);
            gtk::glib::Propagation::Stop
        }
    ));
    frame.add_controller(scroll);

    KeysView {
        frame,
        layer,
        grid,
        toolbar,
        card,
        card_switch,
        size_scale,
        size_value,
        opacity_scale,
        opacity_value,
        style_buttons,
        preset_buttons,
        mouse_buttons,
        device_buttons,
        layout: RefCell::new(Layout::empty()),
        position: Cell::new((0.0, 0.0)),
        state: RefCell::new(AnimState::new()),
        hovering: Cell::new(false),
        card_hovering: Cell::new(false),
        card_visible: Cell::new(false),
        hide_source: RefCell::new(None),
        syncing,
        shift: Cell::new(false),
        drag: RefCell::new(None),
        scroll_acc: Cell::new(0.0),
    }
}

fn make_slider(
    title: &str,
    min: f64,
    max: f64,
    step: f64,
    value: f64,
    percent: bool,
    change: impl Fn(f64) + 'static,
) -> (gtk::Box, gtk::Scale, gtk::Label) {
    let row = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let top = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let name = gtk::Label::new(Some(title));
    name.add_css_class("overlay-secondary");
    name.set_xalign(0.0);
    name.set_hexpand(true);
    let value_label = gtk::Label::new(Some(&format_slider_value(value, percent)));
    value_label.add_css_class("overlay-secondary");
    value_label.set_xalign(1.0);
    top.append(&name);
    top.append(&value_label);
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, min, max, step);
    scale.set_value(value);
    scale.set_draw_value(false);
    scale.set_hexpand(true);
    scale.add_css_class("overlay-scale");
    let label = value_label.clone();
    scale.connect_value_changed(move |scale| {
        let value = scale.value();
        label.set_text(&format_slider_value(value, percent));
        change(value);
    });
    row.append(&top);
    row.append(&scale);
    (row, scale, value_label)
}

fn format_slider_value(value: f64, percent: bool) -> String {
    if percent {
        format!("{:.0}%", value * 100.0)
    } else {
        format!("{value:.2}")
    }
}

fn choice_row(
    title: &str,
    labels: [&str; 3],
    selected: usize,
    syncing: Rc<Cell<bool>>,
    change: impl Fn(usize) + 'static,
) -> (gtk::Box, [gtk::ToggleButton; 3]) {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let label = gtk::Label::new(Some(title));
    label.add_css_class("overlay-secondary");
    label.set_xalign(0.0);
    label.set_size_request(64, -1);
    row.append(&label);
    let group = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    group.add_css_class("overlay-segmented");
    group.set_hexpand(true);
    group.set_homogeneous(true);
    let change = Rc::new(change);
    let mut buttons: Vec<gtk::ToggleButton> = Vec::new();
    for (index, text) in labels.iter().enumerate() {
        let button = gtk::ToggleButton::with_label(text);
        button.add_css_class("overlay-button");
        if let Some(first) = buttons.first() {
            button.set_group(Some(first));
        }
        button.set_active(index == selected);
        let syncing = syncing.clone();
        let change = change.clone();
        button.connect_toggled(move |button| {
            if !button.is_active() || syncing.get() {
                return;
            }
            change(index);
        });
        group.append(&button);
        buttons.push(button);
    }
    row.append(&group);
    let mut iter = buttons.into_iter();
    let buttons = [
        iter.next().expect("three buttons"),
        iter.next().expect("three buttons"),
        iter.next().expect("three buttons"),
    ];
    (row, buttons)
}

impl KeysView {
    pub fn relayout(&self, overlay: &Rc<Overlay>, surface_w: i32, surface_h: i32, scale: f32) {
        let settings = overlay.settings();
        let keys = &settings.keys;
        let pad = use_pad(keys, overlay.input.last_device());
        let layout = compute(keys, scale, pad);
        let max_x = ((surface_w as f32 - layout.width) / scale).max(0.0);
        let max_bottom = ((surface_h as f32 - layout.height) / scale).max(0.0);
        let x_design = keys.x.clamp(0.0, max_x);
        let bottom_design = keys.bottom.clamp(0.0, max_bottom);
        let px_x = (x_design * scale).round() as i32;
        let px_y = (surface_h as f32 - bottom_design * scale - layout.height)
            .round()
            .max(0.0) as i32;
        let width = layout.width.ceil().max(1.0) as i32;
        let height = layout.height.ceil().max(1.0) as i32;
        *self.layout.borrow_mut() = layout;
        self.position.set((px_x as f32, px_y as f32));
        self.frame.set_size_request(width, height);
        overlay
            .canvas
            .move_(&self.frame, f64::from(px_x), f64::from(px_y));
        let editing = overlay.editing.get();
        self.frame.set_visible(editing || keys.enabled);
        self.frame.set_can_target(editing);
        self.frame
            .set_cursor_from_name(if editing { Some("grab") } else { None });
        self.frame.queue_draw();

        self.layer.set_visible(editing);
        self.toolbar.set_visible(editing);
        if editing {
            self.grid.set_size_request(surface_w, surface_h);
            let (_, toolbar_width, _, _) = self.toolbar.measure(gtk::Orientation::Horizontal, -1);
            let toolbar_x = ((surface_w - toolbar_width) / 2).max(8);
            let toolbar_y = (18.0 * scale).round() as i32;
            self.toolbar.set_margin_start(toolbar_x);
            self.toolbar.set_margin_top(toolbar_y);
        }
        let grid_visible = editing && self.drag.borrow().is_some() && self.shift.get();
        self.grid.set_visible(grid_visible);
        let card_show = editing
            && (self.hovering.get() || self.card_hovering.get())
            && self.drag.borrow().is_none();
        self.card.set_visible(card_show);
        self.card_visible.set(card_show);
        if card_show {
            self.sync_card(&settings);
            self.place_card(surface_w, surface_h, scale, px_x, px_y, width, height);
        }
    }

    pub fn set_editing(&self, editing: bool) {
        self.hovering.set(false);
        self.card_hovering.set(false);
        self.drag.borrow_mut().take();
        self.shift.set(false);
        self.scroll_acc.set(0.0);
        if let Some(source) = self.hide_source.borrow_mut().take() {
            source.remove();
        }
        if !editing {
            self.card.set_visible(false);
            self.card_visible.set(false);
            self.grid.set_visible(false);
        }
    }

    pub fn set_shift(&self, held: bool) {
        if self.shift.replace(held) == held {
            return;
        }
        self.grid.set_visible(held && self.drag.borrow().is_some());
    }

    fn sync_card(&self, settings: &OverlaySettings) {
        self.syncing.set(true);
        let keys = &settings.keys;
        if self.card_switch.is_active() != keys.enabled {
            self.card_switch.set_active(keys.enabled);
        }
        self.size_scale.set_value(f64::from(keys.size));
        self.size_value
            .set_text(&format!("{:.0}%", keys.size * 100.0));
        self.opacity_scale.set_value(f64::from(keys.opacity));
        self.opacity_value
            .set_text(&format!("{:.0}%", keys.opacity * 100.0));
        for (index, button) in self.style_buttons.iter().enumerate() {
            let active = KeyStyle::ALL[index] == keys.style;
            if button.is_active() != active {
                button.set_active(active);
            }
        }
        for (index, button) in self.preset_buttons.iter().enumerate() {
            let active = KeyPreset::ALL[index] == keys.preset;
            if button.is_active() != active {
                button.set_active(active);
            }
        }
        for (index, button) in self.mouse_buttons.iter().enumerate() {
            let active = MouseParts::ALL[index] == keys.mouse;
            if button.is_active() != active {
                button.set_active(active);
            }
        }
        for (index, button) in self.device_buttons.iter().enumerate() {
            let active = KeyDevice::ALL[index] == keys.device;
            if button.is_active() != active {
                button.set_active(active);
            }
        }
        self.syncing.set(false);
    }

    fn place_card(
        &self,
        surface_w: i32,
        surface_h: i32,
        scale: f32,
        px_x: i32,
        px_y: i32,
        _width: i32,
        height: i32,
    ) {
        let (min_w, nat_w, _, _) = self.card.measure(gtk::Orientation::Horizontal, -1);
        let measured_w = min_w.max(nat_w) - self.card.margin_start() - self.card.margin_end();
        let card_w = if measured_w > 100 { measured_w } else { 360 };
        let (_, measured_h, _, _) = self.card.measure(gtk::Orientation::Vertical, card_w);
        let measured_h = measured_h - self.card.margin_top() - self.card.margin_bottom();
        let card_h = if measured_h > 80 { measured_h } else { 330 };
        let gap = (12.0 * scale).round() as i32;
        let margin = (8.0 * scale).round() as i32;
        let mut x = px_x;
        let mut y = px_y - card_h - gap;
        if y < margin {
            y = px_y + height + gap;
        }
        x = x.clamp(margin, (surface_w - card_w - margin).max(margin));
        y = y.clamp(margin, (surface_h - card_h - margin).max(margin));
        self.card.set_margin_start(x);
        self.card.set_margin_top(y);
    }
}

fn hover_changed(overlay: &Rc<Overlay>, frame: Option<bool>, card: Option<bool>) {
    let schedule = {
        let keys = overlay.keys.borrow();
        let Some(view) = keys.as_ref() else {
            return;
        };
        if let Some(source) = view.hide_source.borrow_mut().take() {
            source.remove();
        }
        if let Some(value) = frame {
            view.hovering.set(value);
        }
        if let Some(value) = card {
            view.card_hovering.set(value);
        }
        !view.hovering.get() && !view.card_hovering.get()
    };
    if schedule {
        let delayed = overlay.clone();
        let source = gtk::glib::timeout_add_local_once(Duration::from_millis(220), move || {
            let keys = delayed.keys.borrow();
            let Some(view) = keys.as_ref() else {
                return;
            };
            view.hide_source.borrow_mut().take();
            if !view.hovering.get() && !view.card_hovering.get() {
                view.card.set_visible(false);
                view.card_visible.set(false);
            }
        });
        if let Some(view) = overlay.keys.borrow().as_ref() {
            *view.hide_source.borrow_mut() = Some(source);
        }
    } else {
        update_card(overlay);
    }
}

fn update_card(overlay: &Rc<Overlay>) {
    let keys = overlay.keys.borrow();
    let Some(view) = keys.as_ref() else {
        return;
    };
    let editing = overlay.editing.get();
    let show = editing
        && (view.hovering.get() || view.card_hovering.get())
        && view.drag.borrow().is_none();
    view.card.set_visible(show);
    view.card_visible.set(show);
    if show {
        let settings = overlay.settings();
        view.sync_card(&settings);
        let (surface_w, surface_h) = overlay.surface_size();
        let scale = overlay.scale();
        let layout = view.layout.borrow();
        let (px_x, px_y) = view.position.get();
        view.place_card(
            surface_w,
            surface_h,
            scale,
            px_x as i32,
            px_y as i32,
            layout.width.ceil() as i32,
            layout.height.ceil() as i32,
        );
    }
}

fn drag_begin(overlay: &Rc<Overlay>) {
    let keys = overlay.keys.borrow();
    let Some(view) = keys.as_ref() else {
        return;
    };
    let (x, y) = view.position.get();
    *view.drag.borrow_mut() = Some(Drag {
        start_x: x,
        start_y: y,
    });
    if let Some(source) = view.hide_source.borrow_mut().take() {
        source.remove();
    }
    view.card.set_visible(false);
    view.card_visible.set(false);
    view.grid.set_visible(view.shift.get());
}

fn drag_update(overlay: &Rc<Overlay>, offset_x: f64, offset_y: f64) {
    let scale = overlay.scale();
    let (surface_w, surface_h) = overlay.surface_size();
    let (x_px, y_px, height) = {
        let keys = overlay.keys.borrow();
        let Some(view) = keys.as_ref() else {
            return;
        };
        let drag_ref = view.drag.borrow();
        let Some(drag) = drag_ref.as_ref() else {
            return;
        };
        let layout = view.layout.borrow();
        let grid = view.shift.get();
        let x = snap_axis(
            drag.start_x + offset_x as f32,
            layout.width,
            surface_w as f32,
            scale,
            grid,
        );
        let y = snap_axis(
            drag.start_y + offset_y as f32,
            layout.height,
            surface_h as f32,
            scale,
            grid,
        );
        (x, y, layout.height)
    };
    {
        let mut settings = overlay.settings.borrow_mut();
        settings.keys.x = (x_px / scale).max(0.0);
        settings.keys.bottom = ((surface_h as f32 - y_px - height) / scale).max(0.0);
    }
    overlay.relayout();
}

fn drag_end(overlay: &Rc<Overlay>) {
    {
        let keys = overlay.keys.borrow();
        let Some(view) = keys.as_ref() else {
            return;
        };
        view.drag.borrow_mut().take();
        view.grid.set_visible(false);
    }
    overlay.relayout();
    overlay.schedule_save();
}

fn scroll_resize(overlay: &Rc<Overlay>, dy: f64) {
    let notches = {
        let keys = overlay.keys.borrow();
        let Some(view) = keys.as_ref() else {
            return;
        };
        let total = view.scroll_acc.get() + dy;
        let whole = total.trunc();
        view.scroll_acc.set(total - whole);
        whole
    };
    if notches == 0.0 {
        return;
    }
    let size = (overlay.settings.borrow().keys.size - notches as f32 * 0.05).clamp(0.5, 2.0);
    overlay.update_settings(|settings| settings.keys.size = size);
}

fn reset_keys(overlay: &Rc<Overlay>) {
    overlay.update_settings(|settings| {
        settings.keys.x = 24.0;
        settings.keys.bottom = 24.0;
        settings.keys.size = 1.0;
    });
}

fn snap_axis(at: f32, size: f32, view: f32, scale: f32, grid: bool) -> f32 {
    let room = (view - size).max(0.0);
    if grid {
        let cell = GRID_CELL * scale;
        let middle = at + size / 2.0;
        let hold = if middle < view / 3.0 {
            0.0
        } else if middle > view * 2.0 / 3.0 {
            size
        } else {
            size / 2.0
        };
        let line = view / 2.0 + ((at + hold - view / 2.0) / cell).round() * cell;
        return (line - hold).clamp(0.0, room);
    }
    let mut best = at.clamp(0.0, room);
    let mut closest = 10.0 * scale + 1.0;
    let margin = (24.0 * scale).min(room / 2.0);
    for candidate in [room / 2.0, margin, room - margin] {
        if candidate < 0.0 || candidate > room {
            continue;
        }
        let away = (at - candidate).abs();
        if away < closest {
            closest = away;
            best = candidate;
        }
    }
    best
}

pub fn tick(overlay: &Rc<Overlay>) {
    let taken = overlay.input.take();
    let switch = {
        let keys = overlay.keys.borrow();
        let Some(view) = keys.as_ref() else {
            return;
        };
        let mut anim = view.state.borrow_mut();
        let now = Instant::now();
        let dt = now.duration_since(anim.last).as_secs_f32().clamp(0.0, 0.1);
        anim.last = now;
        for (index, value) in anim.lit.iter_mut().enumerate() {
            let on = ((taken.held | taken.tapped) >> index) & 1 == 1;
            if on {
                *value = 1.0;
            } else if *value > 0.0 {
                *value = (*value - dt / 0.16).max(0.0);
            }
        }
        for (index, value) in anim.pad_lit.iter_mut().enumerate() {
            let on = ((taken.pad_held | taken.pad_tapped) >> index) & 1 == 1;
            if on {
                *value = 1.0;
            } else if *value > 0.0 {
                *value = (*value - dt / 0.16).max(0.0);
            }
        }
        let follow = 1.0 - (-dt / 0.04).exp();
        anim.left_stick.0 += (taken.left_stick.0 - anim.left_stick.0) * follow;
        anim.left_stick.1 += (taken.left_stick.1 - anim.left_stick.1) * follow;
        anim.right_stick.0 += (taken.right_stick.0 - anim.right_stick.0) * follow;
        anim.right_stick.1 += (taken.right_stick.1 - anim.right_stick.1) * follow;
        let decay = (-dt / 0.09).exp();
        anim.pull_x = anim.pull_x * decay + taken.dx;
        anim.pull_y = anim.pull_y * decay + taken.dy;
        let target_x = (anim.pull_x / 60.0).clamp(-1.0, 1.0) * 0.75;
        let target_y = (anim.pull_y / 60.0).clamp(-1.0, 1.0) * 0.75;
        let dot_follow = 1.0 - (-dt / 0.028).exp();
        anim.dot_x += (target_x - anim.dot_x) * dot_follow;
        anim.dot_y += (target_y - anim.dot_y) * dot_follow;
        if anim.dot_x.abs() < 0.005
            && anim.dot_y.abs() < 0.005
            && anim.pull_x.abs() < 1.0
            && anim.pull_y.abs() < 1.0
        {
            anim.dot_x = 0.0;
            anim.dot_y = 0.0;
            anim.pull_x = 0.0;
            anim.pull_y = 0.0;
        }
        let layout = view.layout.borrow();
        let settings = overlay.settings();
        let wanted_pad = use_pad(&settings.keys, taken.device);
        let switch = layout.pad != wanted_pad && (settings.keys.enabled || overlay.editing.get());
        drop(layout);
        drop(anim);
        if !switch {
            view.frame.queue_draw();
        }
        switch
    };
    if switch {
        overlay.relayout();
    }
}

type Color = (u8, u8, u8);
const PANEL: Color = (0x12, 0x12, 0x15);
const INK: Color = (0xff, 0xff, 0xff);

fn set_color(cr: &gtk::cairo::Context, color: Color, alpha: f32) {
    cr.set_source_rgba(
        f64::from(color.0) / 255.0,
        f64::from(color.1) / 255.0,
        f64::from(color.2) / 255.0,
        f64::from(alpha.clamp(0.0, 1.0)),
    );
}

fn rounded_path(cr: &gtk::cairo::Context, x: f32, y: f32, width: f32, height: f32, radius: f32) {
    let width = width.max(0.0);
    let height = height.max(0.0);
    let radius = radius.min(width / 2.0).min(height / 2.0).max(0.0);
    let (x, y, w, h, r) = (
        f64::from(x),
        f64::from(y),
        f64::from(width),
        f64::from(height),
        f64::from(radius),
    );
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -PI / 2.0, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, PI / 2.0);
    cr.arc(x + r, y + h - r, r, PI / 2.0, PI);
    cr.arc(x + r, y + r, r, PI, 3.0 * PI / 2.0);
    cr.close_path();
}

fn fill_rounded(
    cr: &gtk::cairo::Context,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    radius: f32,
    color: Color,
    alpha: f32,
) {
    rounded_path(cr, x, y, width, height, radius);
    set_color(cr, color, alpha);
    let _ = cr.fill();
}

fn stroke_rounded(
    cr: &gtk::cairo::Context,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    radius: f32,
    color: Color,
    alpha: f32,
    thickness: f32,
) {
    rounded_path(cr, x, y, width, height, radius);
    set_color(cr, color, alpha);
    cr.set_line_width(f64::from(thickness));
    let _ = cr.stroke();
}

fn draw_text(
    cr: &gtk::cairo::Context,
    text: &str,
    center_x: f32,
    center_y: f32,
    size: f32,
    color: Color,
    alpha: f32,
) {
    let layout = pangocairo::functions::create_layout(cr);
    let mut description = gtk::pango::FontDescription::from_string("Inter Bold");
    description.set_absolute_size(f64::from(size) * f64::from(gtk::pango::SCALE));
    layout.set_font_description(Some(&description));
    layout.set_text(text);
    let (width, height) = layout.pixel_size();
    set_color(cr, color, alpha);
    cr.move_to(
        f64::from(center_x - width as f32 / 2.0),
        f64::from(center_y - height as f32 / 2.0),
    );
    pangocairo::functions::show_layout(cr, &layout);
}

fn eased(value: f32) -> f32 {
    let value = value.clamp(0.0, 1.0);
    value * value * (3.0 - 2.0 * value)
}

fn draw_keys(cr: &gtk::cairo::Context, layout: &Layout, settings: &KeysSettings, anim: &AnimState) {
    if layout.pad {
        draw_pad(cr, layout, settings, anim);
        return;
    }
    let scale = layout.scale;
    let opacity = settings.opacity;
    let line_opacity = (0.25 + 0.8 * opacity).min(1.0);
    if layout.pill {
        fill_rounded(
            cr,
            0.0,
            0.0,
            layout.width,
            layout.height,
            layout.height / 2.0,
            PANEL,
            opacity,
        );
    }
    for cap in &layout.caps {
        let center_x = cap.x + cap.w / 2.0;
        let center_y = cap.y + cap.h / 2.0;
        let lit = eased(anim.lit[cap.key]);
        match settings.style {
            KeyStyle::Pill => {
                draw_text(cr, &cap.label, center_x, center_y, FONT * scale, INK, 0.34);
                if lit > 0.0 {
                    draw_text(cr, &cap.label, center_x, center_y, FONT * scale, INK, lit);
                }
            }
            KeyStyle::Outline => {
                stroke_rounded(
                    cr,
                    cap.x,
                    cap.y,
                    cap.w,
                    cap.h,
                    CAP_RADIUS * scale,
                    (0, 0, 0),
                    0.3,
                    (2.0 * scale + 2.0 * scale).max(2.0),
                );
                stroke_rounded(
                    cr,
                    cap.x + scale,
                    cap.y + scale,
                    cap.w - 2.0 * scale,
                    cap.h - 2.0 * scale,
                    (CAP_RADIUS - 1.0).max(0.0) * scale,
                    INK,
                    line_opacity,
                    2.0 * scale,
                );
                draw_text(cr, &cap.label, center_x, center_y, FONT * scale, INK, 1.0);
                if lit > 0.0 {
                    fill_rounded(cr, cap.x, cap.y, cap.w, cap.h, CAP_RADIUS * scale, INK, lit);
                    draw_text(cr, &cap.label, center_x, center_y, FONT * scale, PANEL, lit);
                }
            }
            KeyStyle::Keycaps => {
                fill_rounded(
                    cr,
                    cap.x,
                    cap.y,
                    cap.w,
                    cap.h,
                    CAP_RADIUS * scale,
                    PANEL,
                    opacity,
                );
                draw_text(cr, &cap.label, center_x, center_y, FONT * scale, INK, 1.0);
                if lit > 0.0 {
                    let inset = LIT_INSET * scale;
                    fill_rounded(
                        cr,
                        cap.x + inset,
                        cap.y + inset,
                        cap.w - inset * 2.0,
                        cap.h - inset * 2.0,
                        (CAP_RADIUS * scale - inset).max(0.0),
                        INK,
                        lit,
                    );
                    draw_text(cr, &cap.label, center_x, center_y, FONT * scale, PANEL, lit);
                }
            }
        }
    }
    if let Some(mouse) = &layout.mouse {
        draw_mouse(cr, mouse, settings, anim, line_opacity);
    }
}

fn draw_mouse(
    cr: &gtk::cairo::Context,
    mouse: &MouseBox,
    settings: &KeysSettings,
    anim: &AnimState,
    line_opacity: f32,
) {
    let unit = mouse.unit;
    let (x, y, w, h) = (mouse.x, mouse.y, mouse.w, mouse.h);
    let radius = w / 2.0;
    let opacity = settings.opacity;
    let cut = match settings.style {
        KeyStyle::Outline => (INK, line_opacity * 0.6),
        _ => (PANEL, opacity.max(0.85)),
    };
    match settings.style {
        KeyStyle::Outline => {
            stroke_rounded(
                cr,
                x,
                y,
                w,
                h,
                radius,
                (0, 0, 0),
                0.3,
                (2.0 * unit + 2.0 * unit).max(2.0),
            );
        }
        KeyStyle::Keycaps => {
            fill_rounded(cr, x, y, w, h, radius, PANEL, opacity);
        }
        KeyStyle::Pill => {
            fill_rounded(cr, x, y, w, h, radius, INK, 0.16);
        }
    }

    let left_lit = eased(anim.lit[MOUSE_LEFT]);
    let right_lit = eased(anim.lit[MOUSE_RIGHT]);
    let middle_lit = eased(anim.lit[MOUSE_MIDDLE]);
    if left_lit > 0.0 || right_lit > 0.0 {
        let _ = cr.save();
        rounded_path(cr, x, y, w, h, radius);
        cr.clip();
        if left_lit > 0.0 {
            set_color(cr, INK, left_lit);
            cr.rectangle(
                f64::from(x),
                f64::from(y),
                f64::from(w / 2.0),
                f64::from(59.0 * unit),
            );
            let _ = cr.fill();
        }
        if right_lit > 0.0 {
            set_color(cr, INK, right_lit);
            cr.rectangle(
                f64::from(x + w / 2.0),
                f64::from(y),
                f64::from(w / 2.0),
                f64::from(59.0 * unit),
            );
            let _ = cr.fill();
        }
        let _ = cr.restore();
    }

    let wheel_alpha = if middle_lit > 0.0 {
        middle_lit
    } else if settings.style == KeyStyle::Outline {
        0.5
    } else {
        0.3
    };
    fill_rounded(
        cr,
        x + 38.0 * unit,
        y + 18.0 * unit,
        10.0 * unit,
        24.0 * unit,
        5.0 * unit,
        INK,
        wheel_alpha,
    );

    set_color(cr, cut.0, cut.1);
    cr.set_line_width(f64::from((1.6 * unit).max(1.0)));
    cr.move_to(f64::from(x), f64::from(y + 59.0 * unit));
    cr.line_to(f64::from(x + w), f64::from(y + 59.0 * unit));
    cr.move_to(f64::from(x + w / 2.0), f64::from(y));
    cr.line_to(f64::from(x + w / 2.0), f64::from(y + 59.0 * unit));
    let _ = cr.stroke();

    if matches!(settings.mouse, MouseParts::Movement) {
        let center_x = x + 43.0 * unit;
        let center_y = y + 100.0 * unit;
        cr.arc(
            f64::from(center_x),
            f64::from(center_y),
            f64::from(26.0 * unit),
            0.0,
            2.0 * PI,
        );
        set_color(cr, INK, 0.4);
        cr.set_line_width(f64::from(2.0 * unit));
        let _ = cr.stroke();
        let reach = 18.0 * unit;
        let dot_x = center_x + anim.dot_x * reach;
        let dot_y = center_y + anim.dot_y * reach;
        cr.arc(
            f64::from(dot_x),
            f64::from(dot_y),
            f64::from(8.0 * unit),
            0.0,
            2.0 * PI,
        );
        set_color(cr, INK, 1.0);
        let _ = cr.fill();
    }

    if settings.style == KeyStyle::Outline {
        stroke_rounded(cr, x, y, w, h, radius, INK, line_opacity, 2.0 * unit);
    }
}

fn draw_pad(cr: &gtk::cairo::Context, layout: &Layout, settings: &KeysSettings, anim: &AnimState) {
    let scale = layout.scale;
    let opacity = settings.opacity;
    let line_opacity = (0.25 + 0.8 * opacity).min(1.0);
    let unit = |value: f32| value * scale;
    let fill_body = |x: f32, y: f32, w: f32, h: f32, r: f32| match settings.style {
        KeyStyle::Outline => {
            stroke_rounded(
                cr,
                unit(x),
                unit(y),
                unit(w),
                unit(h),
                unit(r),
                INK,
                line_opacity,
                unit(2.0),
            );
        }
        KeyStyle::Pill => {
            fill_rounded(cr, unit(x), unit(y), unit(w), unit(h), unit(r), INK, 0.16);
        }
        KeyStyle::Keycaps => {
            fill_rounded(
                cr,
                unit(x),
                unit(y),
                unit(w),
                unit(h),
                unit(r),
                PANEL,
                opacity,
            );
        }
    };
    fill_body(58.0, 16.0, 164.0, 102.0, 40.0);
    fill_body(46.0, 78.0, 66.0, 88.0, 32.0);
    fill_body(168.0, 78.0, 66.0, 88.0, 32.0);

    let shoulder = |x: f32, y: f32, w: f32, h: f32, label: &str, index: usize| {
        let lit = eased(anim.pad_lit[index]);
        let alpha = if lit > 0.0 { lit } else { 0.2 };
        fill_rounded(
            cr,
            unit(x),
            unit(y),
            unit(w),
            unit(h),
            unit(7.0),
            INK,
            alpha,
        );
        draw_text(
            cr,
            label,
            unit(x + w / 2.0),
            unit(y + h / 2.0),
            unit(8.5),
            PANEL,
            if lit > 0.0 { lit } else { 0.0 },
        );
        draw_text(
            cr,
            label,
            unit(x + w / 2.0),
            unit(y + h / 2.0),
            unit(8.5),
            INK,
            if lit > 0.0 { 0.0 } else { 0.85 },
        );
    };
    shoulder(58.0, 6.0, 58.0, 18.0, "LB", PAD_LB);
    shoulder(164.0, 6.0, 58.0, 18.0, "RB", PAD_RB);

    let arm = |x: f32, y: f32, w: f32, h: f32, index: usize| {
        let lit = eased(anim.pad_lit[index]);
        let alpha = if lit > 0.0 {
            lit
        } else {
            if settings.style == KeyStyle::Outline {
                line_opacity * 0.7
            } else {
                0.22
            }
        };
        fill_rounded(
            cr,
            unit(x),
            unit(y),
            unit(w),
            unit(h),
            unit(4.0),
            INK,
            alpha,
        );
    };
    arm(79.0, 42.0, 14.0, 16.0, PAD_UP);
    arm(79.0, 66.0, 14.0, 16.0, PAD_DOWN);
    arm(67.0, 54.0, 16.0, 14.0, PAD_LEFT);
    arm(89.0, 54.0, 16.0, 14.0, PAD_RIGHT);

    let face = |x: f32, y: f32, label: &str, index: usize| {
        let lit = eased(anim.pad_lit[index]);
        let base_alpha = if lit > 0.0 { lit } else { 0.2 };
        cr.arc(
            f64::from(unit(x)),
            f64::from(unit(y)),
            f64::from(unit(11.5)),
            0.0,
            2.0 * PI,
        );
        set_color(cr, INK, base_alpha);
        let _ = cr.fill();
        if settings.style == KeyStyle::Outline {
            cr.arc(
                f64::from(unit(x)),
                f64::from(unit(y)),
                f64::from(unit(11.5)),
                0.0,
                2.0 * PI,
            );
            set_color(cr, INK, line_opacity);
            cr.set_line_width(f64::from(unit(1.6)));
            let _ = cr.stroke();
        }
        draw_text(
            cr,
            label,
            unit(x),
            unit(y),
            unit(10.5),
            PANEL,
            if lit > 0.0 { lit } else { 0.0 },
        );
        draw_text(
            cr,
            label,
            unit(x),
            unit(y),
            unit(10.5),
            INK,
            if lit > 0.0 { 0.0 } else { 0.9 },
        );
    };
    face(196.0, 48.0, "Y", PAD_Y);
    face(176.0, 68.0, "X", PAD_X);
    face(216.0, 68.0, "B", PAD_B);
    face(196.0, 88.0, "A", PAD_A);

    let ruler = |x: f32, y: f32, w: f32, h: f32, index: usize| {
        let lit = eased(anim.pad_lit[index]);
        let alpha = if lit > 0.0 { lit } else { 0.24 };
        fill_rounded(
            cr,
            unit(x),
            unit(y),
            unit(w),
            unit(h),
            unit(h / 2.0),
            INK,
            alpha,
        );
    };
    ruler(122.0, 44.0, 13.0, 6.0, PAD_SELECT);
    ruler(145.0, 44.0, 13.0, 6.0, PAD_START);

    let stick = |x: f32, y: f32, axes: (f32, f32), index: usize| {
        let lit = eased(anim.pad_lit[index]);
        cr.arc(
            f64::from(unit(x)),
            f64::from(unit(y)),
            f64::from(unit(21.0)),
            0.0,
            2.0 * PI,
        );
        set_color(cr, INK, 0.35);
        cr.set_line_width(f64::from(unit(2.0)));
        let _ = cr.stroke();
        let dot_x = unit(x + axes.0 * 9.0);
        let dot_y = unit(y + axes.1 * 9.0);
        cr.arc(
            f64::from(dot_x),
            f64::from(dot_y),
            f64::from(unit(12.0)),
            0.0,
            2.0 * PI,
        );
        set_color(cr, INK, if lit > 0.0 { 1.0 } else { 0.85 });
        let _ = cr.fill();
    };
    stick(86.0, 112.0, anim.left_stick, PAD_L3);
    stick(196.0, 124.0, anim.right_stick, PAD_R3);

    if settings.style == KeyStyle::Outline {
        let _ = input::KEY_COUNT;
    }
}

fn draw_edit_border(cr: &gtk::cairo::Context, layout: &Layout) {
    let width = layout.width;
    let height = layout.height;
    let radius = if layout.pad {
        CAP_RADIUS * layout.scale
    } else if layout.pill {
        height / 2.0
    } else {
        CAP_RADIUS * layout.scale
    };
    stroke_rounded(
        cr,
        2.0,
        2.0,
        width - 4.0,
        height - 4.0,
        (radius - 2.0).max(0.0),
        INK,
        0.8,
        1.5,
    );
    for (x, y) in [
        (2.0, 2.0),
        (width - 2.0, 2.0),
        (2.0, height - 2.0),
        (width - 2.0, height - 2.0),
    ] {
        cr.arc(f64::from(x), f64::from(y), 4.5, 0.0, 2.0 * PI);
        set_color(cr, INK, 1.0);
        let _ = cr.fill();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> KeysSettings {
        KeysSettings::default()
    }

    #[test]
    fn action_layout_matches_the_reference_metrics() {
        let keys = settings();
        let layout = compute(&keys, 1.0, false);
        assert_eq!(layout.height, 144.0);
        assert!(layout.mouse.is_some());
        let mouse = layout.mouse.as_ref().unwrap();
        assert_eq!(mouse.w, 86.0);
        assert_eq!(mouse.h, 144.0);
        assert_eq!(layout.width, 219.0 + MOUSE_GAP + MOUSE_WIDE);
        let labels: Vec<&str> = layout.caps.iter().map(|cap| cap.label.as_str()).collect();
        assert_eq!(
            labels,
            ["Q", "W", "E", "Shift", "A", "S", "D", "Ctrl", "Space"]
        );
    }

    #[test]
    fn presets_and_mouse_off_change_the_size() {
        let mut keys = settings();
        keys.preset = KeyPreset::Movement;
        let movement = compute(&keys, 1.0, false);
        assert_eq!(movement.height, 144.0);
        assert_eq!(movement.width, 144.0 + MOUSE_GAP + MOUSE_WIDE);
        keys.preset = KeyPreset::Full;
        let full = compute(&keys, 1.0, false);
        assert_eq!(full.height, 194.0);
        assert_eq!((full.width - MOUSE_GAP - MOUSE_WIDE) as i32, 269);
        keys.mouse = MouseParts::Off;
        let no_mouse = compute(&keys, 1.0, false);
        assert!(no_mouse.mouse.is_none());
        assert_eq!(no_mouse.width as i32, 269);
    }

    #[test]
    fn pill_style_is_one_row_and_scales_with_size_and_output() {
        let mut keys = settings();
        keys.style = KeyStyle::Pill;
        let normal = compute(&keys, 1.0, false);
        assert_eq!(normal.height, 44.0);
        assert!(normal.width > 200.0);
        let bigger = compute(&keys, 2.0, false);
        assert_eq!(bigger.height, 88.0);
        assert!(bigger.width > normal.width * 1.8);
        keys.mouse = MouseParts::Off;
        let no_mouse = compute(&keys, 1.0, false);
        assert!(no_mouse.width < normal.width);
    }

    #[test]
    fn grid_snap_uses_the_same_cells_as_the_grid() {
        let snapped = snap_axis(30.0, 100.0, 800.0, 1.0, true);
        let shifts = (snapped - 400.0) / GRID_CELL;
        assert!((shifts - shifts.round()).abs() < 0.001);
        let free = snap_axis(-20.0, 100.0, 800.0, 1.0, false);
        assert_eq!(free, 0.0);
        let margin = snap_axis(27.0, 100.0, 800.0, 1.0, false);
        assert_eq!(margin, 24.0);
    }

    #[test]
    fn controller_and_keys_device_choice_follows_the_setting() {
        let mut keys = settings();
        assert!(!use_pad(&keys, LastDevice::Keys));
        assert!(use_pad(&keys, LastDevice::Controller));
        keys.device = KeyDevice::Keys;
        assert!(!use_pad(&keys, LastDevice::Controller));
        keys.device = KeyDevice::Controller;
        assert!(use_pad(&keys, LastDevice::Keys));
        let pad = compute(&keys, 1.0, true);
        assert!(pad.pad);
        assert_eq!(pad.width, PAD_WIDTH);
        assert_eq!(pad.height, PAD_HEIGHT);
    }
}
