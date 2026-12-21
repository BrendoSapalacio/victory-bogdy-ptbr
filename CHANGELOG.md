# VIctory Bogdy

## Unreleased · Launcher 2.2.0 (for the V3.0 engine)

- Launcher 2.2.0 ships with the V3.0 engine. It joins the **settings from the engine's own schema** (T5) and the **dependencies that install themselves** (T6), on top of the 2.2.0 work done for V2.8.
- **Dependencies panel** (Analyse my PC, "Dependencies of this PC"): Visual C++ x64, WebView2 (before the window exists) and a portable PowerShell 7 are installed by the launcher with a signature or SHA-256 check and read again afterwards; the AMD driver, Lossless Scaling / AFMF and Media Foundation are only reported. On Linux it names `bash`, `umu-run`, Mesa (RADV) and vkd3d-proton. See `docs/DEPENDENCIES.md`. `VICTORY_SKIP_DEPS_CHECK=1` skips the WebView2 check at start.
- Every start sends `VICTORY_LAUNCHER_VERSION`, so the engine knows the settings come from `settings.ini` (the published 2.0.0/2.1.0 never send it and keep their old behaviour).
- Launchers 2.0.0 and 2.1.0 see 2.2.0 as newer and update themselves from the project web ("Update now"). Not published yet; the build is unsigned.

## Unreleased · Launcher (V3.0 settings, topic T5)

- **One source for the game's settings.** For an engine that ships a `settings.schema.json` (its package's `scripts\settings.schema.json`, else the engine's own copy in the data folder), the Play page builds its rows from that schema and reads and writes the engine's `settings.ini` (`data\7952987A\`), the same file the F10 menu uses. Rows are grouped, labelled in Spanish and English by the schema, show where each value comes from (your choice, default, forced, suggested, by a preset), say what is LOCKED and what waits for the next start, and keep advanced and expert rows behind an **Advanced** switch. Older engines keep the old Play page and the old environment variables untouched.
- **Game closed:** the launcher saves `settings.ini` with the engine's own protocol (a sibling `.new` file, read again, then renamed; it starts over if something else wrote the file meanwhile). **Game open:** it writes `settings.request` and reads `effective.json` for the engine's answer (applied now, pending for the next start, or refused).
- **PS5 preset** is its own visible switch on the Play page and writes `bogdy_preset=ps5`, or an explicit `bogdy_preset=off`. **Ray tracing** is one control: the switch is a shortcut of the `ray_tracing` row (full / off). **Frame generation** is one multiplier row built from what a Radeon is offered (no forced 2x). Texture quality and the VRAM target are rows of the schema.
- For such an engine the start no longer sends `VICTORY_F10_START`, `BOGDY_PRESET_PS5`, `RT=`, `FRAME_GENERATION=2x`, HDR, `BOGDY_UPSCALER_SCALE` or `VICTORY_PICTURE_MODE`; `-Console` comes from the picture mode in the file. Your old launcher choices (PS5 preset, ray tracing, frame generator, picture, HDR, game menu rows) are carried into `settings.ini` once per version, only for keys the file still has at `default`. A safe start after a crash uses the engine's `VICTORY_FORCE_*` variables for that session only.
- Removed: the VRAM reserve slider and the "Nitidez" AMD profile (the engine ignores both). The old game menu list (`F10_OPTIONS`) stays only for engines without a schema.
- Every text that called the engine menu "F1" now says F10 (Bogdy Menu is F2).
## Unreleased · Launcher 2.2.0

- **PS5 preset (quality)** (Spanish: Preset PS5 (calidad)), beside the Low / Medium / High levels. It is a quality preset for cards with 12 GB of VRAM or more: it uses more VRAM and does not give more FPS. The engine only raises settings and never lowers them. Off by default. When you turn it on and the chosen version is V2.8 or later, the start sends one switch, `BOGDY_PRESET_PS5=1`, and the engine applies its own AMD table. Earlier versions show the option greyed out with "requires V2.8". On a card with less than 12 GB you get a warning, and you can still turn it on. A safe start after a crash leaves it out for that run. Based on the "PS5 Pro" preset of larp-more-better (GPL-3.0); thanks to its authors.
- **Driver advice by card family.** "Analyse my PC" names the driver to get for your card: RX 9000, Adrenalin 26.10.1 or later (26.12.1 recommended); RX 7000, 26.12.1 recommended; RX 5000/6000, the latest AMD offers for your card. The check itself is unchanged (it warns only for a driver from before 2025) until the Adrenalin-to-Windows driver version mapping is confirmed. It never blocks. A tip says to turn off AFMF, HYPR-RX, RSR and Radeon Anti-Lag in Adrenalin, because the game already has FSR frame generation and Anti-Lag 2.
- The choice is saved in the launcher configuration (`preset_ps5`). A configuration from an earlier launcher loads unchanged, with the preset off.
- **V2.8 exit codes.** A start or preparation that ends with code 25 (no AMD card) shows the AMD-only notice in Spanish and English; code 32 says the version's folder mixes scripts of two versions (uninstall and install it again); code 30 is the processor check.
- **Linux (experimental), same features as Windows where Linux has them.** "Analyse my PC" judges the Radeon's Vulkan driver by Mesa (RADV 25.0 or newer; AMDVLK and AMD's proprietary driver are flagged) and never shows the Adrenalin advice or tip; the Windows-only HAGS and Game Mode lines are left out; the Radeon is the card described, as on Windows. Microsoft's shader compiler that `linux/play.sh` needs is fetched by the launcher through the release's own `linux/setup.sh --install-compiler`. From V2.8 a PC whose cards are all another maker's does not start (under Proton the engine may not see the maker). The launcher updates itself from its own release files (`VIctory-Bogdy-Launcher-linux-x86_64` + `SHA256-linux.txt`, or the AppImage pair); `SHA256.txt` keeps the Windows record alone. A launcher run from an AppImage starts the game, and its own update, without the AppImage's libraries. Texts that name Windows have Linux wording on Linux.
- **Controls survive updates** (V2.8 on). The start names one shared `bindings.ini` in the launcher's data folder (`%LOCALAPPDATA%\VIctoryBogdy\bindings.ini`; Linux: `~/.local/share/VIctoryBogdy/bindings.ini`, given to Proton as `Z:\...`) by `BOGDY_MNK_BINDINGS`, instead of one file beside each version's program. The first time, the newest `bindings.ini` of the installed versions is copied there. Settings has a **Controls** card (change keys and mouse in game: F10 → Controls) with **Open file** and **Restore** (keeps `bindings.ini.bak`, then the game writes the factory keys).
- The **PS5 preset** is also in Settings (Quality preset card), not only in "Analyse my PC". Turning it on or off, or the shared bindings file, no longer asks for a new shader preparation: the engine reads both at run time only.
- **AMD only, nothing else.** The NVIDIA button, the "NVIDIA Edition" text and every VIctory Suspect reference and link are removed; a PC without an AMD card (and exit code 25) now only says "VIctory Bogdy is only compatible with AMD graphics cards." (Spanish: "VIctory Bogdy solo es compatible con tarjetas gráficas AMD.").
- Code 22 (a Radeon without AMD's driver) has its own text; code 30 now says the processor lacks AVX2/FMA (x86-64-v3).
- Unchanged: launcher 2.0.0 and 2.1.0 see 2.2.0 as newer and update themselves from the project web ("Update now").
- Version 2.2.0. Not published yet; the build is unsigned.

## Unreleased · Launcher 2.1.0

- **AMD only.** The NVIDIA code is gone from the launcher: the AMD/NVIDIA selector, the NVIDIA panel, the NVIDIA DLSS/Streamline download, the NVIDIA driver profile, the NVIDIA frame-generation choices, the unlocker option and the NVIDIA-only rows and values of the game menu (F10) list (upscaler `dlss`, Reflex, DLSS preset, Ray Reconstruction, upscaler sharpener) are removed. A start tells the engine `GPU_VENDOR=AMD` (versions whose script takes that switch, V2.0 on). A configuration saved by launcher 2.0.0 or earlier that said NVIDIA still loads and starts as an AMD one; its NVIDIA keys are dropped the next time it is saved. A PC with no AMD card shows a warning on the Play page (this port is AMD-only) and you can still play. Reading the graphics adapters still recognises other makers, only to tell you so.
- **NVIDIA cards go to VIctory Suspect.** A permanent green **NVIDIA** button on the Play page, and the same button in the no-AMD warning, opens the VIctory Suspect project page (https://git.victorybogdy.com/victory-bogdy/victory-suspect) in your browser.
- **Versions page is instant.** The list of versions is drawn at once from what the launcher already knows (the last fetch or the built-in catalog) and refreshes by itself when the project web answers, instead of waiting for the web.
- **Discord.** A blue **Discord** button with its logo on the Play page, and the same logo in the side bar, open the project Discord invite in your browser.
- **Ko-fi.** A red **Buy me a coffee** button on the Play page and a heart button in the side bar open the Ko-fi page (https://ko-fi.com/K1U42C8FO0) in your browser. They are plain buttons: no Ko-fi script is loaded.
- **New look**, dark luxury with neon and a red AMD accent: side bar with a big logo and an **AMD PORT** badge, hero banner with a skyline, a launch bar (version, picture, PLAY), update bars, an **AMD OPTIMIZED PORT** plate and a red mouse cursor. A Christmas dress (lights garland, snow, a hat on the logo, ribbon and splash greeting only in the language you chose, Spanish or English) turns on by itself from 1 December to 6 January. Every endless animation rests while the window is hidden or not focused.
- **Settings > Look and start** (Spanish: Apariencia y arranque) has three switches: **Close the launcher when the game opens** (on by default), **Animations and effects** and **Christmas dress**. The last two are kept by the page on this PC, not in the launcher configuration.
- **Close the launcher when the game opens** (`close_on_play`; an older configuration without the key counts as on). After Play the launcher looks once a second, for up to three minutes, for the running game; when it finds it, it saves a small `pending-session.json` in its folder and exits, so it uses nothing while you play. The next time it opens it shows the FPS summary of that game (once the game has closed, if it is still running when you open it). If the game fails to start, the launcher stays open and shows the reason. The start without a window (`--play`) is unchanged.
- Unchanged: automatic updates of the launcher itself and of engine versions (engine catalogue, SHA-256 checks, one-click update, return to the previous version) work as in 2.0.0, from the project web. Launcher 2.0.0 sees 2.1.0 as newer.
- Version 2.1.0. Not published yet; the build is unsigned.
- Details: [launcher 2.1.0](docs/launcher-2.1.0.md).
## Unreleased · Launcher 2.0.0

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


## 2026-12-21 — revisão PT-BR da interface na branch main (base 2.2.0)

- Tradução completa das mensagens do painel de dependências para português brasileiro.
- Idioma inicial do documento definido como `pt-BR`.
- Corrigidos os textos acessíveis dos botões de fechar, Ko-fi e site do projeto.
- Auditoria estática: 284 chaves de tradução referenciadas no HTML, sem chaves ausentes no catálogo do aplicativo; 56 chaves do painel de dependências, todas com tradução PT-BR.
- Validação de sintaxe JavaScript executada localmente com Node.js para `app.js` e `deps.js`.
- A compilação Tauri e o teste visual em Windows ainda não foram executados.


- Ajustado o fallback do catálogo para que uma chave PT-BR ausente não exiba espanhol; nesses casos, usa inglês até que a tradução correspondente seja adicionada.


- Removida a herança do catálogo espanhol: PT-BR agora é um catálogo independente, com 879 chaves explícitas e cobertura de todas as 668 chaves encontradas nas extensões do catálogo espanhol.


- Corrigida a opção “Fechar o launcher ao iniciar o jogo”: o texto e a explicação agora descrevem corretamente o fechamento do launcher, não do jogo.


- Corrigido o idioma da primeira execução: sem preferência salva, o launcher agora inicia em português brasileiro (inclusive se o armazenamento local estiver indisponível). Inglês e espanhol continuam selecionáveis.
