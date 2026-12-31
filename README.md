<p align="center">
  <img src="data/icons/hicolor/256x256/apps/org.quadrahq.Quadra.png" alt="Quadra logo" width="160">
</p>

<h1 align="center">
 Quadra, by QuadraHQ.
</h1>

 <p align="center">
    <a href="https://discord.gg/W8jXfngc8z">
      <img src="https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white" alt="Discord" width="140">
   </a>
 </p>

<p align="center">
  A bootstrapper for the macOS Roblox Player & Studio client, running on Linux through <a href="https://github.com/microlift/rosemary">Rosemary</a>.
</p>

## Install

<a href='https://flathub.org/apps/org.quadrahq.Quadra'>
  <img width='180' alt='Get it on Flathub' src='https://flathub.org/api/badge?locale=en'/>
</a>

or via the installation script:

```
curl -fsSL https://quadrahq.org/install.sh | bash
```

This installs the newest Quadra as an AppImage in `~/.local/bin` and adds it to the app menu. Run it again to update.
Options go after `bash -s --`, for example `curl -fsSL https://quadrahq.org/install.sh | bash -s -- --flatpak`:

- `--flatpak`: install the Flatpak bundle instead
- `--native`: build Quadra on this computer instead
- `--tarball`: same as native, but with pre-compiled binaries
- `--version TAG`: install a specific release, such as `v0.50.0-alpha.3`
- `--uninstall`: remove Quadra but keep its data and your Roblox sign-in; add `--purge` to delete those too

The installer checks every download against the release's `SHA256SUMS` before installing it.

### ARM64

Quadra runs on aarch64 Linux too. Without help, Rosemary emulates Roblox's Intel build there, which is slow.
Loading [Rosemary's kernel module](https://github.com/QuadraHQ/rosemary-fork/blob/quadra-vr/docs/installing.md#native-arm64-on-aarch64-linux)
lets Quadra install Roblox's arm64 build and run it natively instead; Quadra switches builds by itself once
`/dev/rosemary` exists. Kernels that use KPTI clear the register the module sets, so on those Roblox stays emulated.

## Build instructions

**Prerequisites:**

- Git
- Rust 1.92+
- A C compiler (Quadra's GUI, iced, loads Wayland/X11, xkbcommon and the GPU driver at runtime, so no GUI headers are needed)
- flatpak-builder for building Flatpaks
- curl for building AppImages

**Fetch source:**

```
git clone https://github.com/QuadraHQ/quadra && cd quadra
```

**Build directly from source:**

```
cargo build
```

**Build Flatpak:**

```
cd build/flatpak && flatpak-builder --force-clean --user --install-deps-from=flathub --repo=repo --install build-dir org.quadrahq.Quadra.yml
```

**Build AppImage:**

```
./build/appimage/build.sh
```

The AppImage is written to `build/appimage/Quadra-<arch>.AppImage`, where `<arch>` is `x86_64` or `aarch64`.

**Nix:**

Try it without installing:

```sh
nix run github:QuadraHQ/quadra
```

This compiles Quadra from source.

Flake input:

```Nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    quadra.url = "github:QuadraHQ/quadra";
  };
}
```

```Nix
{
  environment.systemPackages = with pkgs; [
    inputs.quadra.packages.${pkgs.stdenv.hostPlatform.system}.quadra
  ];
}
```

To get newer versions, update the input with `nix flake update quadra`.

**GUIX:**

Channel input:

```Scheme
(cons*

(channel
 (name 'quadra)
 (url "https://github.com/QuadraHQ/Quadra.git")
 (branch "main"))

%default-channels)
```

Update channel:


```sh
guix pull
```

Add to packages:


```Scheme
(packages (append (list
	  quadra) %base-packages))
```

## Relevant directories

- `~/.local/share/quadra`: Where Quadra stores its data
- `~/.local/share/quadra/prefix`: The Rosemary prefix Roblox runs in, unless you choose another one in Settings
- `~/.local/share/quadra/prefixes/<name>`: Rosemary prefixes you created
- `~/.local/share/quadra/rosemary/<version>`: Installed Rosemary versions, each as the package chosen in the Rosemary settings
- `~/.local/share/quadra/appimage-runners/<name>`: Unpacked Rosemary AppImages you added as runners
- `~/.local/share/quadra/roblox`: The Roblox Player installation
- `~/.local/share/quadra/logs`: Quadra and Roblox logs
- `~/.local/share/quadra/modifications`: Your own files that Quadra overlays onto the Roblox client (see the Mods settings)
- `~/.local/share/quadra/mods-backup`: The original Roblox files that mods replaced, so they can be put back
- `~/.local/share/quadra/mods-backup-extra`: The same for the icons and logos that mods change outside Roblox's `content` folder
- `~/.cache/quadra/downloads`: Downloaded files, such as Rosemary and Roblox packages
- `~/.config/quadra/themes`: Themes you imported from CSS files
- `~/.cache/quadra/game-art`: Pictures and names of the games in your history
- `~/.config/quadra/fonts`: Fonts you imported for Quadra's own text
- `~/.local/share/butter/runners` and `~/.var/app/io.github.microlift.butter/data/butter/runners`: Butter runner directories that Quadra also detects runners from

## Play and Games

Play shows your last game with its art, Play and Rejoin, your recent games and your loadouts. Games lists every game you joined through Quadra with its servers. The pictures and names come from Roblox's public pages, only for games in your history and without signing in, and stay in `~/.cache/quadra/game-art`. Theme › Layout › Get game art from Roblox turns that off.

Ctrl+K or Ctrl+F searches games, loadouts, settings, themes and actions. The whole window works from the keyboard too: Tab moves between controls, arrows move inside a group and Enter or Space presses.

## Colours

Theme › Colours has three colours: background, panels and accent. Quadra works out the rest and keeps text readable. Shuffle picks three that suit each other, a colour code copies them to someone else, and Save theme keeps them as a theme of your own. Adaptive takes the colours from the art of the game you play. Day and night uses one theme while your desktop is light and another while it is dark.

## Loadouts

A loadout is a named set of the graphics and speed settings in Tune, such as Competitive, Balanced and Pretty. Choose one on Play or in Tune › Graphics, save your own, or let a game always start with the same one. Loadouts apply the next time Roblox starts, and leave the processor settings alone. A game's own loadout applies when Quadra starts the game, not when a browser link does.

## Late warp and Rosemary tuning

Tune has controls for the late warp build of Rosemary ([redybcs/rosemary](https://github.com/redybcs/rosemary)): late warp and its prediction, NVIDIA Reflex, DLSS antialiasing, Smooth Motion, filled-in frames and a separate game frame rate, ray and path tracing, along with extra shadows, glow and edge smoothing, HDR, photos, render and 3D scene scale, CPU options, a key map and the microphone. They apply to Roblox, not Studio, the next time it starts, and builds without a feature ignore its setting. An environment variable for the same thing wins over the setting; Move here turns such variables into settings.

## Terminal interface

`quadra tui` opens Quadra in the terminal instead of a window, with the same launch actions, settings and logs. `--screen`, `--category` and `--page` choose where it starts, for example `quadra tui --screen settings --category mods`. Settings › System › Use Quadra in a terminal makes the app menu shortcut open it.

## Background picture

Theme › Background › Background picture shows a PNG, JPEG or WebP picture behind Quadra instead of the theme's background. The chosen background animation plays over it, adding only its light, such as rain, petals or snow. Picture dimming shades the picture in the theme's window colour so text stays readable.

## Font and text size

Theme › Layout › Font changes the font of Quadra's own text, whatever the theme. It offers Quadra's built-in fonts, the preset game fonts and any `.ttf` or `.otf` font you import; each one is shown in its own typeface. Text size makes Quadra's text from 80% to 150% of its usual size.

## Custom themes

Quadra's own themes are CSS files too: see [`data/themes/`](data/themes) for complete examples.

The Import CSS theme card in Theme › Colours imports a theme from a CSS file. Quadra only reads custom properties, so a theme sets colours and a few other values, not selectors or layout:

```css
:root {
  --name: "Midnight";
  --window: #0d1520;
  --card: rgba(255, 255, 255, 0.05);
  --text: #e6edf3;
  --accent: #58a6ff;
  --radius: 12px;
  --font: "Inter";
  --background: linear-gradient(180deg, #0d1520, #10263d);
  --animation: waves;
  --animation-colors: #1d4f91, #2389c9, #7fd3f0;
}
```

- Colours: `--window`, `--surface`, `--card`, `--text`, `--dimmed`, `--accent`, `--on-accent`, `--accent-text`, `--border`, `--strong-border`, `--raised`, `--hovered`, `--pressed`, `--field`, `--dialog`, `--shade`, `--title-bar`, `--destructive`, `--success`, `--warning`. `--surface` is the colour of panels. `--title-bar` and `--card` only matter without it: then a solid `--title-bar` is used, or `--window` with `--card` over it. Use `#rgb`, `#rrggbb`, `#rrggbbaa`, `rgb()` or `rgba()`.
- `--radius` in pixels, `--font` and `--mono-font` as the name of an installed font, and `--name` for the name shown in Settings (the file name otherwise).
- `--background`: a colour or a `linear-gradient(…)` with up to 8 colours. It shows when the theme has no animation.
- `--pattern`: `grid`, `lines`, `scanlines` or `none`, drawn behind the window instead of `--background`, in `--pattern-color`.
- `--animation`: `aurora`, `embers`, `leaves`, `scanlines`, `waves`, `fireflies`, `bokeh`, `warp`, `rain`, `lava`, `silk`, `snow`, `petals`, `horizon`, `lines`, `facets` or `none`, with up to three `--animation-colors`. Most of them add light, so they look best on dark themes.

Anything left out comes from Adwaita's light or dark look, picked by how bright `--window` is. Values Quadra can't read are skipped and named in the log. The animation and its colours can also be changed for any theme in Theme › Background.

## Fonts

The preset fonts for the game's text are under the SIL Open Font License; each one's licence sits next to it in `data/mods/fonts/`.

## Icons

Quadra uses [Phosphor](https://phosphoricons.com) icons under the MIT licence, in `assets/icons/phosphor/`.

## License

MIT.
