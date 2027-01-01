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
  A bootstrapper for the macOS Roblox Player & Studio client through <a href="https://github.com/microlift/rosemary">Rosemary</a>.
</p>

## Install

<a href='https://flathub.org/apps/org.quadrahq.Quadra'>
  <img width='180' alt='Get it on Flathub' src='https://flathub.org/api/badge?locale=en'/>
</a>

or via the installation script:

```
curl -fsSL https://quadrahq.org/install.sh | bash
```

Options:

- `--flatpak`: install the Flatpak bundle from GitHub Actions
- `--native`: build Quadra on this computer instead
- `--tarball`: same as native, but with pre-compiled binaries
- `--kernel-module`: install only Rosemary's kernel module, for [ARM64](#arm64) computers
- `--version TAG`: install a specific release, such as `v0.55.0`
- `--uninstall`: remove Quadra but keep its data and your Roblox sign-in; add `--purge` to delete those too

### ARM64

Roblox works without extra setup, but Rosemary has to translate it. For more speed, install Rosemary's kernel module, then restart Quadra:

```sh
curl -fsSL https://quadrahq.org/install.sh | bash -s -- --kernel-module
```

It needs DKMS, make, a C compiler and your kernel's headers. Add `--uninstall` to remove it.

With the Flatpak, also run `flatpak override --user --device=all org.quadrahq.Quadra`.

On NixOS, add the [flake input](#nix) and this import instead, then run `sudo nixos-rebuild boot` and restart the computer:

```Nix
imports = [ inputs.quadra.nixosModules.rosemary-kernel-module ];
```

### Nix:

Try it without installing:

```sh
nix run github:QuadraHQ/quadra
```

To compile Quadra from source instead, use `quadra-source` for the latest stable version or `quadra-git` for the latest git version:

```sh
nix run github:QuadraHQ/quadra#quadra-source
nix run github:QuadraHQ/quadra#quadra-git
```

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

To compile from source, replace `.quadra` at the end with `.quadra-source` or `.quadra-git`.

To get newer versions, update the input with `nix flake update quadra`.

### GUIX:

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

## Studio MCP server

To let AI tools work in your open Studio:

1. Open Studio from Quadra and sign in. In Assistant, choose **… > Manage MCP Servers** and turn on **Enable Studio as MCP server**.
2. In Quadra, open **Settings > Studio > MCP server**, copy the configuration into your MCP client and restart it.

For Claude Code, run this instead of copying the configuration:

```
claude mcp add Roblox_Studio -- quadra --studio-mcp
```

With the Flatpak, replace `quadra` with `flatpak run org.quadrahq.Quadra`.

## Build instructions

### Prerequisites:

- Git
- Rust 1.88+
- GTK4 and libadwaita

### Fetch source:

```
git clone https://github.com/QuadraHQ/quadra && cd quadra
```

### Build directly from source:

```
cargo build
```

### Build Flatpak:

Requirements:
- flatpak-builder

```
cd build/flatpak && flatpak-builder --force-clean --user --install-deps-from=flathub --repo=repo --install build-dir org.quadrahq.Quadra.yml
```

### Build AppImage:

```
./build/appimage/build.sh
```

The AppImage is written to `build/appimage/Quadra-<arch>.AppImage`, where `<arch>` is `x86_64` or `aarch64`.


## In-game overlay

Quadra includes the GTK 4 in-game overlay in the main Quadra app. It is off by default. Open **Settings → Overlay** and turn on **Start with Roblox**. Quadra shows the overlay when a Roblox Player session starts and hides it when Roblox exits.

The overlay has Servers, Badges, Games, History, Notes and Settings panels. It also has a dock, pinning and saved panel positions. It reads the current Quadra prefix, so it uses the existing Roblox session and does not add another login.

On Wayland, the overlay uses `gtk4-layer-shell` to stay above Roblox. GNOME does not support layer-shell, so the overlay opens as a normal window there. Other desktops also get a normal window. KWin users can install and enable the optional shortcut script from **Settings → Overlay**. Change the toggle key in **System Settings → Shortcuts → KWin**.

Overlay settings are in `~/.config/quadra/overlay.toml`. Notes are in `~/.config/quadra/overlay-notes.txt`. To preview the overlay with sample data from the Quadra binary:

```
cargo build
./target/debug/quadra --overlay-preview
```

## Relevant directories

- `~/.local/share/quadra`: Where Quadra stores its data

## License

MIT.
