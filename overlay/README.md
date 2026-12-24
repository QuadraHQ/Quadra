# Quadra GTK 4 overlay

The overlay is built into the main Quadra executable as an internal library. Quadra shows it for Roblox Player sessions when **Settings → Overlay → Start with Roblox** is on. It opens a layer-shell window above Roblox on Wayland and a normal window on other desktops. GNOME does not support layer-shell, so it uses a normal window there.

## Build and run

```sh
cargo build
./target/debug/quadra --overlay-preview
```

`--overlay-preview` uses sample data. A normal session reads the current Roblox session and game data from the Quadra prefix.

Quadra passes its selected prefix to the overlay. The overlay also accepts the `QUADRA_OVERLAY_PREFIX` and `QUADRA_PREFIX` variables, `QUADRA_OVERLAY_DATA_DIR` for an extra data directory, and `QUADRA_OVERLAY_CONFIG` for an alternate settings file.

## Panels

- **Servers**: joinable public servers in the current game, private servers from any game you can join, current game detection, server information and joining.
- **Badges**: badge browsing, metadata, earned badges and dates.
- **Games**: experience search, favorites, artwork and game information.
- **History**: local game history from Quadra's session data.
- **Notes**: automatic saving, persistent storage, atomic writes and recovery.
- **Settings**: shortcut instructions, panel opacity, notifications, window behavior and persistent preferences.
- **Browser** and **Privacy** panels.
- Dock, floating panels, dragging, pinning, closing and saved layouts.

## Settings and notes

The overlay stores its settings in `~/.config/quadra/overlay.toml`. Notes are in `~/.config/quadra/overlay-notes.txt`, with `overlay-notes.txt.bak` as the last good copy and `overlay-notes.saved-at` as the save time.

## Wayland and KWin

The overlay uses `gtk4-layer-shell` when the Wayland compositor supports the layer-shell protocol. It uses the overlay layer with exclusive zone 0 and on-demand keyboard input. If layer-shell is not available, it falls back to a normal GTK window. GNOME does not support layer-shell, so the overlay opens as a normal window on GNOME.

On KWin, install the optional script from **Settings → Overlay**. Quadra writes it to `~/.local/share/kwin/scripts/quadra-overlay`, enables it in `kwinrc` and asks KWin to reload. Change the toggle key in **System Settings → Shortcuts → KWin**.

## License

MIT. The Inter font in `assets` is covered by `assets/Inter-OFL.txt`. Third-party notices are in the repository's `THIRD_PARTY_NOTICES.md`.
