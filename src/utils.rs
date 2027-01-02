use adw::prelude::*;
use std::cell::RefCell;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::rc::Rc;

pub const APP_ICON_PNG: &[u8] =
    include_bytes!("../data/icons/hicolor/256x256/apps/org.quadrahq.Quadra.png");

const BUNDLED_FONTS: [(&str, &[u8]); 2] = [
    ("Archivo.ttf", include_bytes!("../assets/fonts/Archivo.ttf")),
    (
        "JetBrainsMono.ttf",
        include_bytes!("../assets/fonts/JetBrainsMono.ttf"),
    ),
];

pub fn register_bundled_fonts() {
    let font_map = pangocairo::FontMap::default();
    let fonts_directory = gtk::glib::user_cache_dir().join("quadra").join("fonts");
    for (name, contents) in BUNDLED_FONTS {
        let file = fonts_directory.join(name);
        if let Err(error) = register_font(&font_map, &file, contents) {
            eprintln!("Failed to load the {name} font: {error}");
        }
    }
}

fn register_font(
    font_map: &pango::FontMap,
    file: &std::path::Path,
    contents: &[u8],
) -> anyhow::Result<()> {
    if std::fs::read(file).ok().as_deref() != Some(contents) {
        create_parent_directory(file)?;
        std::fs::write(file, contents)?;
    }
    font_map.add_font_file(file)?;
    Ok(())
}

pub fn scroll_into_view_once_shown(widget: &impl IsA<gtk::Widget>) {
    widget.add_tick_callback(|widget, _| {
        let is_laid_out = widget.width() > 0;
        if !is_laid_out {
            return gtk::glib::ControlFlow::Continue;
        }

        let viewport = widget
            .ancestor(gtk::Viewport::static_type())
            .and_downcast::<gtk::Viewport>();
        if let Some(viewport) = viewport {
            viewport.scroll_to(widget, None);
        }
        gtk::glib::ControlFlow::Break
    });
}

pub fn run_after_first_frame(widget: &impl IsA<gtk::Widget>, action: impl FnOnce() + 'static) {
    let pending_action = Rc::new(RefCell::new(Some(action)));
    widget.connect_realize(move |widget| {
        let Some(frame_clock) = widget.frame_clock() else {
            return;
        };
        if pending_action.borrow().is_none() {
            return;
        }
        let after_paint_handler = Rc::new(RefCell::new(None));
        let handler = frame_clock.connect_after_paint(gtk::glib::clone!(
            #[strong]
            pending_action,
            #[strong]
            after_paint_handler,
            move |frame_clock| {
                if let Some(handler) = after_paint_handler.take() {
                    frame_clock.disconnect(handler);
                }
                if let Some(action) = pending_action.take() {
                    action();
                }
            }
        ));
        after_paint_handler.replace(Some(handler));
    });
}

pub fn unfocus_on_outside_click(container: &impl IsA<gtk::Widget>) {
    let gesture = gtk::GestureClick::new();
    // Capture phase, so this runs before the clicked child handles the event.
    gesture.set_propagation_phase(gtk::PropagationPhase::Capture);

    gesture.connect_pressed(|gesture, _, x, y| {
        let Some(container) = gesture.widget() else {
            return;
        };
        let Some(root) = container.root() else { return };
        let Some(focus) = root.focus() else { return };

        // In an Entry, the focus sits on its inner gtk::Text child.
        if !focus.is::<gtk::Text>() {
            return;
        }
        let field = focus.parent().unwrap_or(focus);

        let clicked = container.pick(x, y, gtk::PickFlags::DEFAULT);
        let inside = clicked.is_some_and(|w| w == field || w.is_ancestor(&field));
        if !inside {
            root.set_focus(None::<&gtk::Widget>);
        }
    });

    container.add_controller(gesture);
}

pub fn point_at_what_is_clickable(window: &adw::ApplicationWindow) {
    point_at_what_is_clickable_in(window);
    window.connect_visible_dialog_notify(|window| {
        if let Some(dialog) = window.visible_dialog() {
            point_at_what_is_clickable_in(&dialog);
        }
    });
}

fn point_at_what_is_clickable_in(container: &impl IsA<gtk::Widget>) {
    let motion = gtk::EventControllerMotion::new();
    motion.set_propagation_phase(gtk::PropagationPhase::Capture);
    motion.connect_motion(|motion, x, y| {
        let hovered = motion
            .widget()
            .and_then(|container| container.pick(x, y, gtk::PickFlags::DEFAULT));
        if let Some(clickable) = hovered.and_then(clickable_around)
            && clickable.cursor().is_none()
        {
            clickable.set_cursor_from_name(Some("pointer"));
        }
    });
    container.add_controller(motion);
}

fn clickable_around(widget: gtk::Widget) -> Option<gtk::Widget> {
    let mut around = Some(widget);
    while let Some(widget) = around {
        if is_clickable(&widget) {
            return Some(widget);
        }
        around = widget.parent();
    }
    None
}

fn is_clickable(widget: &gtk::Widget) -> bool {
    let is_clickable_row = widget
        .downcast_ref::<gtk::ListBoxRow>()
        .is_some_and(ListBoxRowExt::is_activatable);
    is_clickable_row || widget.is::<gtk::Button>() || widget.is::<gtk::Switch>()
}

pub fn find_in_path(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|directory| directory.join(program))
        .find(|candidate| is_executable_file(candidate))
}

pub fn is_executable_file(path: &std::path::Path) -> bool {
    path.metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

pub fn program_starts(program: &std::path::Path) -> bool {
    Command::new(program)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

pub fn path_for_display(path: &std::path::Path) -> String {
    match path.strip_prefix(gtk::glib::home_dir()) {
        Ok(path_inside_home) => format!("~/{}", path_inside_home.display()),
        Err(_) => path.display().to_string(),
    }
}

pub fn x11_is_available() -> bool {
    std::env::var_os("DISPLAY").is_some_and(|display| !display.is_empty())
}

pub fn is_running_in_flatpak() -> bool {
    cfg!(debug_assertions) && std::env::var_os("QUADRA_PRETEND_FLATPAK").is_some()
        || std::path::Path::new("/.flatpak-info").exists()
}

pub fn files_under(path: &std::path::Path) -> std::io::Result<Vec<PathBuf>> {
    if !path.is_dir() {
        return Ok(vec![path.to_owned()]);
    }
    let mut files = Vec::new();
    for entry in std::fs::read_dir(path)? {
        files.extend(files_under(&entry?.path())?);
    }
    files.sort();
    Ok(files)
}

pub fn create_parent_directory(path: &std::path::Path) -> std::io::Result<()> {
    match path.parent() {
        Some(parent) => std::fs::create_dir_all(parent),
        None => Ok(()),
    }
}

pub fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let mut decoded = Vec::with_capacity(text.len() * 3 / 4);
    let mut buffer = 0u32;
    let mut bits = 0;
    for byte in text.trim_end_matches('=').bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        };
        buffer = buffer << 6 | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            decoded.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    Some(decoded)
}

pub fn choose_file(
    widget: &impl IsA<gtk::Widget>,
    extensions: &[&str],
    when_chosen: impl FnOnce(&std::path::Path) + 'static,
) {
    let filter = gtk::FileFilter::new();
    for extension in extensions {
        filter.add_suffix(extension);
    }
    let dialog = gtk::FileDialog::builder()
        .modal(true)
        .default_filter(&filter)
        .build();
    let window = widget.root().and_downcast::<gtk::Window>();
    dialog.open(
        window.as_ref(),
        gtk::gio::Cancellable::NONE,
        move |chosen| {
            if let Some(path) = chosen.ok().and_then(|file| file.path()) {
                when_chosen(&path);
            }
        },
    );
}

pub fn format_playtime(seconds: u64) -> String {
    let minutes = seconds / 60;
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

#[cfg(test)]
mod tests {
    use super::decode_base64;

    #[test]
    fn decodes_with_and_without_padding() {
        assert_eq!(decode_base64("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(decode_base64("aGVsbG8").unwrap(), b"hello");
        assert_eq!(decode_base64("eyJBIjoxfQ").unwrap(), br#"{"A":1}"#);
        assert!(decode_base64("a*b").is_none());
    }
}

#[cfg(test)]
mod playtime_tests {
    use super::format_playtime;

    #[test]
    fn formats_playtime_compactly() {
        assert_eq!(format_playtime(0), "0 min");
        assert_eq!(format_playtime(59), "0 min");
        assert_eq!(format_playtime(60 * 45), "45 min");
        assert_eq!(format_playtime(3600 * 2), "2 h");
        assert_eq!(format_playtime(3600 * 2 + 60 * 15), "2 h 15 min");
    }
}

pub struct PresetFont {
    pub family: &'static str,
    pub bytes: &'static [u8],
}

macro_rules! preset_font {
    ($family:literal, $folder:literal) => {
        PresetFont {
            family: $family,
            bytes: include_bytes!(concat!("../data/mods/fonts/", $folder, "/Font.ttf")),
        }
    };
}

pub const PRESET_FONTS: [PresetFont; 6] = [
    preset_font!("Comic Neue", "comic_neue"),
    preset_font!("Press Start 2P", "press_start"),
    preset_font!("Bangers", "bangers"),
    preset_font!("VT323", "vt323"),
    preset_font!("Patrick Hand", "patrick_hand"),
    preset_font!("Atkinson Hyperlegible", "atkinson_hyperlegible"),
];
