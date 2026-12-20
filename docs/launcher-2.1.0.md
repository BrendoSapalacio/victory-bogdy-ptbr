# Launcher 2.1.0

Status: unreleased (the build is unsigned). This page describes what the launcher code does in 2.1.0; see the [changelog](../CHANGELOG.md) for the list of changes.

## AMD only

- The launcher no longer has an NVIDIA path: no AMD/NVIDIA selector, no NVIDIA panel, no DLSS/Streamline download, no NVIDIA driver profile, no NVIDIA frame-generation choice, no unlocker option, and the game menu (F10) list no longer offers NVIDIA-only rows or values (DLSS upscaler, Reflex, DLSS preset, Ray Reconstruction, upscaler sharpener).
- A start tells the engine `GPU_VENDOR=AMD`, whatever card the launcher finds or an older saved configuration said. Versions whose script has no `GPU_VENDOR` switch (before V2.0) get nothing.
- A configuration saved by launcher 2.0.0 or earlier with `gpu_vendor` NVIDIA, frame-generation or unlocker choices loads without error and behaves as an AMD configuration. Those keys and any game menu choice that only NVIDIA had are dropped when the configuration is saved again.
- If the PC has no AMD graphics card, the Play page shows a warning ("this port is AMD-only") with the **NVIDIA** button. It does not block the start: you can still play.
- **NVIDIA cards.** A permanent green **NVIDIA** button on the Play page, and the same button in the warning, open the project page of VIctory Suspect (https://git.victorybogdy.com/victory-bogdy/victory-suspect) in the default browser.
- The launcher no longer embeds or downloads NVIDIA Streamline, DLSS or RTX SDK files; their licence lines are removed from [NOTICE.md](../launcher/NOTICE.md).

## Look

- Dark luxury with neon and a red AMD accent: side bar with a big logo and an **AMD PORT** badge, hero banner with a skyline (tagline "Experimental PC port, optimised for AMD GPUs"), launch bar with version, picture and PLAY, update bars, an **AMD OPTIMIZED PORT** plate, and a red mouse cursor.
- **Ko-fi.** A red **Buy me a coffee** button on the Play page and a heart button in the side bar open https://ko-fi.com/K1U42C8FO0 in the default browser. They are native buttons; no Ko-fi script is loaded.
- **Christmas dress**: lights garland, snow, a hat on the logo, a ribbon and a splash greeting, shown in the language of the launcher only ("Merry Christmas and a Happy New Year!" / "Merry Christmas!" in English, the Spanish text in Spanish). It turns on by itself from 1 December to 6 January; the switch in Settings overrides it either way.
- **Animations and effects**: glows, lights and snow. Off gives the lowest use. Every endless animation also rests while the window is hidden or not focused.

## Settings > Look and start

Spanish: Apariencia y arranque. Three switches:

| Switch | Default | Stored in |
|---|---|---|
| Close the launcher when the game opens | on | launcher configuration (`close_on_play`) |
| Animations and effects | on | the page, on this PC |
| Christmas dress | automatic by date | the page, on this PC |

## Close the launcher when the game opens

A configuration without the `close_on_play` key counts as on.

1. You press Play and the start begins.
2. The launcher looks once a second, for up to three minutes, for the running game.
3. When the game is found it writes `pending-session.json` (version, mode, picture, start time) in the launcher's folder and exits.
4. The next time the launcher opens it picks that session up. If the game has closed, it shows the "last session" FPS summary right away; if it is still running, it waits (one look every three seconds) and shows the summary when the game closes.
5. If the start ends before the game appears (a failed start), or the three minutes pass, the launcher does not close; a failure is shown with its reason. If the session file cannot be saved, the launcher also stays open, so the summary is never lost.

Starting a new game clears a session left over from an earlier one. The start without a window (`--play`) is unchanged.

## Updates

Launcher self-update and engine version updates are unchanged from 2.0.0: they come from the project web (git.victorybogdy.com), checked by SHA-256, with one-click update and return to the previous version. Launcher 2.0.0 sees 2.1.0 as newer.
