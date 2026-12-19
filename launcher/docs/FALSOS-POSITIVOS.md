# El antivirus marca el launcher / The antivirus flags the launcher

[Español](#español) · [English](#english)

## Español

### Qué pasa

Algunos antivirus (Kaspersky, a veces Microsoft Defender o SmartScreen) marcan `VIctory-Bogdy-Launcher.exe` como sospechoso con una detección heurística (por ejemplo `HEUR:...` o `PDM:...`). Es un **falso positivo**: el launcher es software libre (GPL-3.0-or-later), su código está en https://git.victorybogdy.com/victory-bogdy/victory-bogdy (carpeta `launcher/`) y no contiene código oculto ni empaquetado.

No podemos prometer que el aviso desaparezca: ningún cambio en el programa lo garantiza. Las causas habituales son:

- **No está firmado digitalmente** y es un programa nuevo con pocas descargas: los antivirus no le conocen reputación. Es la causa más común. La solución real es una firma de código con un certificado propio (ver `launcher/scripts/BUILD_LAUNCHER.ps1`); todavía no existe.
- **Hace cosas que, vistas de lejos, se parecen a un "dropper"**: descarga ZIP de la web del proyecto, los descomprime, lanza PowerShell para preparar el juego, descarga el runtime de Visual C++ de Microsoft y se actualiza a sí mismo reemplazando su propio archivo. Todo eso lo hace solo cuando tú lo pides, comprueba cada descarga con SHA-256 y escribe únicamente en tu carpeta de usuario.
- Es un programa de Rust con interfaz web (Tauri/WebView2) de unos 15 MB: los motores heurísticos aprenden de miles de programas parecidos, y algunos eran maliciosos.

### Comprobar que el archivo es el oficial

1. Descarga solo desde https://git.victorybogdy.com/victory-bogdy/victory-bogdy/releases (el archivo `VIctory-Bogdy-Launcher.exe` y su `SHA256.txt` están en la misma versión).
2. En PowerShell, en la carpeta del archivo:

   ```powershell
   Get-FileHash .\VIctory-Bogdy-Launcher.exe -Algorithm SHA256
   Get-Content .\SHA256.txt
   ```

   Las dos cifras (64 caracteres hexadecimales) deben ser idénticas. Si no lo son, **no lo ejecutes** y avísanos en https://git.victorybogdy.com/victory-bogdy/victory-bogdy/issues.
3. El launcher actualizado desde dentro (botón "Actualizar") ya comprueba este SHA-256 antes de reemplazarse.

### Enviar el falso positivo

**Kaspersky.** Comprueba el archivo en OpenTIP (https://opentip.kaspersky.com) y, si no estás de acuerdo con el resultado, pulsa "Submit to reanalyze" (enviar a reanálisis) indicando que es un falso positivo y el nombre exacto de la detección. Antes, actualiza las bases del antivirus. Guía oficial: https://support.kaspersky.com/viruses/general/1870 . Si el bloqueo sigue aunque OpenTIP lo dé por seguro, el soporte de Kaspersky pide: producto y versión, versión de Windows, fecha de las bases, el archivo en un ZIP con contraseña `infected` y una captura.

**Microsoft Defender.** Portal de envío: https://www.microsoft.com/wdsi/filesubmission . Elige "Soy desarrollador / usuario", sube el archivo y, cuando pregunte si contiene malware, responde que **no** (falso positivo). Indica el nombre de la detección que muestra Defender. Guía: https://learn.microsoft.com/defender-xdr/submission-guide .

Para que lo analicen mejor, indica la versión del launcher, el SHA-256 y el enlace del código fuente.

### Permitir el archivo mientras tanto (solo si has comprobado el SHA-256)

- **Kaspersky:** Configuración → Protección → Amenazas y exclusiones → Gestionar exclusiones → Añadir, y elige el archivo (o la carpeta `%LOCALAPPDATA%\VIctoryBogdy\launcher`). Si lo envió a cuarentena: Cuarentena → Restaurar.
- **Microsoft Defender:** Seguridad de Windows → Protección antivirus y contra amenazas → Historial de protección → el aviso → Acciones → Permitir en el dispositivo; o Configuración de protección → Exclusiones → Agregar una exclusión → Archivo.
- **SmartScreen ("Windows protegió su PC"):** Más información → Ejecutar de todas formas.

Añadir exclusiones reduce tu protección: hazlo solo para este archivo y solo si el SHA-256 coincide.

### Qué hace el launcher que un antivirus puede mirar

| Acción | Para qué | Cómo se limita |
|---|---|---|
| Descargar ZIP/archivos de la web del proyecto | Instalar versiones del motor, PowerShell 7 portable | Tamaño y SHA-256 fijados en el programa o en el catálogo; nada se ejecuta sin comprobarse |
| Ejecutar PowerShell | Scripts del propio paquete del juego (preparar shaders, arrancar) | `-NoProfile -ExecutionPolicy RemoteSigned` (no `Bypass`); solo scripts del paquete ya comprobado |
| Procesos sin ventana | Preparación en segundo plano con barra de progreso en el launcher; comprobaciones de la lista de procesos | Solo mientras el launcher lo muestra |
| Pedir permisos de administrador | Instalar el runtime de Visual C++ (solo si falta) | Lo pide Windows (UAC) en ese momento; el instalador de Microsoft solo se ejecuta si su firma es válida y de Microsoft |
| Reemplazarse a sí mismo | Actualizar el launcher | Solo si tú lo aceptas; SHA-256 comprobado; el archivo viejo queda como `.old` y se borra |
| Registro, inicio de Windows, accesos directos | No los toca | — |

## English

### What is happening

Some antivirus products (Kaspersky, sometimes Microsoft Defender or SmartScreen) flag `VIctory-Bogdy-Launcher.exe` as suspicious with a heuristic detection (for example `HEUR:...` or `PDM:...`). This is a **false positive**: the launcher is free software (GPL-3.0-or-later), its source is at https://git.victorybogdy.com/victory-bogdy/victory-bogdy (folder `launcher/`) and it holds no hidden or packed code.

We cannot promise the warning will go away: no change to the program guarantees it. Usual causes:

- **It is not digitally signed** and it is a new program with few downloads, so antivirus products know no reputation for it. This is the most common cause. The real fix is code signing with a certificate of our own (see `launcher/scripts/BUILD_LAUNCHER.ps1`); there is none yet.
- **It does things that look like a "dropper" from afar**: it downloads ZIP files from the project web, unpacks them, runs PowerShell to prepare the game, downloads Microsoft's Visual C++ runtime and replaces its own file when updating. It only does so when you ask, checks every download with SHA-256 and writes only inside your user folder.
- It is a Rust program with a web interface (Tauri/WebView2) of about 15 MB; heuristic engines learn from thousands of similar programs, and some were malicious.

### Check that the file is the official one

1. Download only from https://git.victorybogdy.com/victory-bogdy/victory-bogdy/releases (`VIctory-Bogdy-Launcher.exe` and its `SHA256.txt` are in the same release).
2. In PowerShell, in the file's folder:

   ```powershell
   Get-FileHash .\VIctory-Bogdy-Launcher.exe -Algorithm SHA256
   Get-Content .\SHA256.txt
   ```

   The two values (64 hexadecimal characters) must be identical. If they are not, **do not run it** and tell us at https://git.victorybogdy.com/victory-bogdy/victory-bogdy/issues.
3. An update made from inside the launcher ("Update" button) already checks this SHA-256 before replacing the program.

### Report the false positive

**Kaspersky.** Check the file at OpenTIP (https://opentip.kaspersky.com) and, if you disagree with the result, press "Submit to reanalyze", saying it is a false positive and giving the exact detection name. Update the antivirus databases first. Official guide: https://support.kaspersky.com/viruses/general/1870 . If the block continues although OpenTIP says the file is safe, Kaspersky support asks for: product and version, Windows version, database date, the file in a ZIP with the password `infected`, and a screenshot.

**Microsoft Defender.** Submission portal: https://www.microsoft.com/wdsi/filesubmission . Upload the file and, when asked whether it contains malware, answer **no** (false positive). Give the detection name Defender shows. Guide: https://learn.microsoft.com/defender-xdr/submission-guide .

To help the analysts, give the launcher version, the SHA-256 and the source link.

### Allow the file meanwhile (only after the SHA-256 matches)

- **Kaspersky:** Settings → Protection → Threats and exclusions → Manage exclusions → Add, and pick the file (or the folder `%LOCALAPPDATA%\VIctoryBogdy\launcher`). If it went to quarantine: Quarantine → Restore.
- **Microsoft Defender:** Windows Security → Virus & threat protection → Protection history → the alert → Actions → Allow on device; or Virus & threat protection settings → Exclusions → Add an exclusion → File.
- **SmartScreen ("Windows protected your PC"):** More info → Run anyway.

Exclusions lower your protection: add them for this file only and only if the SHA-256 matches.

### What the launcher does that an antivirus may look at

| Action | What for | How it is limited |
|---|---|---|
| Download ZIP files from the project web | Install engine versions, portable PowerShell 7 | Size and SHA-256 fixed in the program or the catalog; nothing runs unchecked |
| Run PowerShell | The game package's own scripts (prepare shaders, start) | `-NoProfile -ExecutionPolicy RemoteSigned` (not `Bypass`); only scripts of the checked package |
| Processes without a window | Background preparation with a progress bar in the launcher; process-list checks | Only while the launcher shows it |
| Ask for administrator rights | Install the Visual C++ runtime (only if missing) | Windows (UAC) asks at that moment; Microsoft's installer runs only if its signature is valid and Microsoft's |
| Replace itself | Update the launcher | Only if you accept; SHA-256 checked; the old file stays as `.old` and is deleted |
| Registry, Windows startup, shortcuts | Not touched | — |
