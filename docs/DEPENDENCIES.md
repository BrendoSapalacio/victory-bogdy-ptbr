# Dependencies (V3.0)

The launcher checks what the game needs and installs what it can by itself, always with a check
(signature of Microsoft's installers, SHA-256 of our own files) and always read again afterwards. The panel
is in **Analyse my PC** ("Dependencies of this PC"); it is also written to `deps-report.json` and `deps.log`
in the launcher's folder. Nothing is sent anywhere. `VICTORY_SKIP_DEPS_CHECK=1` skips the WebView2 check at start.

| Dependency | Windows | Linux |
| --- | --- | --- |
| Visual C++ x64 | **Installed by the launcher** when missing or older than 14.44 (read from the files' version): Microsoft's `aka.ms/vc14` link, signature "Microsoft Corporation" checked, the installer's own version checked, Windows asks for permission, version read again. Exit 3010 asks for a restart. | Proton carries it. The shader compiler is fetched with `linux/setup.sh --install-compiler` (SHA-256). |
| WebView2 (the launcher's own window) | **Installed before the window exists**: Microsoft's Evergreen bootstrapper, `/silent /install`, signature checked, registry read again; if it fails, a message box says why and where to get it. | Not used. |
| PowerShell 7 | **Portable copy by the launcher** (four release parts, SHA-256 of the ZIP and of `pwsh.exe`). The game's scripts get `VICTORY_PWSH` and its folder on PATH. Without the launcher, `PLAY.cmd` runs `scripts\START_DEPS_PS51.ps1` on Windows PowerShell 5.1 and does the same. | `bash` and `umu-run` are looked for and named when missing. |
| AMD driver | Only said: version compared by family, button to AMD's official page (AMD does not allow a silent install). | Mesa (RADV) 25.0 or newer. |
| Lossless Scaling, AFMF | Only said (installed / running; AFMF state is not readable from here unless the driver exposes it): using one together with the game's own frame generation doubles it. Never installed or changed. | Not used. |
| Media Foundation, XAudio2 | Only said: a Windows N/KN without the Media Feature Pack lacks `mfplat.dll`. | Not used. |
| D3D12Core, FSR, XeSS, SDL3 | Checked by SHA-256 on every start; restored from the package or the pinned source. | Same files under Proton. |
| Game files | Never installed (your own copy). | Same. |

Offline: what ships in the ZIP works; Visual C++, WebView2 and the portable PowerShell need the internet once.
The panel says so and the install button reports the connection problem plainly.

## AMD driver numbers (Windows driver store version)

| Family | Warned below | Recommended |
| --- | --- | --- |
| RX 9000 | 32.0.32015.7029 (Adrenalin 26.10.1, FSR frame generation pacing) | 32.0.32031.5009 (26.12.1) |
| RX 7000 | first number 32 (2025 or later) | 32.0.32031.5009 (26.12.1) |
| RX 5000/6000 | first number 32 | 32.0.21045.35002 (26.12.1, maintenance branch) |

Unconfirmed: these come from search extracts of AMD's release notes (amd.com did not answer when read directly).
The 26.12.1 pair is confirmed by a second source and by the test PC (DXGI reports 32.0.32031.5009); the 26.10.1 number is from one language page of AMD's notes, and
which cards use the maintenance branch is the research's reading.
