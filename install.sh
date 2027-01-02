#!/usr/bin/env bash
set -euo pipefail

REPOSITORY=${QUADRA_REPOSITORY:-QuadraHQ/quadra}
API_URL=${QUADRA_API_URL:-https://api.github.com}
DOWNLOAD_URL=${QUADRA_DOWNLOAD_URL:-https://github.com}
FLATHUB_REPOSITORY=https://dl.flathub.org/repo/flathub.flatpakrepo
FLATPAK_ID=org.quadrahq.Quadra
DESKTOP_FILE_NAME=org.quadrahq.Quadra.desktop

KERNEL_MODULE_URL=${QUADRA_KERNEL_MODULE_URL:-https://raw.githubusercontent.com/QuadraHQ/rosemary-fork/v0.6.1-quadra.4/kernel/linux}
KERNEL_MODULE_CHECKSUMS=${QUADRA_KERNEL_MODULE_CHECKSUMS:-"edaef632cbb643e4e7a221717a6c441a4c1a7c918e6e4d56debc3d8739b233f6  LICENSE
22778cb8b4f38182ea9dc4c7665bd1ec66b58215c13e7d0afb48b7aa8d4366db  Makefile
262b4f0cf2d3e58532e7e10e7bfcdf12180b7cebbcaea2bed632784c2c0cb576  dkms.conf
5e119bbdba8c86c5276523df292306a7afa21bedda8a5f31a7ec133d6d563370  rosemary.c
b863136c0d8c92ed68f2cf496efd1430404eca58b9fcba31813ba21db2839773  rosemary.h"}
KERNEL_MODULE=rosemary/1
KERNEL_MODULE_SOURCE=/usr/src/rosemary-1
KERNEL_MODULE_AUTOLOAD=/etc/modules-load.d/rosemary.conf
KERNEL_HEADERS=${QUADRA_KERNEL_HEADERS:-/lib/modules/$(uname -r)/build}
MELTDOWN_STATUS=${QUADRA_MELTDOWN_STATUS:-/sys/devices/system/cpu/vulnerabilities/meltdown}
NIXOS_MARKER=${QUADRA_NIXOS_MARKER:-/etc/NIXOS}

BIN_HOME=${XDG_BIN_HOME:-$HOME/.local/bin}
DATA_HOME=${XDG_DATA_HOME:-$HOME/.local/share}
CONFIG_HOME=${XDG_CONFIG_HOME:-$HOME/.config}
CACHE_HOME=${XDG_CACHE_HOME:-$HOME/.cache}
APPIMAGE_PATH=$BIN_HOME/Quadra.AppImage
NATIVE_PATH=$BIN_HOME/quadra
WEB_WINDOW_PATH=$BIN_HOME/quadra-web-window
SOURCE_DIRECTORY=$DATA_HOME/quadra/source

MINIMUM_GTK=4.18
MINIMUM_LIBADWAITA=1.7
MINIMUM_RUST_MINOR=85

mode=appimage
action=install
kernel_module=0
purge=0
tag=
temporary_path=
temporary_files=()

usage() {
    cat <<'USAGE'
Quadra installer

  curl -fsSL https://quadrahq.org/install.sh | bash
  curl -fsSL https://quadrahq.org/install.sh | bash -s -- [options]

Installs the newest Quadra as an AppImage in ~/.local/bin and adds it to the
app menu. Run it again to update.

Options:
  --flatpak        install the Flatpak bundle instead (needs flatpak)
  --tarball        install the prebuilt binary instead (needs GTK 4.18 and
                   libadwaita 1.7 on this computer)
  --native         build Quadra on this computer instead (needs git, Rust 1.85,
                   a C compiler, GTK 4.18 and libadwaita 1.7 with headers)
  --version TAG    install that release, for example v0.50.0-alpha.3
  --kernel-module  install only Rosemary's kernel module, which runs Roblox's
                   arm64 build without emulation (aarch64 only; needs sudo,
                   dkms, make, a C compiler and your kernel's headers)
  --uninstall      remove Quadra but keep its data and your Roblox sign-in
                   with --kernel-module, remove only the kernel module
  --purge          with --uninstall, also delete Quadra's data and sign-in
  -h, --help       show this help
USAGE
}

say() { printf '  %s\n' "$*"; }
fail() { printf 'error: %s\n' "$*" >&2; exit 1; }

cleanup() {
    local file
    for file in "${temporary_files[@]+"${temporary_files[@]}"}"; do
        rm -rf -- "$file"
    done
}

need() {
    command -v "$1" >/dev/null 2>&1 || fail "$1 is needed. $2"
}

make_temporary() {
    temporary_path=$(mktemp "$@") || fail "could not create a temporary file"
    temporary_files+=("$temporary_path")
}

check_machine() {
    ARCH=$(uname -m)
    case $ARCH in
        x86_64 | aarch64) ;;
        *) fail "Quadra only has x86_64 and aarch64 builds, and this is $ARCH." ;;
    esac
    need curl "Install it with your package manager and run this again."
}

latest_tag() {
    local listing found
    listing=$(curl -fsSL -H 'Accept: application/vnd.github+json' \
        "$API_URL/repos/$REPOSITORY/releases?per_page=10") \
        || fail "could not look up Quadra's releases. Check your connection."
    found=$(printf '%s\n' "$listing" \
        | grep -o '"tag_name"[[:space:]]*:[[:space:]]*"[^"]*"' | head -n 1 \
        | sed 's/.*:[[:space:]]*"\(.*\)"/\1/')
    [ -n "$found" ] || fail "no Quadra release was found."
    printf '%s\n' "$found"
}

check_tag() {
    printf '%s\n' "$1" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.-]+)?$' \
        || fail "'$1' is not a release tag like v0.50.0-alpha.3."
}

release_url() {
    printf '%s/%s/releases/download/%s' "$DOWNLOAD_URL" "$REPOSITORY" "$tag"
}

download_verified() {
    local name=$1 destination=$2 checksums expected actual partial
    checksums=$(curl -fsSL "$(release_url)/SHA256SUMS") \
        || fail "$tag has no SHA256SUMS, so Quadra will not install it."
    expected=$(printf '%s\n' "$checksums" | awk -v name="$name" \
        '{ file = $2; sub(/^\*/, "", file) } file == name { print $1; exit }')
    [ -n "$expected" ] || fail "the checksums of $tag do not list $name."

    make_temporary "$destination.XXXXXX"
    partial=$temporary_path
    curl -fL --progress-bar -o "$partial" "$(release_url)/$name" \
        || fail "could not download $name."
    actual=$(sha256sum "$partial" | cut -d' ' -f1)
    [ "$actual" = "$expected" ] || fail "$name does not match its checksum, so it was not installed."
    chmod 755 "$partial"
    mv -f -- "$partial" "$destination"
}

quote_for_exec() {
    printf '"%s"' "$(printf '%s' "$1" | sed 's/\\/\\\\\\\\/g; s/"/\\"/g; s/`/\\`/g; s/\$/\\$/g')"
}

write_menu_entry() {
    local executable=$1 icon=$DATA_HOME/quadra/icons/org.quadrahq.Quadra.png
    mkdir -p "$DATA_HOME/applications"
    cat > "$DATA_HOME/applications/$DESKTOP_FILE_NAME" <<ENTRY
[Desktop Entry]
Type=Application
Name=Quadra
Comment=Play Roblox on Linux
Exec=$(quote_for_exec "$executable")
Icon=$([ -f "$icon" ] && printf '%s' "$icon" || printf '%s' org.quadrahq.Quadra)
Terminal=false
Categories=Game;
StartupNotify=true
ENTRY
}

extract_icon() {
    local work source
    make_temporary -d
    work=$temporary_path
    (cd "$work" && "$APPIMAGE_PATH" --appimage-extract 'usr/share/icons/hicolor/256x256/apps/org.quadrahq.Quadra.png' \
        >/dev/null 2>&1) || return 0
    source=$(find "$work" -name 'org.quadrahq.Quadra.png' -print -quit 2>/dev/null)
    [ -n "$source" ] || return 0
    mkdir -p "$DATA_HOME/quadra/icons"
    install -m 644 -- "$source" "$DATA_HOME/quadra/icons/org.quadrahq.Quadra.png"
}

install_appimage() {
    mkdir -p "$BIN_HOME"
    say "Downloading Quadra $tag"
    download_verified "Quadra-$tag-$ARCH.AppImage" "$APPIMAGE_PATH"
    extract_icon
    write_menu_entry "$APPIMAGE_PATH"
    say "Installed $APPIMAGE_PATH"
    if ! command -v fusermount >/dev/null 2>&1 && ! command -v fusermount3 >/dev/null 2>&1; then
        say "AppImages need FUSE. Install fuse2 (libfuse2), or start Quadra with APPIMAGE_EXTRACT_AND_RUN=1."
    fi
}

install_flatpak() {
    need flatpak "Install it with your package manager and run this again."
    local bundle
    mkdir -p "$CACHE_HOME/quadra"
    bundle=$CACHE_HOME/quadra/Quadra-$tag-$ARCH.flatpak
    say "Downloading Quadra $tag"
    download_verified "Quadra-$tag-$ARCH.flatpak" "$bundle"
    flatpak remote-add --user --if-not-exists flathub "$FLATHUB_REPOSITORY" \
        || fail "could not add Flathub, which the Flatpak needs for its runtime."
    flatpak install --user --bundle -y --noninteractive "$bundle" \
        || fail "the Flatpak did not install."
    rm -f -- "$bundle"
    say "Installed the Flatpak. Start it from the app menu or with: flatpak run $FLATPAK_ID"
}

missing_libraries() {
    if [ -f "$1" ] && command -v ldd >/dev/null 2>&1; then
        ldd "$1" 2>/dev/null | awk '/not found/ { print $1 }'
    fi
}

install_tarball() {
    need tar "Install it with your package manager and run this again."
    local archive work unpacked missing
    mkdir -p "$CACHE_HOME/quadra" "$BIN_HOME" "$DATA_HOME/quadra/icons"
    archive=$CACHE_HOME/quadra/Quadra-$tag-$ARCH.tar.gz
    say "Downloading Quadra $tag"
    download_verified "Quadra-$tag-$ARCH.tar.gz" "$archive"

    make_temporary -d
    work=$temporary_path
    tar -xzf "$archive" -C "$work" || fail "could not unpack Quadra-$tag-$ARCH.tar.gz."
    unpacked=$work/Quadra-$ARCH
    [ -f "$unpacked/bin/quadra" ] || fail "Quadra-$tag-$ARCH.tar.gz has no Quadra in it."

    install -m 755 -- "$unpacked/bin/quadra" "$NATIVE_PATH"
    rm -f -- "$WEB_WINDOW_PATH"
    if [ -f "$unpacked/bin/quadra-web-window" ]; then
        install -m 755 -- "$unpacked/bin/quadra-web-window" "$WEB_WINDOW_PATH"
    fi
    install -m 644 -- "$unpacked/share/icons/hicolor/256x256/apps/org.quadrahq.Quadra.png" \
        "$DATA_HOME/quadra/icons/org.quadrahq.Quadra.png"
    rm -f -- "$archive"
    write_menu_entry "$NATIVE_PATH"
    say "Installed $NATIVE_PATH"

    missing=$(missing_libraries "$NATIVE_PATH")
    if [ -n "$missing" ]; then
        say "Quadra won't start until these libraries are installed:"
        printf '%s\n' "$missing" | sed 's/^/    - /'
        say "Install GTK $MINIMUM_GTK and libadwaita $MINIMUM_LIBADWAITA or newer, or use the AppImage."
    elif [ -n "$(missing_libraries "$WEB_WINDOW_PATH")" ]; then
        say "Install WebKitGTK 6.0 to sign in to Meta and to open Roblox's web pages in their own window."
    fi
}

native_problems() {
    local program cargo_minor
    for program in git cargo cc pkg-config; do
        command -v "$program" >/dev/null 2>&1 || printf '%s is not installed\n' "$program"
    done
    if command -v pkg-config >/dev/null 2>&1; then
        pkg-config --atleast-version="$MINIMUM_GTK" gtk4 2>/dev/null \
            || printf 'GTK %s or newer, with its headers, is needed\n' "$MINIMUM_GTK"
        pkg-config --atleast-version="$MINIMUM_LIBADWAITA" libadwaita-1 2>/dev/null \
            || printf 'libadwaita %s or newer, with its headers, is needed\n' "$MINIMUM_LIBADWAITA"
    fi
    if command -v cargo >/dev/null 2>&1; then
        cargo_minor=$(cargo --version 2>/dev/null | sed -n 's/^cargo 1\.\([0-9]*\)\..*/\1/p')
        [ "${cargo_minor:-0}" -ge "$MINIMUM_RUST_MINOR" ] \
            || printf 'Rust 1.%s or newer is needed\n' "$MINIMUM_RUST_MINOR"
    fi
}

install_native() {
    local problems
    problems=$(native_problems)
    if [ -n "$problems" ]; then
        printf 'This computer cannot build Quadra yet:\n' >&2
        printf '%s\n' "$problems" | sed 's/^/  - /' >&2
        fail "install those, or use the AppImage."
    fi

    if [ -d "$SOURCE_DIRECTORY/.git" ]; then
        git -C "$SOURCE_DIRECTORY" fetch --depth 1 origin "refs/tags/$tag:refs/tags/$tag" \
            && git -C "$SOURCE_DIRECTORY" checkout -q "$tag" \
            || fail "could not fetch Quadra $tag."
    else
        mkdir -p "$(dirname "$SOURCE_DIRECTORY")"
        git clone --depth 1 --branch "$tag" "$DOWNLOAD_URL/$REPOSITORY.git" "$SOURCE_DIRECTORY" \
            || fail "could not download Quadra $tag."
    fi

    say "Building Quadra $tag. This takes a few minutes."
    (cd "$SOURCE_DIRECTORY" && cargo build --release --locked) || fail "the build failed."
    mkdir -p "$BIN_HOME"
    install -m 755 "$SOURCE_DIRECTORY/target/release/quadra" "$NATIVE_PATH"
    write_menu_entry "$NATIVE_PATH"
    say "Built and installed $NATIVE_PATH"
}

as_root() {
    if [ "$(id -u)" -eq 0 ]; then
        "$@"
    else
        sudo -- "$@"
    fi
}

kernel_module_problems() {
    local program
    for program in dkms make cc; do
        command -v "$program" >/dev/null 2>&1 || printf '%s is not installed\n' "$program"
    done
    [ -d "$KERNEL_HEADERS" ] || printf 'the headers of kernel %s are not installed\n' "$(uname -r)"
}

prepare_for_kernel_module() {
    PATH=$PATH:/usr/sbin:/sbin
    [ "$(uname -m)" = aarch64 ] || fail "Rosemary's kernel module is only for aarch64 computers."
    [ "$(id -u)" -eq 0 ] || need sudo "Install it, or run this as root."
}

forget_kernel_module() {
    if [ -n "$(dkms status "$KERNEL_MODULE" 2>/dev/null)" ]; then
        as_root dkms remove "$KERNEL_MODULE" --all || fail "DKMS could not remove the kernel module."
    fi
}

install_kernel_module() {
    local problems work file files=()
    prepare_for_kernel_module
    if [ -e "$NIXOS_MARKER" ]; then
        fail "NixOS installs kernel modules from its configuration. See https://github.com/$REPOSITORY#arm64"
    fi
    if grep -qs PTI "$MELTDOWN_STATUS"; then
        fail "this kernel uses KPTI, so Rosemary's kernel module cannot work on it."
    fi
    problems=$(kernel_module_problems)
    if [ -n "$problems" ]; then
        printf 'This computer cannot build the kernel module yet:\n' >&2
        printf '%s\n' "$problems" | sed 's/^/  - /' >&2
        fail "install those with your package manager and run this again."
    fi
    need curl "Install it with your package manager and run this again."
    need sha256sum "It comes with coreutils."

    say "Downloading Rosemary's kernel module"
    make_temporary -d
    work=$temporary_path
    while read -r _ file; do
        curl -fsSL -o "$work/$file" "$KERNEL_MODULE_URL/$file" || fail "could not download $file."
        files+=("$work/$file")
    done <<<"$KERNEL_MODULE_CHECKSUMS"
    (cd "$work" && sha256sum --check --quiet - <<<"$KERNEL_MODULE_CHECKSUMS" >/dev/null 2>&1) \
        || fail "the kernel module does not match its checksums, so it was not installed."

    say "Building and installing it with DKMS, which needs root"
    forget_kernel_module
    as_root install -d -m 755 "$KERNEL_MODULE_SOURCE"
    as_root install -m 644 -- "${files[@]}" "$KERNEL_MODULE_SOURCE"
    as_root dkms install "$KERNEL_MODULE" || fail "the kernel module did not build."
    as_root modprobe rosemary \
        || fail "the kernel module did not load. With Secure Boot on, enroll DKMS's key with mokutil and restart first."
    as_root tee "$KERNEL_MODULE_AUTOLOAD" >/dev/null <<<rosemary
    say "Installed the kernel module. It loads at every start, and DKMS rebuilds it for new kernels."

    if command -v flatpak >/dev/null 2>&1 && flatpak info "$FLATPAK_ID" >/dev/null 2>&1; then
        say "Let the Flatpak use it with: flatpak override --user --device=all $FLATPAK_ID"
    fi
    say "Restart Quadra to run Roblox without emulation."
}

uninstall_kernel_module() {
    prepare_for_kernel_module
    forget_kernel_module
    as_root rm -rf -- "$KERNEL_MODULE_SOURCE" "$KERNEL_MODULE_AUTOLOAD"
    if grep -qs '^rosemary ' /proc/modules; then
        as_root rmmod rosemary || say "The module is in use. It goes away when you restart."
    fi
    say "Removed Rosemary's kernel module"
}

shortcuts_running() {
    local executable=$1 file
    for file in "$DATA_HOME"/applications/org.quadrahq.Quadra*.desktop; do
        if [ -f "$file" ] && grep -q "^Exec=.*$executable" "$file"; then
            printf '%s\n' "$file"
        fi
    done
    return 0
}

uninstall() {
    local executable file
    for executable in "$APPIMAGE_PATH" "$NATIVE_PATH"; do
        shortcuts_running "$executable" | while IFS= read -r file; do rm -f -- "$file"; done
        if [ -e "$executable" ]; then
            rm -f -- "$executable"
            say "Removed $executable"
        fi
    done
    rm -f -- "$WEB_WINDOW_PATH"
    if command -v flatpak >/dev/null 2>&1 && flatpak info --user "$FLATPAK_ID" >/dev/null 2>&1; then
        if flatpak uninstall --user -y --noninteractive "$FLATPAK_ID"; then
            say "Removed the Flatpak"
        else
            say "Could not remove the Flatpak. Remove it with: flatpak uninstall $FLATPAK_ID"
        fi
    fi
    if [ "$purge" -eq 1 ]; then
        rm -rf -- "$DATA_HOME/quadra" "$CONFIG_HOME/quadra" "$CACHE_HOME/quadra"
        say "Deleted Quadra's data, settings and Roblox sign-in"
    else
        say "Kept $DATA_HOME/quadra (your Roblox sign-in). Add --purge to delete it."
    fi
}

mention_old_quadra() {
    if [ -f "$DATA_HOME/QuadraHQ/launcher/quadrahq-launcher" ]; then
        say "The old Quadra is still installed. Once the new one works, you can delete it to free space: rm -rf $DATA_HOME/QuadraHQ"
    fi
}

mention_path() {
    case ":$PATH:" in
        *":$BIN_HOME:"*) ;;
        *) say "Add $BIN_HOME to your PATH to start it from a terminal." ;;
    esac
}

parse_arguments() {
    while [ $# -gt 0 ]; do
        case $1 in
            --flatpak) mode=flatpak ;;
            --tarball) mode=tarball ;;
            --native) mode=native ;;
            --kernel-module) kernel_module=1 ;;
            --uninstall) action=uninstall ;;
            --purge) purge=1 ;;
            --version)
                [ $# -ge 2 ] || fail "--version needs a release tag."
                tag=$2
                shift
                ;;
            -h | --help)
                usage
                exit 0
                ;;
            *) fail "unknown option $1. See --help." ;;
        esac
        shift
    done
}

main() {
    trap cleanup EXIT
    parse_arguments "$@"

    if [ "$kernel_module" -eq 1 ]; then
        "${action}_kernel_module"
        exit 0
    fi

    if [ "$action" = uninstall ]; then
        uninstall
        exit 0
    fi

    check_machine
    need sha256sum "It comes with coreutils."
    if [ -z "$tag" ]; then
        tag=$(latest_tag)
    fi
    check_tag "$tag"

    case $mode in
        appimage) install_appimage ;;
        flatpak) install_flatpak ;;
        tarball) install_tarball ;;
        native) install_native ;;
    esac
    mention_old_quadra
    mention_path
    say "Open Quadra from your app menu."
}

main "$@"
exit
