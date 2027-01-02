#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(realpath "$0")")"

tools="$PWD/tools"
appdir="$PWD/AppDir"
gtk_hook="$appdir/apprun-hooks/linuxdeploy-plugin-gtk.sh"
web_window="$appdir/usr/lib/quadra-web-window"
media_plugins=(
    app audioconvert audiofx audiomixer audioparsers audioresample autodetect
    coreelements id3demux isomp4 matroska mpg123 ogg opus playback pulseaudio
    typefindfunctions videoconvertscale volume vorbis vpx wavparse
)

download_tool() {
    local name="$1" url="$2"
    if [ ! -x "$tools/$name" ]; then
        curl -fsSL -o "$tools/$name" "$url"
        chmod +x "$tools/$name"
    fi
}

bundle_web_window() {
    local libraries webkit plugin
    libraries=$(pkg-config --variable=libdir webkitgtk-6.0)
    webkit=$libraries/webkitgtk-6.0

    install -Dm755 -t "$web_window" \
        ../../target/release/quadra-web-window \
        "$webkit"/WebKit{Web,Network,GPU}Process \
        /usr/bin/bwrap /usr/bin/xdg-dbus-proxy
    install -Dm644 -t "$web_window" \
        "$libraries/libwebkitgtk-6.0.so.4" "$libraries/libjavascriptcoregtk-6.0.so.1"
    install -Dm644 -t "$web_window/injected-bundle" \
        "$webkit/injected-bundle/libwebkitgtkinjectedbundle.so"
    install -Dm644 -t "$web_window/gio-modules" "$libraries/gio/modules/libgiognutls.so"
    for plugin in "${media_plugins[@]}"; do
        install -Dm644 -t "$web_window/gstreamer-1.0" "$libraries/gstreamer-1.0/libgst$plugin.so"
    done

    find "$web_window" -maxdepth 1 -type f \
        -exec patchelf --set-rpath '$ORIGIN:$ORIGIN/..' {} \;
    find "$web_window" -mindepth 2 -type f \
        -exec patchelf --set-rpath '$ORIGIN:$ORIGIN/..:$ORIGIN/../..' {} \;

    mkdir -p "$appdir/usr/bin"
    ln -s ../lib/quadra-web-window/quadra-web-window "$appdir/usr/bin/quadra-web-window"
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
export LINUXDEPLOY_EXCLUDED_LIBRARIES='libwebkitgtk-6.0.so*;libjavascriptcoregtk-6.0.so*'

icon_files=()
for icon in ../../data/icons/hicolor/*/apps/org.quadrahq.Quadra.png; do
    icon_files+=(--icon-file "$icon")
done

rm -rf "$appdir"
bundle_web_window
"$linuxdeploy" \
    --appdir "$appdir" \
    --executable ../../target/release/quadra \
    --desktop-file ../../data/org.quadrahq.Quadra.desktop \
    "${icon_files[@]}" \
    --plugin gtk

sed -i '/^export GTK_THEME=/d; /^export GDK_BACKEND=/d' "$gtk_hook"

bundled_icons="$appdir/usr/share/icons/Adwaita"
mkdir -p "$bundled_icons"
cp -r /usr/share/icons/Adwaita/{index.theme,scalable,symbolic} "$bundled_icons/"
gtk4-update-icon-cache --force --quiet "$bundled_icons"

"$linuxdeploy" --appdir "$appdir" --output appimage
