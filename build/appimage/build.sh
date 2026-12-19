#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(realpath "$0")")"

tools="$PWD/tools"
appdir="$PWD/AppDir"
gtk_hook="$appdir/apprun-hooks/linuxdeploy-plugin-gtk.sh"

download_tool() {
    local name="$1" url="$2"
    if [ ! -x "$tools/$name" ]; then
        curl -fsSL -o "$tools/$name" "$url"
        chmod +x "$tools/$name"
    fi
}

arch=$(uname -m)
linuxdeploy=linuxdeploy-$arch.AppImage

mkdir -p "$tools"
download_tool "$linuxdeploy" \
    "https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/$linuxdeploy"
download_tool linuxdeploy-plugin-gtk.sh \
    https://raw.githubusercontent.com/linuxdeploy/linuxdeploy-plugin-gtk/master/linuxdeploy-plugin-gtk.sh

cargo build --release --workspace --manifest-path ../../Cargo.toml

export PATH="$tools:$PATH"
export DEPLOY_GTK_VERSION=4

icon_files=()
for icon in ../../data/icons/hicolor/*/apps/org.quadrahq.Quadra.png; do
    icon_files+=(--icon-file "$icon")
done

rm -rf "$appdir"
"$linuxdeploy" \
    --appdir "$appdir" \
    --executable ../../target/release/quadra \
    --executable ../../target/release/quadra-overlay \
    --desktop-file ../../data/org.quadrahq.Quadra.desktop \
    "${icon_files[@]}" \
    --plugin gtk

sed -i '/^export GTK_THEME=/d; /^export GDK_BACKEND=/d' "$gtk_hook"

bundled_icons="$appdir/usr/share/icons/Adwaita"
mkdir -p "$bundled_icons"
cp -r /usr/share/icons/Adwaita/{index.theme,scalable,symbolic} "$bundled_icons/"
gtk4-update-icon-cache --force --quiet "$bundled_icons"

"$linuxdeploy" --appdir "$appdir" --output appimage
