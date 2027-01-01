// Quadra overlay KWin integration.
// Keeps the overlay maximized on its chosen output and binds the toggle shortcut.

const TITLE = "Quadra Overlay";
const WM_CLASS = "quadra-overlay";
const SHORTCUT = "Ctrl+Alt+L";
const DISPLAY = "";

function targetScreen() {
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
}

function classOf(client) {
    if (!client) {
        return "";
    }
    return String(client.resourceClass || "");
}

function isOverlay(client) {
    if (!client) {
        return false;
    }
    const name = classOf(client);
    const caption = String(client.caption || "");
    return name === WM_CLASS && caption === TITLE;
}

function overlay() {
    const windows = workspace.windowList();
    for (let index = 0; index < windows.length; index++) {
        const client = windows[index];
        if (isOverlay(client)) {
            return windows[index];
        }
    }
    return null;
}

function pin(client) {
    if (!client || !isOverlay(client)) {
        return;
    }
    const screen = targetScreen();
    if (screen && (!client.output || client.output.name !== screen.name)) {
        workspace.sendClientToScreen(client, screen);
    }
    client.keepAbove = true;
    client.skipTaskbar = true;
    client.skipSwitcher = true;
    if (!client.maximized) {
        client.setMaximize(true, true);
    }
}

function notify(method) {
    callDBus(
        "org.quadrahq.QuadraOverlay",
        "/org/quadrahq/QuadraOverlay",
        "org.quadrahq.QuadraOverlay",
        method
    );
}

function show() {
    const client = overlay();
    if (client) {
        client.minimized = false;
        pin(client);
        workspace.activeWindow = client;
    }
    notify("Show");
}

function hide() {
    notify("Hide");
}

function toggle() {
    const client = overlay();
    if (client && client.minimized) {
        show();
    } else {
        notify("Toggle");
    }
}

function edit() {
    notify("Edit");
}

function apply(client) {
    pin(client);
}

workspace.windowList().forEach(apply);
workspace.windowAdded.connect(apply);
workspace.windowActivated.connect(apply);
registerShortcut("QuadraOverlayToggle", "Quadra overlay", SHORTCUT, toggle);
registerShortcut("QuadraOverlayShow", "Show Quadra overlay", "", show);
registerShortcut("QuadraOverlayEdit", "Edit Quadra overlays", "F8", edit);
