use std::error::Error;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

use async_channel::{Receiver, Sender};

pub const BUS_NAME: &str = "org.quadrahq.QuadraOverlay";
pub const DEV_BUS_NAME: &str = "org.quadrahq.QuadraOverlay.Dev";
pub const OBJECT_PATH: &str = "/org/quadrahq/QuadraOverlay";
const KWIN_PLUGIN_ID: &str = "quadra-overlay";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Toggle,
    Show,
    Hide,
    Edit,
    Reload,
    SetPassive(bool),
    Quit,
}

static COMMANDS: OnceLock<Receiver<Command>> = OnceLock::new();

struct Service {
    sender: Sender<Command>,
}

#[zbus::interface(name = "org.quadrahq.QuadraOverlay")]
impl Service {
    fn toggle(&self) {
        let _ = self.sender.try_send(Command::Toggle);
    }

    fn show(&self) {
        let _ = self.sender.try_send(Command::Show);
    }

    fn hide(&self) {
        let _ = self.sender.try_send(Command::Hide);
    }

    fn edit(&self) {
        let _ = self.sender.try_send(Command::Edit);
    }

    fn reload(&self) {
        let _ = self.sender.try_send(Command::Reload);
    }

    fn set_passive(&self, passive: bool) {
        let _ = self.sender.try_send(Command::SetPassive(passive));
    }

    fn quit(&self) {
        let _ = self.sender.try_send(Command::Quit);
    }

    fn ping(&self) -> String {
        "pong".to_owned()
    }
}

pub fn start() -> Result<(), String> {
    if COMMANDS.get().is_some() {
        return Ok(());
    }

    let (sender, receiver) = async_channel::bounded(16);
    COMMANDS
        .set(receiver)
        .map_err(|_| "The overlay service is already running")?;

    thread::Builder::new()
        .name("quadra-overlay-dbus".to_owned())
        .spawn(move || {
            if let Err(error) = serve(sender) {
                eprintln!("The overlay's DBus service stopped: {error}");
            }
        })
        .map_err(|error| error.to_string())?;

    Ok(())
}

fn serve(sender: Sender<Command>) -> Result<(), Box<dyn Error>> {
    let connection = zbus::blocking::Connection::session()?;
    connection.request_name(bus_name())?;
    connection
        .object_server()
        .at(OBJECT_PATH, Service { sender })?;
    loop {
        thread::park();
    }
}

pub fn bus_name() -> &'static str {
    if std::env::var_os("QUADRA_OVERLAY_FORCE").is_some() {
        DEV_BUS_NAME
    } else {
        BUS_NAME
    }
}

pub fn stream() -> Option<Receiver<Command>> {
    COMMANDS.get().cloned()
}

const TARGET_SCREEN: &str = r#"function targetScreen() {
    const screens = workspace.screens;
    if (DISPLAY && screens) {
        for (let index = 0; index < screens.length; index++) {
            if (screens[index].name === DISPLAY) {
                return screens[index];
            }
        }
    }
    const order = workspace.screenOrder;
    if (order && order.length > 0) {
        return order[0];
    }
    if (screens && screens.length > 0) {
        return screens[0];
    }
    return workspace.activeScreen;
}"#;

fn js_string(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn script(shortcut: &str, display: &str) -> String {
    let shortcut = js_string(shortcut);
    let display = js_string(display);
    format!(
        r#"// Quadra overlay KWin integration.
// Keeps the overlay maximized on its chosen output and binds the toggle shortcut.

const TITLE = "Quadra Overlay";
const WM_CLASS = "quadra-overlay";
const SHORTCUT = "{shortcut}";
const DISPLAY = "{display}";

{TARGET_SCREEN}

function classOf(client) {{
    if (!client) {{
        return "";
    }}
    return String(client.resourceClass || "");
}}

function isOverlay(client) {{
    if (!client) {{
        return false;
    }}
    const name = classOf(client);
    const caption = String(client.caption || "");
    return name === WM_CLASS && caption === TITLE;
}}

function overlay() {{
    const windows = workspace.windowList();
    for (let index = 0; index < windows.length; index++) {{
        const client = windows[index];
        if (isOverlay(client)) {{
            return windows[index];
        }}
    }}
    return null;
}}

function pin(client) {{
    if (!client || !isOverlay(client)) {{
        return;
    }}
    const screen = targetScreen();
    if (screen && (!client.output || client.output.name !== screen.name)) {{
        workspace.sendClientToScreen(client, screen);
    }}
    client.keepAbove = true;
    client.skipTaskbar = true;
    client.skipSwitcher = true;
    if (!client.maximized) {{
        client.setMaximize(true, true);
    }}
}}

function notify(method) {{
    callDBus(
        "org.quadrahq.QuadraOverlay",
        "/org/quadrahq/QuadraOverlay",
        "org.quadrahq.QuadraOverlay",
        method
    );
}}

function show() {{
    const client = overlay();
    if (client) {{
        client.minimized = false;
        pin(client);
        workspace.activeWindow = client;
    }}
    notify("Show");
}}

function hide() {{
    notify("Hide");
}}

function toggle() {{
    const client = overlay();
    if (client && client.minimized) {{
        show();
    }} else {{
        notify("Toggle");
    }}
}}

function edit() {{
    notify("Edit");
}}

function apply(client) {{
    pin(client);
}}

workspace.windowList().forEach(apply);
workspace.windowAdded.connect(apply);
workspace.windowActivated.connect(apply);
registerShortcut("QuadraOverlayToggle", "Quadra overlay", SHORTCUT, toggle);
registerShortcut("QuadraOverlayShow", "Show Quadra overlay", "", show);
registerShortcut("QuadraOverlayEdit", "Edit Quadra overlays", "F8", edit);
"#
    )
}

pub fn metadata() -> &'static str {
    r#"{
    "KPlugin": {
        "Id": "quadra-overlay",
        "Name": "Quadra Overlay",
        "Description": "Keeps Quadra's overlay above Roblox and binds its shortcut.",
        "Version": "1.1",
        "License": "MIT",
        "EnabledByDefault": false
    },
    "X-Plasma-API": "javascript",
    "X-Plasma-MainScript": "code/main.js",
    "KPackageStructure": "KWin/Script"
}
"#
}

pub fn install_script(shortcut: &str, display: &str) -> Result<PathBuf, String> {
    let base = script_directory().ok_or_else(|| "No data directory".to_owned())?;
    let code = base.join("contents").join("code");
    fs::create_dir_all(&code).map_err(|error| error.to_string())?;
    fs::write(base.join("metadata.json"), metadata()).map_err(|error| error.to_string())?;
    fs::write(code.join("main.js"), script(shortcut, display))
        .map_err(|error| error.to_string())?;
    enable_script()?;
    reload_script_in_kwin()?;
    Ok(base)
}

fn enable_script() -> Result<(), String> {
    let path = dirs::config_dir()
        .ok_or_else(|| "No configuration directory".to_owned())?
        .join("kwinrc");
    set_plugin_enabled(&path, true)
}

fn set_plugin_enabled(path: &Path, enabled: bool) -> Result<(), String> {
    let text = fs::read_to_string(path).unwrap_or_default();
    let value = if enabled { "true" } else { "false" };
    let updated = with_ini_value(&text, "Plugins", "quadra-overlayEnabled", value);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let temporary = path.with_extension("quadra-overlay.tmp");
    fs::write(&temporary, updated).map_err(|error| error.to_string())?;
    fs::set_permissions(&temporary, fs::Permissions::from_mode(0o600))
        .map_err(|error| error.to_string())?;
    fs::rename(&temporary, path).map_err(|error| error.to_string())
}

fn with_ini_value(text: &str, section: &str, key: &str, value: &str) -> String {
    let mut lines = text.lines().map(str::to_owned).collect::<Vec<_>>();
    let header = format!("[{section}]");
    let entry = format!("{key}={value}");
    let key_prefix = format!("{key}=");
    let start = lines.iter().position(|line| line.trim() == header);
    if let Some(start) = start {
        let end = lines
            .iter()
            .enumerate()
            .skip(start + 1)
            .find(|(_, line)| line.trim_start().starts_with('['))
            .map(|(index, _)| index)
            .unwrap_or(lines.len());
        let existing = (start + 1..end).find(|index| {
            let line = lines[*index].trim_start();
            line == key || line.starts_with(&key_prefix)
        });
        match existing {
            Some(index) => lines[index] = entry,
            None => lines.insert(end, entry),
        }
    } else {
        if lines.last().is_some_and(|line| !line.is_empty()) {
            lines.push(String::new());
        }
        lines.push(header);
        lines.push(entry);
    }
    let mut updated = lines.join("\n");
    updated.push('\n');
    updated
}

fn reload_script_in_kwin() -> Result<(), String> {
    let was_loaded = script_is_loaded().unwrap_or(false);
    if was_loaded {
        unload_script()?;
        wait_for_script_state(false, Duration::from_secs(2))?;
    }
    reconfigure_kwin();
    if !was_loaded && script_is_loaded().is_none() {
        return Err("KWin scripting interface is not available".to_owned());
    }
    wait_for_script_state(true, Duration::from_secs(2))?;
    Ok(())
}

fn script_is_loaded() -> Option<bool> {
    let connection = zbus::blocking::Connection::session().ok()?;
    let proxy = zbus::blocking::Proxy::new(
        &connection,
        "org.kde.KWin",
        "/Scripting",
        "org.kde.kwin.Scripting",
    )
    .ok()?;
    proxy
        .call::<_, _, bool>("isScriptLoaded", &(KWIN_PLUGIN_ID,))
        .ok()
}

fn unload_script() -> Result<(), String> {
    let connection = zbus::blocking::Connection::session().map_err(|error| error.to_string())?;
    let proxy = zbus::blocking::Proxy::new(
        &connection,
        "org.kde.KWin",
        "/Scripting",
        "org.kde.kwin.Scripting",
    )
    .map_err(|error| error.to_string())?;
    proxy
        .call::<_, _, bool>("unloadScript", &(KWIN_PLUGIN_ID,))
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn wait_for_script_state(loaded: bool, timeout: Duration) -> Result<(), String> {
    let deadline = Instant::now() + timeout;
    loop {
        match script_is_loaded() {
            Some(current) if current == loaded => return Ok(()),
            Some(_) if Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(25));
            }
            Some(_) if loaded => {
                return Err("KWin did not load the overlay script".to_owned());
            }
            Some(_) => {
                return Err("KWin did not unload the old overlay script".to_owned());
            }
            None => return Err("KWin scripting interface is not available".to_owned()),
        }
    }
}

fn reconfigure_kwin() {
    let Ok(connection) = zbus::blocking::Connection::session() else {
        return;
    };
    let Ok(proxy) =
        zbus::blocking::Proxy::new(&connection, "org.kde.KWin", "/KWin", "org.kde.KWin")
    else {
        return;
    };
    let _ = proxy.call::<_, _, ()>("reconfigure", &());
}

fn script_directory() -> Option<PathBuf> {
    dirs::data_dir().map(|directory| {
        directory
            .join("kwin")
            .join("scripts")
            .join("quadra-overlay")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_script_binds_the_shortcut_and_keeps_the_overlay_above() {
        let source = script("Ctrl+Shift+O", "");
        assert!(source.contains("Ctrl+Shift+O"));
        assert!(source.contains("const DISPLAY = \"\";"));
        assert!(source.contains("registerShortcut"));
        assert!(source.contains("QuadraOverlayShow"));
        assert!(source.contains("QuadraOverlayEdit"));
        assert!(source.contains("notify(\"Edit\")"));
        assert!(source.contains("client.keepAbove = true"));
        assert!(source.contains("client.minimized = false"));
        assert!(source.contains("workspace.activeWindow = client"));
        assert!(source.contains("workspace.screenOrder"));
        assert!(source.contains("screens[index].name === DISPLAY"));
        assert!(source.contains("workspace.sendClientToScreen(client, screen)"));
        assert!(source.contains("const TITLE = \"Quadra Overlay\";"));
        assert!(source.contains("const WM_CLASS = \"quadra-overlay\";"));
        assert!(source.contains("caption === TITLE"));
        assert!(source.contains("name === WM_CLASS && caption === TITLE"));
        assert!(!source.contains("caption === TITLE || name === WM_CLASS"));
        assert!(source.contains("if (!client) {"));
        assert!(!source.contains("PANEL_PREFIX"));
        assert!(!source.contains("PanelWindowState"));
    }

    #[test]
    fn the_script_targets_the_configured_display_and_escapes_it() {
        let source = script("Ctrl+Shift+O", "DP-1");
        assert!(source.contains("const DISPLAY = \"DP-1\";"));
        let escaped = script("Ctrl+Shift+O", "DP\"1");
        assert!(escaped.contains("const DISPLAY = \"DP\\\"1\";"));
    }

    #[test]
    fn the_script_does_not_handle_panel_windows() {
        let source = script("Ctrl+Alt+L", "");
        assert!(!source.contains("PANEL_PREFIX"));
        assert!(!source.contains("NOTIFICATION_ID"));
        assert!(!source.contains("PanelWindowState"));
    }

    #[test]
    fn checked_in_kwin_script_matches_the_generated_default_script() {
        assert_eq!(
            include_str!("../kwin/quadra-overlay.kwin.js"),
            script("Ctrl+Alt+L", "")
        );
    }

    #[test]
    fn metadata_is_valid_json_with_the_expected_plugin_id() {
        let parsed: serde_json::Value = serde_json::from_str(metadata()).unwrap();
        assert_eq!(parsed["KPlugin"]["Id"], "quadra-overlay");
        assert_eq!(parsed["KPlugin"]["License"], "MIT");
        assert_eq!(parsed["X-Plasma-API"], "javascript");
        assert_eq!(parsed["X-Plasma-MainScript"], "code/main.js");
        assert_eq!(parsed["KPackageStructure"], "KWin/Script");
    }

    #[test]
    fn enabling_the_script_keeps_the_rest_of_the_kwin_config() {
        let path = std::env::temp_dir().join(format!("quadra-kwinrc-{}", std::process::id()));
        let _ = fs::remove_file(&path);

        set_plugin_enabled(&path, true).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "[Plugins]\nquadra-overlayEnabled=true\n"
        );

        fs::write(
            &path,
            "[Plugins]\nblurEnabled=false\nquadra-overlayEnabled=false\n\n[Effect-BLUR]\nBlurStrength=5\n",
        )
        .unwrap();
        set_plugin_enabled(&path, true).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains("blurEnabled=false"));
        assert!(text.contains("quadra-overlayEnabled=true"));
        assert!(text.contains("BlurStrength=5"));
        assert_eq!(text.matches("quadra-overlayEnabled=").count(), 1);

        let _ = fs::remove_file(&path);
    }
}
