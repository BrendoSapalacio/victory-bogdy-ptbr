<p align="center"><img src="docs/logo.png" alt="VIctory Bogdy" width="136" height="136"></p>

# VIctory Bogdy · V2.5.0

## [Download Launcher 1.8.0 for Windows x64](https://git.victorybogdy.com/victory-bogdy/victory-bogdy/releases/download/launcher-v1.8.0/VIctory-Bogdy-Launcher.exe)

The launcher downloads, joins and verifies V2.5.0 automatically (engine catalogue, one-click updates and return to the previous version). You only need `VIctory-Bogdy-Launcher.exe`.

**Where things are.** This site, [git.victorybogdy.com/victory-bogdy/victory-bogdy](https://git.victorybogdy.com/victory-bogdy/victory-bogdy), is the project's web: source code, issues, pull requests and releases. The launcher file above is a copy of the [GTAHub](https://git.gtahub.st/ByBogdy/victory-bogdy) release with the same bytes (SHA-256 `df0beb8cd16ccb727a5e789f616c8058776d386c54b7e1da0186a860d1f55269`). GTAHub is the historical repository: launcher 1.8.0 still downloads the engine, portable PowerShell and NVIDIA files from there, so those downloads stay available on GTAHub, and the launcher's guided problem report opens a GTAHub issue (you can also report here).

[Español](README.es.md) · [Discord](https://discord.gg/Q2qbVBvW9c) · [Ko-fi](https://ko-fi.com/bybogdy) · [Support](https://git.victorybogdy.com/victory-bogdy/victory-bogdy/issues) · [Release notes](docs/releases/v2.5.0.en.md)

### Getting started

1. Save the launcher in a folder you own and open it.
2. Under **Versions**, choose **V2.5.0** and click **Install**. The launcher checks the SHA-256 before extracting the files.
3. Select the folder containing `game_scarlett_master.exe` from your own authorized game installation.
4. Click **Play** and wait for the initial preparation to finish. The first time with V2.5.0 it takes a few minutes (on a new PC, possibly over an hour).

### Requirements and compatibility

Windows x64 and a CPU with AVX2, BMI2 and FMA. Tested on AMD Radeon (V2.5 is not tested on 8 GB cards, NVIDIA or Intel). No game files are included. Back up your saves before updating.

[Quick start](docs/QUICK_START.en.md) · [Manual installation](docs/INSTALLATION.md) · [Troubleshooting](docs/TROUBLESHOOTING.md)

### Community

Join [Discord](https://discord.gg/Q2qbVBvW9c) to share results or [support development on Ko-fi](https://ko-fi.com/bybogdy). To [report an issue](https://git.victorybogdy.com/victory-bogdy/victory-bogdy/issues/new), include the version, GPU, driver and error message. Keep personal details, saves and game files private.

---

[Launcher](launcher/) · [V2.5.0](https://git.victorybogdy.com/victory-bogdy/victory-bogdy/src/tag/v2.5.0) · [GPL-3.0](LICENSE) · [Credits](docs/PROVENANCE.md)

The launcher downloads portable PowerShell 7 from GTAHub if needed. V2.5.0 saves VRAM automatically on AMD cards with 8 GiB or less (not yet tested on a real 8 GB card). Measurements are indicative, not proof: [release notes](docs/releases/v2.5.0.en.md). V2.5.0 includes Intel XeSS, XeSS-FG, XeLL, AMD FSR, SDL3 and Direct3D 12. Before preparation or play it checks all eight DLLs by SHA-256. Missing or damaged files are restored from the verified ZIP, which is downloaded again if necessary. Windows may request permission to install Visual C++ x64.

**Launcher 2.1.0 (unreleased, unsigned build).** The launcher is AMD only: all NVIDIA code (selector, panel, DLSS/Streamline download, NVIDIA driver profile, frame-generation choices, unlocker, NVIDIA rows of the F10 menu list) is removed. VIctory Bogdy is only compatible with AMD graphics cards. It also has a new dark luxury look with a red AMD accent, a Christmas dress (1 December to 6 January), a red **Buy me a coffee** (Ko-fi) button, Settings switches for **Animations and effects** and **Christmas dress**, and **Close the launcher when the game opens** (on by default; the FPS summary of that game is shown the next time you open the launcher, and if the game fails to start the launcher stays open). Updates of the launcher and of versions work as before. See the [launcher 2.1.0 notes](docs/launcher-2.1.0.md).

Launcher 2.0.0 and earlier still have the experimental NVIDIA path: when NVIDIA is selected they download NVIDIA's official files (DLSS and Streamline 2.14.16, about 58 MB) and check each one by SHA-256; without a connection the game uses FSR.
