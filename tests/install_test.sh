set -u
script=${1:-$(dirname "$0")/../install.sh}
srv=$(mktemp -d); home=$(mktemp -d); fakebin=$(mktemp -d)
pass=0; failed=0
check() { if [ "$2" = ok ]; then pass=$((pass+1)); echo "  PASS  $1"; else failed=$((failed+1)); echo "  FAIL  $1  ($2)"; fi; }
tag=v9.9.9; name=Quadra-$tag-$(uname -m).AppImage
mkdir -p "$srv/repos/Q/r" "$srv/Q/r/releases/download/$tag"
printf '[{"tag_name": "%s", "prerelease": true}, {"tag_name": "v1.0.0"}]' "$tag" > "$srv/repos/Q/r/releases"
printf 'fake appimage bytes' > "$srv/Q/r/releases/download/$tag/$name"
sum=$(sha256sum "$srv/Q/r/releases/download/$tag/$name" | cut -d' ' -f1)
printf '%s  %s\n' "$sum" "$name" > "$srv/Q/r/releases/download/$tag/SHA256SUMS"
port=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
(cd "$srv" && python3 -u -m http.server "$port" --bind 127.0.0.1 >"$srv.log" 2>&1 & echo $! > "$srv.pid")
for _ in 1 2 3 4 5 6 7 8 9 10; do curl -fs -o /dev/null "http://127.0.0.1:$port/" && break; sleep 0.5; done
run() { env HOME="$home" QUADRA_REPOSITORY=Q/r QUADRA_API_URL=http://127.0.0.1:$port QUADRA_DOWNLOAD_URL=http://127.0.0.1:$port "$@" 2>&1; }
installed="$home/.local/bin/Quadra.AppImage"

out=$(run bash "$script"); [ -x "$installed" ] && [ "$(cat $installed)" = "fake appimage bytes" ] && echo "$out" | grep -q "v9.9.9" && check "installs the first (newest) release listed, executable" ok || check "installs newest" "$out"
out=$(run bash "$script"); [ -x "$installed" ] && check "running again updates in place" ok || check "rerun" "$out"

printf 'ORIGINAL' > "$installed"; echo "0000000000000000000000000000000000000000000000000000000000000000  $name" > "$srv/Q/r/releases/download/$tag/SHA256SUMS"
out=$(run bash "$script"); rc=$?; [ $rc -ne 0 ] && echo "$out" | grep -q "does not match its checksum" && [ "$(cat $installed)" = ORIGINAL ] && ! ls "$home/.local/bin" | grep -q "Quadra.AppImage\." && check "bad checksum: refuses, keeps the old file, leaves no temp file" ok || check "bad checksum" "rc=$rc $out"

rm "$srv/Q/r/releases/download/$tag/SHA256SUMS"
out=$(run bash "$script"); [ $? -ne 0 ] && echo "$out" | grep -q "no SHA256SUMS" && check "missing SHA256SUMS: refuses" ok || check "missing sums" "$out"
printf '%s  other-file\n' "$sum" > "$srv/Q/r/releases/download/$tag/SHA256SUMS"
out=$(run bash "$script"); [ $? -ne 0 ] && echo "$out" | grep -q "do not list" && check "checksums that do not list the asset: refuses" ok || check "unlisted" "$out"
printf '%s  %s\n' "$sum" "$name" > "$srv/Q/r/releases/download/$tag/SHA256SUMS"

printf '[]' > "$srv/repos/Q/r/releases"
out=$(run bash "$script"); [ $? -ne 0 ] && echo "$out" | grep -q "no Quadra release" && check "no releases: clear error" ok || check "no releases" "$out"
printf '[{"tag_name": "%s"}]' "$tag" > "$srv/repos/Q/r/releases"
out=$(run env QUADRA_API_URL=http://127.0.0.1:1 bash "$script"); [ $? -ne 0 ] && echo "$out" | grep -q "could not look up" && check "unreachable API: clear error" ok || check "api down" "$out"

out=$(run bash "$script" --version 'v1; rm -rf /'); [ $? -ne 0 ] && echo "$out" | grep -q "not a release tag" && check "malicious --version is rejected before any network use" ok || check "bad tag" "$out"
out=$(run bash "$script" --version); [ $? -ne 0 ] && echo "$out" | grep -q "needs a release tag" && check "--version without a value" ok || check "version arg" "$out"
out=$(run bash "$script" --bogus); [ $? -ne 0 ] && echo "$out" | grep -q "unknown option" && check "unknown option" ok || check "unknown opt" "$out"
out=$(run bash "$script" --version v9.9.9); [ -x "$installed" ] && check "--version pins a release" ok || check "pin" "$out"

for arch in x86_64 aarch64; do
    other=$srv/Q/r/releases/download/$tag/Quadra-$tag-$arch.AppImage
    printf '%s appimage bytes' "$arch" > "$other"
    printf '%s  %s\n' "$(sha256sum "$other" | cut -d' ' -f1)" "Quadra-$tag-$arch.AppImage"
done > "$srv/Q/r/releases/download/$tag/SHA256SUMS"
printf '#!/bin/sh\necho aarch64\n' > "$fakebin/uname"; chmod +x "$fakebin/uname"
out=$(run env PATH="$fakebin:$PATH" bash "$script"); [ "$(cat "$installed")" = "aarch64 appimage bytes" ] && check "aarch64: installs the aarch64 build" ok || check "aarch64" "$out"
printf '#!/bin/sh\necho riscv64\n' > "$fakebin/uname"
out=$(run env PATH="$fakebin:$PATH" bash "$script"); [ $? -ne 0 ] && echo "$out" | grep -q "only has x86_64 and aarch64" && check "unsupported architecture: refuses" ok || check "arch" "$out"

for t in git cc pkg-config; do printf '#!/bin/sh\n[ "$1" = "--atleast-version=4.18" ] && exit 1; [ "${1#--atleast}" != "$1" ] && exit 1; exit 0\n' > "$fakebin/$t"; chmod +x "$fakebin/$t"; done
printf '#!/bin/sh\necho "cargo 1.70.0 (x 2024-01-01)"\n' > "$fakebin/cargo"; chmod +x "$fakebin/cargo"; rm "$fakebin/uname"
out=$(run env PATH="$fakebin:$PATH" bash "$script" --native); [ $? -ne 0 ] && echo "$out" | grep -q "GTK 4.18" && echo "$out" | grep -q "libadwaita" && echo "$out" | grep -q "Rust 1.85" && check "--native lists every missing requirement and builds nothing" ok || check "native" "$out"

mkdir -p "$home/.local/share/quadra/prefix" "$home/.config/quadra" "$home/.local/share/applications"
echo x > "$home/.local/share/quadra/prefix/cookie"; echo x > "$home/.config/quadra/config.toml"
printf '[Desktop Entry]\nExec="%s" %%u\n' "$installed" > "$home/.local/share/applications/org.quadrahq.Quadra.RobloxLinks.desktop"
printf '[Desktop Entry]\nExec=firefox\n' > "$home/.local/share/applications/org.quadrahq.Quadra.Other.desktop"
run bash "$script" >/dev/null
out=$(run bash "$script" --uninstall); [ ! -e "$installed" ] && [ -f "$home/.local/share/quadra/prefix/cookie" ] && [ ! -e "$home/.local/share/applications/org.quadrahq.Quadra.desktop" ] && [ ! -e "$home/.local/share/applications/org.quadrahq.Quadra.RobloxLinks.desktop" ] && [ -f "$home/.local/share/applications/org.quadrahq.Quadra.Other.desktop" ] && echo "$out" | grep -q "Kept" && check "--uninstall removes the app and its shortcuts, keeps data and unrelated entries" ok || check "uninstall" "$out | $(ls $home/.local/share/applications)"
out=$(run bash "$script" --uninstall --purge); [ ! -e "$home/.local/share/quadra" ] && [ ! -e "$home/.config/quadra" ] && check "--uninstall --purge deletes data and sign-in" ok || check "purge" "$out"
out=$(run bash "$script" --uninstall); [ $? -eq 0 ] && check "uninstalling when nothing is installed is not an error" ok || check "noop uninstall" "$out"

out=$(cat "$script" | run bash -s -- --help); echo "$out" | grep -q "Quadra installer" && check "works when piped into bash (curl | bash)" ok || check "pipe" "$out"
mkdir -p "$home/.local/share/QuadraHQ/launcher"; touch "$home/.local/share/QuadraHQ/launcher/quadrahq-launcher"
out=$(run bash "$script"); echo "$out" | grep -q "old Quadra is still installed" && check "mentions an old Quadra when one is installed" ok || check "old mention" "$out"

tarball=Quadra-$tag-$(uname -m).tar.gz; unpacked=$srv/Quadra-$(uname -m)
mkdir -p "$unpacked/bin" "$unpacked/share/icons/hicolor/256x256/apps"; touch "$unpacked/share/icons/hicolor/256x256/apps/org.quadrahq.Quadra.png"
printf 'fake quadra' > "$unpacked/bin/quadra"; printf 'fake web window' > "$unpacked/bin/quadra-web-window"
pack() { tar -C "$srv" -czf "$srv/Q/r/releases/download/$tag/$tarball" "${unpacked##*/}"; (cd "$srv/Q/r/releases/download/$tag" && sha256sum Quadra-* > SHA256SUMS); }
web_window="$home/.local/bin/quadra-web-window"
pack; out=$(run bash "$script" --tarball); [ "$(cat "$home/.local/bin/quadra")" = "fake quadra" ] && [ "$(cat "$web_window")" = "fake web window" ] && [ -x "$web_window" ] && check "--tarball installs the web window beside Quadra" ok || check "tarball" "$out"
printf '#!/bin/sh\ncase "$1" in *web-window) echo "libwebkitgtk-6.0.so.4 => not found";; esac\n' > "$fakebin/ldd"; chmod +x "$fakebin/ldd"
out=$(run env PATH="$fakebin:$PATH" bash "$script" --tarball); echo "$out" | grep -q "Install WebKitGTK 6.0" && ! echo "$out" | grep -q "won't start" && check "--tarball without WebKitGTK: says what needs it" ok || check "tarball webkit" "$out"
rm "$unpacked/bin/quadra-web-window"; pack; out=$(run bash "$script" --tarball); [ ! -e "$web_window" ] && [ -x "$home/.local/bin/quadra" ] && check "--tarball of a release without the web window leaves no old one behind" ok || check "old tarball" "$out"
printf 'fake web window' > "$unpacked/bin/quadra-web-window"; pack; run bash "$script" --tarball >/dev/null
out=$(run bash "$script" --uninstall); [ ! -e "$web_window" ] && [ ! -e "$home/.local/bin/quadra" ] && check "--uninstall removes the web window too" ok || check "tarball uninstall" "$out"

modulebin=$(mktemp -d); calls=$modulebin/calls; mkdir -p "$srv/module" "$modulebin/headers"
printf '#!/bin/sh\n[ "$1" = -m ] && echo "${FAKE_ARCH:-aarch64}" || echo 6.0-test\n' > "$modulebin/uname"
printf '#!/bin/sh\necho 1000\n' > "$modulebin/id"
printf '#!/bin/sh\nshift; echo "$*" >> "%s"; [ "$1" != tee ] || cat > /dev/null\n' "$calls" > "$modulebin/sudo"
printf '#!/bin/sh\n[ -z "$FAKE_DKMS_STATUS" ] || echo "$FAKE_DKMS_STATUS"\n' > "$modulebin/dkms"
for t in make cc flatpak; do printf '#!/bin/sh\nexit 0\n' > "$modulebin/$t"; done
chmod +x "$modulebin"/*; printf 'module source' > "$srv/module/rosemary.c"; echo 'Mitigation: PTI' > "$modulebin/pti"
module() { : > "$calls"; run env PATH="$modulebin:$PATH" QUADRA_KERNEL_MODULE_URL=http://127.0.0.1:$port/module QUADRA_KERNEL_MODULE_CHECKSUMS="$(cd "$srv/module" && sha256sum rosemary.c)" QUADRA_KERNEL_HEADERS="$modulebin/headers" QUADRA_MELTDOWN_STATUS=/dev/null QUADRA_NIXOS_MARKER=/nonexistent "$@"; }

out=$(module bash "$script" --kernel-module); [ $? -eq 0 ] && grep -q "^dkms install rosemary/1" "$calls" && grep -q "^modprobe rosemary" "$calls" && grep -q "^tee /etc/modules-load.d/rosemary.conf" "$calls" && ! grep -q "^dkms remove" "$calls" && echo "$out" | grep -q -- "--device=all" && check "--kernel-module builds, loads and autoloads the module, mentions the Flatpak" ok || check "kernel module" "$out | $(cat "$calls")"
out=$(module env FAKE_DKMS_STATUS=rosemary/1 bash "$script" --kernel-module); grep -m1 "^dkms" "$calls" | grep -q "^dkms remove rosemary/1 --all" && grep -q "^dkms install" "$calls" && check "--kernel-module again replaces the installed module" ok || check "kernel module rerun" "$out | $(cat "$calls")"
out=$(module env QUADRA_KERNEL_MODULE_CHECKSUMS="$(printf '%064d  rosemary.c' 0)" bash "$script" --kernel-module); [ $? -ne 0 ] && echo "$out" | grep -q "does not match its checksums" && [ ! -s "$calls" ] && check "--kernel-module with a bad checksum: does nothing as root" ok || check "kernel module checksum" "$out | $(cat "$calls")"
out=$(module env QUADRA_MELTDOWN_STATUS="$modulebin/pti" bash "$script" --kernel-module); [ $? -ne 0 ] && echo "$out" | grep -q "uses KPTI" && [ ! -s "$calls" ] && check "--kernel-module on a KPTI kernel: refuses" ok || check "kernel module KPTI" "$out"
out=$(module env QUADRA_KERNEL_HEADERS=/nonexistent bash "$script" --kernel-module); [ $? -ne 0 ] && echo "$out" | grep -q "headers of kernel 6.0-test" && [ ! -s "$calls" ] && check "--kernel-module without kernel headers: says so" ok || check "kernel module headers" "$out"
out=$(module env QUADRA_NIXOS_MARKER="$modulebin" bash "$script" --kernel-module); [ $? -ne 0 ] && echo "$out" | grep -q "NixOS installs kernel modules from its configuration" && [ ! -s "$calls" ] && check "--kernel-module on NixOS: points to the guide" ok || check "kernel module NixOS" "$out"
out=$(module env FAKE_ARCH=x86_64 bash "$script" --kernel-module); [ $? -ne 0 ] && echo "$out" | grep -q "only for aarch64" && [ ! -s "$calls" ] && check "--kernel-module on x86_64: refuses" ok || check "kernel module arch" "$out"
flake=$(dirname "$script")/flake.nix; module_release=$(sed -n 's|.*rosemary-fork/\(v[^/"]*\).*|\1|p' "$flake"); [ -n "$module_release" ] && grep -q "rosemary-fork/$module_release/kernel/linux" "$script" && check "the installer and the flake use the same kernel module release" ok || check "kernel module release" "$module_release"
run bash "$script" >/dev/null
out=$(module env FAKE_DKMS_STATUS=rosemary/1 bash "$script" --uninstall --kernel-module); grep -q "^dkms remove rosemary/1 --all" "$calls" && grep -q "^rm -rf -- /usr/src/rosemary-1 /etc/modules-load.d/rosemary.conf" "$calls" && [ -e "$installed" ] && check "--uninstall --kernel-module removes only the module" ok || check "kernel module uninstall" "$out | $(cat "$calls")"

kill "$(cat "$srv.pid")" 2>/dev/null
echo; echo "passed=$pass failed=$failed"
