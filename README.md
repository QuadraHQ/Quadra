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
- `--kernel-module`: install only Rosemary's kernel module, for [ARM64](#arm64) computers
- `--version TAG`: install a specific release, such as `v0.50.0-alpha.3`
- `--uninstall`: remove Quadra but keep its data and your Roblox sign-in; add `--purge` to delete those too

The installer checks every download against the release's `SHA256SUMS` before installing it.

### ARM64

Quadra runs on aarch64 Linux too. Without help, Rosemary emulates Roblox's Intel build there, which is slow.
With Rosemary's kernel module loaded, Quadra installs Roblox's arm64 build and runs it natively instead.

On NixOS, follow [the NixOS steps](#nixos) instead. On other distributions:

1. Install DKMS, make, a C compiler and the headers of the kernel you're running:
   - Debian and Ubuntu: `sudo apt install dkms make gcc linux-headers-$(uname -r)`
   - Fedora: `sudo dnf install dkms make gcc kernel-devel-$(uname -r)`
   - Others: the headers package is usually named after your kernel package, such as `linux-aarch64-headers`
2. Build and load it. This asks for your password:

   ```sh
   curl -fsSL https://quadrahq.org/install.sh | bash -s -- --kernel-module
   ```

3. Restart Quadra. It downloads the arm64 build the next time you install or play Roblox.

The module loads at every start, and DKMS rebuilds it when your kernel updates. To remove it, run the same command with
`--uninstall --kernel-module`. To build it by hand, follow
[Rosemary's instructions](https://github.com/QuadraHQ/rosemary-fork/blob/quadra-vr/docs/installing.md#native-arm64-on-aarch64-linux).

If Secure Boot refuses the module, enroll the key DKMS signs with, usually by running
`sudo mokutil --import /var/lib/dkms/mok.pub`, then restart and run the command again. Kernels that enter through an exception trampoline (KPTI, or some BHB mitigations) clear the
register the module sets, so on those Roblox stays emulated.

The Flatpak can't see `/dev/rosemary` until you allow it. Run this, then restart Quadra:

```sh
flatpak override --user --device=all org.quadrahq.Quadra
```

#### NixOS

NixOS has no DKMS package and loads kernel modules only from its own configuration. Quadra's flake has a NixOS module
that adds this one, built for your kernel:

1. Add the [flake input](#build-instructions), then import the module on your aarch64 machine:

   ```Nix
   {
     imports = [ inputs.quadra.nixosModules.rosemary-kernel-module ];
   }
   ```

2. Run `sudo nixos-rebuild boot`, then restart the computer. NixOS only loads new kernel modules after a restart.

To remove it, delete the import and do step 2 again.

## Build instructions

**Prerequisites:**

- Git
- Rust 1.88+
- GTK4, `gtk4-layer-shell` and libadwaita
- clang for VR support (optional; without it Quadra builds without VR)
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

This downloads the pre-built latest release. To compile Quadra from source instead, use `quadra-source` for the same release or `quadra-git` for the latest git version:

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
- `~/.cache/quadra/downloads`: Downloaded files, such as Rosemary and Roblox packages
- `~/.cache/quadra/vr`: The VR library Rosemary loads into Roblox
- `~/.local/share/butter/runners` and `~/.var/app/io.github.microlift.butter/data/butter/runners`: Butter runner directories that Quadra also detects runners from

## License

MIT.
