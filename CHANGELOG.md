# VIctory Bogdy

## 2026-12-18 · V2.7.0

- Engine V2.7.0 for AMD Radeon, published as the release `v2.7.0` on the project web (4 parts + `victory-amd.exe`; ZIP SHA-256 `f32d7deba07bd2755d769b6f5810dd7ad4bceafff7ac48da3cedf734961bed59`). It needs launcher 2.0.0 or later and is offered by the engine catalogue with V2.6.0, V2.5.0 and V2.4.0 still in the list. Notes: [docs/releases/v2.7.0.en.md](docs/releases/v2.7.0.en.md).
- Much faster loading: prepared pipelines also kept in one file read at start (`BOGDY_PIPELINE_PACK`, on for AMD; `0` = loose files only). Preparation with the cache made: about 250 s to 14-22 s on the tester's PC.
- FSR frame generation through AMD's swap chain on RX 9000 (`BOGDY_FSR_FG_PROXY=1` set by the package on RX 9000 only) with the HUD-less copy (`BOGDY_FSR_HUDLESS=1`, `BOGDY_FSR_FG_PROXY_HUDLESS=1`): driver pacing, no doubled HUD. FSR check log line (`BOGDY_FSR_CHECK_LINE`).
- Package defaults on AMD (each switchable, unset in the engine = V2.6.0): `BOGDY_EMPTY_LIST_FAST`, `BOGDY_HIRES_SLEEP`, `BOGDY_CONST_BARRIER_MERGE`, `BOGDY_ASYNC_SAVES`, `BOGDY_RETIRE_HOLD`, `BOGDY_IDLE_SCRATCH_FREE`, `BOGDY_EMPTY_HEAP_RELEASE_S=10`, `BOGDY_AMD_KEPT_GHOSTS`, `BOGDY_CARD_HEAP_AHEAD`. Opt-in only: `BOGDY_FG_PAUSE_SPEED`, `BOGDY_AMD_UPLOAD_HEAP`, `BOGDY_AMD_LOAD_ALL_COMPUTE` (scripts: 24 GB RAM or more).
- Robustness and diagnostics: swap chain resize failure cap (`BOGDY_SWAPCHAIN_RETRY_MAX`), card wait restart after a PC suspend (`BOGDY_CARD_WAIT_RESUME_S`), DirectStorage panic guard, mip bias sanitize (`BOGDY_MIP_BIAS_SANITIZE`), pad thread idle backoff (`BOGDY_IDLE_BACKOFF`), paging file warning, clear start-up errors, per-frame CSV and breakdown, card memory split, autosave timings.
- No picture or texture quality is lowered. Measured on one PC with short runs: game average FPS 30.2 against 29.1 for V2.6.0 (within noise); no FPS gain is claimed. AMD players prepare the shaders once more.

## 2026-12-18 · Launcher 2.1.0

- **AMD only.** The NVIDIA code is gone from the launcher: the AMD/NVIDIA selector, the NVIDIA panel, the NVIDIA DLSS/Streamline download, the NVIDIA driver profile, the NVIDIA frame-generation choices, the unlocker option and the NVIDIA-only rows and values of the game menu (F10) list (upscaler `dlss`, Reflex, DLSS preset, Ray Reconstruction, upscaler sharpener) are removed. A start tells the engine `GPU_VENDOR=AMD` (versions whose script takes that switch, V2.0 on). A configuration saved by launcher 2.0.0 or earlier that said NVIDIA still loads and starts as an AMD one; its NVIDIA keys are dropped the next time it is saved. A PC with no AMD card shows a warning on the Play page (this port is AMD-only) and you can still play. Reading the graphics adapters still recognises other makers, only to tell you so.
- **NVIDIA cards go to VIctory Suspect.** A permanent green **NVIDIA** button on the Play page, and the same button in the no-AMD warning, opens the VIctory Suspect project page (https://git.victorybogdy.com/victory-bogdy/victory-suspect) in your browser.
- **Versions page is instant.** The list of versions is drawn at once from what the launcher already knows (the last fetch or the built-in catalog) and refreshes by itself when the project web answers, instead of waiting for the web.
- **Discord.** A blue **Discord** button with its logo on the Play page, and the same logo in the side bar, open the project Discord invite in your browser.
- **Ko-fi.** A red **Buy me a coffee** button on the Play page and a heart button in the side bar open the Ko-fi page (https://ko-fi.com/K1U42C8FO0) in your browser. They are plain buttons: no Ko-fi script is loaded.
- **New look**, dark luxury with neon and a red AMD accent: side bar with a big logo and an **AMD PORT** badge, hero banner with a skyline, a launch bar (version, picture, PLAY), update bars, an **AMD OPTIMIZED PORT** plate and a red mouse cursor. A Christmas dress (lights garland, snow, a hat on the logo, ribbon and splash greeting only in the language you chose, Spanish or English) turns on by itself from 1 December to 6 January. Every endless animation rests while the window is hidden or not focused.
- **Settings > Look and start** (Spanish: Apariencia y arranque) has three switches: **Close the launcher when the game opens** (on by default), **Animations and effects** and **Christmas dress**. The last two are kept by the page on this PC, not in the launcher configuration.
- **Close the launcher when the game opens** (`close_on_play`; an older configuration without the key counts as on). After Play the launcher looks once a second, for up to three minutes, for the running game; when it finds it, it saves a small `pending-session.json` in its folder and exits, so it uses nothing while you play. The next time it opens it shows the FPS summary of that game (once the game has closed, if it is still running when you open it). If the game fails to start, the launcher stays open and shows the reason. The start without a window (`--play`) is unchanged.
- Unchanged: automatic updates of the launcher itself and of engine versions (engine catalogue, SHA-256 checks, one-click update, return to the previous version) work as in 2.0.0, from the project web. Launcher 2.0.0 sees 2.1.0 as newer.
- Released as `launcher-v2.1.0` on the project web (`VIctory-Bogdy-Launcher.exe`, SHA-256 `308cb2ee0b0799c10cac646fe0a622de20e0aac5274b5e996c1e6d9a5c9d1c4d`, not signed). Launcher 2.0.0 offers it by itself.
- Details: [launcher 2.1.0](docs/launcher-2.1.0.md).

## 2026-12-18 · V2.6.0

- Engine V2.6.0 for AMD Radeon, published as the release `v2.6.0` on the project web (4 parts + `victory-amd.exe`; ZIP SHA-256 `39dfd057279f78d2184d2d18f9f8643fd68af7bb7513c41a2aa6b3a80ac99b2a`). It needs launcher 2.0.0 or later and is offered by the engine catalogue with V2.5.0 and V2.4.0 still in the list. Notes: [docs/releases/v2.6.0.en.md](docs/releases/v2.6.0.en.md).
- Fewer large stutters (memory rules `BOGDY_TEX_KEEP_HOT` and `BOGDY_COPY_SLAB_REUSE` on by default), a barrier against flickering building windows at night (`BOGDY_AMD_NIGHT_BARRIER`), a safety net after a GPU hang, fixes and diagnostics. AMD players prepare the shaders once more.
- Measured on one PC and one short run of each: average FPS the same as V2.5.0 (30.3 against 30.7), fewer hitches of 100 ms or more (9 against 15), scenes not identical. No FPS or memory saving is claimed. A GPU hang seen in an earlier test build is not explained; see the known limits in the notes.
## 2026-12-17 · Launcher 2.0.0

- Released as `launcher-v2.0.0` on the project web (`VIctory-Bogdy-Launcher.exe`, SHA-256 `88a83d77e86595b48ebaed1dee75a6db7daa747ba5477e73bf4798725b7a29de`, not signed). Launcher 1.8.0 looks for updates on GTAHub, so 1.8.0 users download 2.0.0 once by hand.
- The launcher updates itself: when it opens and every 4 hours it looks for the newest stable `launcher-vX.Y.Z` release on the project web, checks its `SHA256.txt` and installs it (setting in Settings, on by default; never while preparing or playing). If the new version does not start within 30 seconds it goes back to the previous one.
- Engine versions: V2.4.0 and V2.5.0, all stable; a version added later to the `engine-catalog` release is offered without a new launcher.

- Every download and every link now points to the project web (https://git.victorybogdy.com/victory-bogdy/victory-bogdy): engine versions (V2.4.0, V2.5.0 and later ones through the engine catalog), PowerShell 7, the NVIDIA DLSS/Streamline pack and the launcher's own updates. The addresses live in one file (`launcher/src-tauri/src/project.rs`) and a test fails if an address of the old host is left in the launcher.
- The web's API gives no `sha256:` digest, so the catalog and launcher updates are checked against the release's own `catalog.json.sha256` / `SHA256.txt` (the program's own pins still decide what an engine install accepts).
- The Picture panel is back on V2.2 and later (only the dead F1 fields are hidden); two fixes from hombagay (memory settings on V2.2+, frame generation as a start value); notice that a version change prepares the shaders again on the first start only.
- Engine versions that need this launcher say so in the catalog (`min_launcher`).
- Not signed (no code-signing certificate yet): see `launcher/scripts/BUILD_LAUNCHER.ps1` for where signing goes.
- RX 9000 cards: the Medium and High levels (ray tracing on) also set **Ray-traced local shadows** (`rt_local_shadows`) to low, as a workaround for the blocky shadows of issues 16 and 13. Other cards are unchanged; the player can still change the row. No engine change; the cause is not found. See [troubleshooting](docs/TROUBLESHOOTING.md) and [test records](docs/TEST_RESULTS.md).
- Version resource with company and copyright and a manifest that states `asInvoker` (it never asks for administrator rights by itself); launcher/docs/FALSOS-POSITIVOS.md explains antivirus false positives of an unsigned program. This cannot guarantee that an antivirus stops flagging it.

## 2026-12-16 · Project web

- The project's web is https://git.victorybogdy.com/victory-bogdy/victory-bogdy (code, issues, pull requests, branches and releases). Documentation links updated; no code, launcher or engine change.
- That web holds copies of the GTAHub releases launcher-v1.8.0 and v2.5.0 with the same bytes (SHA-256 checked). Launcher 1.8.0 still downloads from GTAHub (https://git.gtahub.st/ByBogdy/victory-bogdy), the historical repository.

## 2026-12-16 · V2.5.0 · Launcher 1.8.0

- Deferred pipeline compilation (`BOGDY_PIPELINE_FAMILY=1`, `BOGDY_PIPELINE_HOLD=drawn`) is set by `ENV_AMD.ps1` only on AMD cards of 8.5 GiB or less; on larger cards every pipeline is built at start-up, as in V2.4 (your own value wins; `BOGDY_PIPELINE_FAMILY=0` turns both off).
- VRAM saving for AMD cards with 8 GiB or less (automatic, `VICTORY_VRAM_SAVING=0` turns it off). Not tested on a real 8 GB card.
- Fuller crash report: a card/driver/VRAM line in `crashes.log` and a small `crash.dmp` (`BOGDY_CRASH_MINIDUMP=0` disables the dump).
- Experimental switches, all off by default: `BOGDY_KEEP_COMPUTE`, `BOGDY_THREAD_CAP`, `BOGDY_ZERO_UNSET_VIEWS`, `BOGDY_CUT_INPUT_VIEWS`, `BOGDY_AMD_LEAVE_OUT` and five NVIDIA-only `BOGDY_NV_*` (never tested on an NVIDIA card).
- New BOGDY VI logo and palette in F9, F10 and the engine icon. Default frame generator in the initial settings is FSR. `START_PACKAGE.cmd` no longer forces `REVERB_BYPASS=1`.
- Launcher 1.8.0: engine catalogue with one-click update and return to the previous version, selectable install folder, Bogdy Menu from its own repository with SHA-256, guided problem reports to GTAHub (free account, nothing sent automatically) and a new design.
- Measured on one PC (RX 9060 XT 16 GB, one run per variant, scenes not identical, large variation between runs; indicative, not proof, no FPS or stability improvement is claimed): V2.4 on 2026-12-15, 23.9 FPS at 7312 draws and 19.5 hitches per minute; V2.5.0 on 2026-12-16, 32.1 FPS at 4931 draws and 7.9 hitches per minute with one hitch of about 1000 ms, and 27.1 FPS at 5281 draws and 13.0 hitches per minute (longest 1171 ms, background compilation active) when started from the launcher. See [release notes](docs/releases/v2.5.0.en.md).
- Known limits: not tested on a real 8 GB card, NVIDIA or Intel; XeSS upscaling unverified in gameplay; issue 14 (far trees while driving) improved but not resolved; GPU hangs on RX 9000 (issues 15 and 17) unresolved; started from the launcher, F10 picture mode is locked and the frame generator is imposed at every start.

## 2026-12-16 · Launcher 1.7.3

- NVIDIA DLSS and Streamline 2.14.16 download automatically from GTAHub (two parts, SHA-256 pinned per file); a local official ZIP is still honoured. A failed download never blocks Play: the game falls back to FSR.
- No engine changes.

## 2026-12-16 · Launcher 1.7.2

- Install V2.4.0 directly even when the update catalogue is unavailable.
- Detect PowerShell 7, provision a portable copy if missing and repair eight runtime DLLs from the verified engine archive.
- Import a local, pinned NVIDIA Streamline archive on NVIDIA systems. No engine changes.

## 2026-12-16 · GTAHub

- [Launcher 1.7.1](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/download/launcher-v1.7.1/VIctory-Bogdy-Launcher.exe) installs V2.4.0 automatically, verifies each part’s size, the combined SHA-256 and the engine manifest.

- [V2.4.0](https://git.gtahub.st/ByBogdy/victory-bogdy/releases/tag/v2.4.0) is the current Windows x64 engine. The download has four parts. [Installation](README.md) · [Instalación](README.es.md)
- [Changes and measurements](docs/releases/v2.4.0.md) · [Test records](docs/TEST_RESULTS.md)
- [Source code](https://git.gtahub.st/ByBogdy/victory-bogdy/src/tag/v2.4.0) · [Report a problem](https://git.gtahub.st/ByBogdy/victory-bogdy/issues)
