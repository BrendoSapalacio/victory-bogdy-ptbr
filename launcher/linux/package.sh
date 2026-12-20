#!/usr/bin/env bash
# Packs the Linux launcher build (experimental) into one tar.gz: the program, its icon, a desktop
# entry template and install.sh. Run after `npm run build` in launcher/ (see launcher/linux/README.md).
#   bash launcher/linux/package.sh [PROGRAM] [OUTPUT_FOLDER]
set -euo pipefail
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
tauri=$here/../src-tauri
program=${1:-$tauri/target/release/victory-bogdy-launcher}
out=${2:-$tauri/target/linux-package}
[[ -f $program ]] || { echo "No program at $program: build the launcher first." >&2; exit 1; }
[[ -f $tauri/icons/icon.png ]] || { echo "No icons/icon.png: the build makes it from branding/logo-ico.json." >&2; exit 1; }
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "$tauri/Cargo.toml" | head -n 1)
[[ -n $version ]] || { echo 'No version in Cargo.toml.' >&2; exit 1; }
name=VIctory-Bogdy-Launcher-$version-linux-x86_64
stage=$out/$name
rm -rf -- "$stage"
mkdir -p -- "$stage"
install -m 0755 -- "$program" "$stage/victory-bogdy-launcher"
install -m 0644 -- "$tauri/icons/icon.png" "$stage/victory-bogdy-launcher.png"
install -m 0644 -- "$here/victory-bogdy-launcher.desktop" "$stage/victory-bogdy-launcher.desktop"
install -m 0755 -- "$here/install.sh" "$stage/install.sh"
install -m 0644 -- "$here/README.md" "$stage/README.md"
install -m 0644 -- "$here/../NOTICE.md" "$stage/NOTICE.md"
tar -C "$out" -czf "$out/$name.tar.gz" "$name"
(cd "$out" && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256")
# The launcher's own update (2.2.0 on) takes the bare program and a one-record sidecar of its own:
# release assets VIctory-Bogdy-Launcher-linux-x86_64 + SHA256-linux.txt (never a line in SHA256.txt,
# which the Windows launchers 2.0.0 and 2.1.0 read as exactly one record).
install -m 0755 -- "$program" "$out/VIctory-Bogdy-Launcher-linux-x86_64"
(cd "$out" && sha256sum VIctory-Bogdy-Launcher-linux-x86_64 > SHA256-linux.txt)
echo "$out/$name.tar.gz"
echo "$out/VIctory-Bogdy-Launcher-linux-x86_64"
echo "$out/SHA256-linux.txt"
