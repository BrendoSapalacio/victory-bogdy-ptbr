# VIctory Bogdy Launcher on Linux (experimental)

The same launcher, with the Windows pieces switched off. It installs a release the way it does on
Windows, then starts the release's own `linux/play.sh` (Proton through umu-launcher) where Windows
starts PowerShell. It has been written without a Linux machine at hand: report what does not work.

## What it needs

- x86-64 Linux with a Vulkan driver (Mesa RADV for AMD is the first target).
- `bash` and `umu-run` (umu-launcher) in the PATH.
- GE-Proton 11-16 or newer, or Proton Experimental (Steam). The Play page shows which one a start uses;
  set `PROTONPATH` before starting the launcher, or `linux_proton` in `config.json`, to choose another.
- A release from V2.4 on: its package carries `linux/`. Older ones say so and do not start.
- Microsoft's shader compiler once: the launcher runs the release's `linux/setup.sh --install-compiler`
  itself after an install or before a start (it needs `curl`, `cabextract` and `sha256sum`).
- A Radeon with Mesa's RADV 25.0 or newer (the PC analysis says so; AMDVLK and AMD's proprietary Vulkan
  driver are flagged). From V2.8 a PC without an AMD card does not start (the engine's AMD-only text).
- To build: Rust (the pinned toolchain), Node, and Tauri's packages
  (`libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libxdo-dev`, `libssl-dev`, `librsvg2-dev`, `libayatana-appindicator3-dev`).

## Build and install

```
cd launcher && npm ci && npm run build          # the program: src-tauri/target/release/victory-bogdy-launcher
bash linux/package.sh                            # src-tauri/target/linux-package/*.tar.gz (+ .sha256)
tar xzf VIctory-Bogdy-Launcher-*-linux-x86_64.tar.gz && bash VIctory-Bogdy-Launcher-*/install.sh
```

## Where things are

The same layout as on Windows, under `~/.local/share` (`XDG_DATA_HOME`) instead of `%LOCALAPPDATA%`:
`VIctoryBogdy/launcher/{config.json,versions/<tag>}`, `VIctoryBogdy/amd-preload-v1/logs`, `VIctoryBogdy/data`,
`VIctoryBogdy/bogdy-cache`, `VIctoryBogdy/proton` (the Proton prefix). `linux/play.sh` is told these
folders by `VICTORY_LINUX_DATA`, `VICTORY_LINUX_CACHE` and `VICTORY_LINUX_LOGS`.

## Its own update (2.2.0 on)

Like the Windows program, it replaces itself from a stable `launcher-vX.Y.Z` release that carries its own
file and a one-record sidecar: `VIctory-Bogdy-Launcher-linux-x86_64` + `SHA256-linux.txt` (made by
`package.sh`), or, when it runs from an AppImage, `VIctory-Bogdy-Launcher-x86_64.AppImage` +
`SHA256-appimage.txt`. The folder of the program (or of the AppImage) must be this user's
(`install.sh` puts it under `~/.local/share/victory-bogdy/launcher`). Launchers before 2.2.0 had no Linux
build: the first Linux launcher is installed by hand.

## Off on Linux

Administrator actions, the Visual C++ and Direct3D 12 runtime downloads (Proton has them), the AMD SDK
script, the launcher's own preparation of versions before beta.23, the Windows HDR check, Windows'
registry reads and the Adrenalin tips.
