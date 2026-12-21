// SPDX-License-Identifier: GPL-3.0-or-later
// VIctory Bogdy launcher front end. Everything shown from the network is set as text, never as HTML.
const T = window.__TAURI__;
const invoke = T.core.invoke;
const $ = (s) => document.querySelector(s);
const $$ = (s) => [...document.querySelectorAll(s)];

const STRINGS = {
  es: {
    'nav.play': 'Jugar', 'nav.versions': 'Versiones', 'nav.settings': 'Ajustes', 'nav.news': 'Noticias',
    'hero.sub': 'Port experimental para AMD', 'play.version': 'Versión', 'play.picture': 'Imagen', 'play.button': 'JUGAR',
    'pic.game': 'Como en el menú del juego (F10)', 'pic.1440': '1440p (escena 1080p)', 'pic.native': '1440p nativo', 'pic.fsr': 'Series S + AMD FSR · recomendado',
    'pic.s': 'Series S sin FSR', 'pic.x': 'Series X (por defecto del juego)', 'pic.1080fsr': '1440p (escena 1080p) + AMD FSR (+FG)',
    'play.quality': 'Calidad de imagen', 'q.perf': 'Rendimiento (AMD FSR)', 'q.native': 'Calidad (nativa, menos FPS)', 'q.native22': 'Calidad (FSR Calidad, 1/1.5)',
    'play.ultrawide': 'Ultrapanorámico (21:9, 32:9)', 'play.ultrawideAuto': 'Auto: en pantallas más anchas que 16:9', 'play.ultrawideOn': 'Sí: la forma de tu pantalla', 'play.ultrawideOff': 'No', 'play.ultrawideNote': 'Una resolución que elijas en el menú F10 se usa exacta y manda sobre la de «Imagen» hasta que cambies la imagen aquí.',
    'play.vehicleCamera': 'Centrado de cámara del vehículo', 'play.cameraGame': 'Usar el ajuste de F10', 'play.cameraAuto': 'Automático', 'play.cameraOn': 'Activado', 'play.cameraOff': 'Desactivado',
    's.rt': 'Ray tracing', 'play.fg': 'Generación de fotogramas', 'fg.fsr': 'AMD FSR 2X', 'fg.xess': 'XeSS', 'fg.off': 'Apagada', 'settings.rtnote': 'Más calidad de luz, sombras y reflejos; cuesta unos 5 FPS. La primera vez prepara sus shaders.',
    'settings.rtwins': 'El ray tracing está activado: el modo de prueba no se usa.', 'settings.rtmissing': 'La versión elegida no tiene ningún interruptor de ray tracing que el launcher pueda activar.',
    rtPreparing: 'Ray tracing: primero se preparan sus shaders (puede tardar unos minutos), luego arranca el juego.',
    'versions.title': 'Versiones', 'versions.all': 'Todas', 'versions.releases': 'Releases', 'versions.betas': 'Betas',
    'versions.installed': 'Instaladas', 'versions.refresh': 'Actualizar', loading: 'Cargando…',
    'settings.title': 'Ajustes', 'settings.folders': 'Carpetas', 'settings.game': 'Carpeta del juego (con game_scarlett_master.exe)',
    'settings.tables': 'Tablas de texturas BCPack (tuyas, no incluidas)', pick: 'Elegir…', findTables: 'Buscar',
    'tables.copied': 'Tablas BCPack encontradas y colocadas: ', 'tables.ok': 'Tablas BCPack correctas.', 'tables.invalid': 'Ese archivo no es una tabla BCPack válida (tamaño o contenido). Elige tu archivo bcpack-tables.bin.', 'tables.missing': 'No se encontraron tus tablas BCPack. No vienen con el proyecto (no se pueden redistribuir): necesitas tu propio archivo bcpack-tables.bin. Déjalo en Descargas, el Escritorio, Documentos o la carpeta del juego y pulsa «Buscar», o elígelo con «Elegir…».',
    'open.game': 'Abrir juego', 'open.versions': 'Abrir versiones', 'open.logs': 'Abrir registros',
    'settings.picture': 'Imagen y texturas', 'settings.fsrq': 'Calidad AMD FSR', 'q.quality': 'Calidad', 'q.balanced': 'Equilibrado',
    'q.performance': 'Rendimiento', 'settings.fg': 'Generación de fotogramas (imagen con FSR). Con menos de 30 FPS reales, lo rápido puede verse doble: ponla en Apagada. La generación de fotogramas ML de FSR 4 y el ritmo de frames del driver son solo para RX 9000 (requisito de AMD); en RX 6000/7000 se usa la de FSR 3.1, que también funciona bien.', off: 'Apagada',
    'settings.aniso': 'Filtrado de texturas', 'aniso.game': 'El del juego', 'aniso.16': '16x anisotrópico',
    'settings.room': 'Espacio para texturas (% de la VRAM)',
    'mem.title': 'Memoria (VRAM y RAM)', 'mem.auto': 'VRAM automática (la que decide el juego; recomendado)', 'mem.vram': 'Objetivo de VRAM (% de la memoria de la tarjeta que puede usar el juego)', 'mem.risk': 'Por encima del 88 % la tarjeta puede quedarse sin memoria: riesgo de cuelgue del juego o de la gráfica (pantalla negra, reinicio del controlador). Úsalo bajo tu responsabilidad.', 'mem.kept': 'Texturas finas guardadas (MB; 0 = automático, 1024)', 'mem.stream': 'Presupuesto de streaming (MB; 0 = el del juego, solo puede bajarlo)', 'mem.inflate': 'RAM para datos de streaming descomprimidos (MB; 0 = automático según tu RAM)', 'mem.note': 'Se aplican al pulsar JUGAR en V2.2 y posteriores. Valores fuera de rango no se guardan.', 'mem.reset': 'Restablecer memoria', 'mem.card': 'Tarjeta: {mb} MB de VRAM. Si lo ajustas a mano, recomendado: {pct} %.', 'mem.cardunknown': 'No se pudo leer la VRAM de la tarjeta. Recomendado: {pct} %.', 'mem.range': 'Fuera de rango: {min}-{max} MB, o 0 para automático.',
    'settings.game.h': 'Juego', 's.fps': 'FPS arriba', 's.panel': 'Panel de estadísticas', 's.full': 'Pantalla completa',
    's.mouse': 'Capturar ratón', 's.ime': 'Teclado en inglés', 's.discord': 'Discord Rich Presence',
    's.build': 'Compilación para tu procesador', 'build.auto': 'Automática (recomendado)', 'build.zen2': 'AMD Zen 2 o posterior', 'build.generic': 'Genérica (Intel y AMD anteriores)',
    'build.again': 'Guardado. Para aplicarlo, quita e instala otra vez la versión.', updateNow: 'Actualizar ahora', updating: 'Descargando el launcher…',
    's.skip': 'Saltar preparación de shaders', reset: 'Recomendado', 'settings.note': 'Son los mismos ajustes que el menú F10 dentro del juego.',
    'news.title': 'Noticias',
    install: 'Instalar', installed: 'Instalada', remove: 'Quitar', notes: 'Notas de la versión', beta: 'BETA', release: 'RELEASE',
    noZip: 'Sin paquete verificable', downloading: 'Descargando', extracting: 'Comprobando y descomprimiendo',
    'chk.game': 'Carpeta del juego', 'chk.tables': 'Tablas de texturas', 'chk.pwsh': 'PowerShell 7', 'chk.runner': 'bash y umu-run (Linux)', 'chk.proton': 'Proton / GE-Proton', 'chk.version': 'Versión instalada',
    noVersion: 'Instala una versión en «Versiones»', started: 'Arrancando el juego… se abre su consola.',
    saved: 'Guardado', updateAvail: 'Hay un launcher nuevo: ', openReleases: 'Abrir descargas', removeAsk: '¿Quitar esta versión instalada?',
    netErr: 'No se pudo contactar con la web del proyecto: ', none: 'No hay versiones en esta lista.',
    latest: 'MÁS RECIENTE', newVersion: 'Hay una versión nueva: ', installNew: 'Instalar', 'settings.exp': 'Modo de prueba (avanzado)', 'exp.none': 'Ninguno (recomendado)', 'settings.expnote': 'Activa un conjunto de opciones de la versión elegida para comparar rendimiento. Déjalo en «Ninguno» para jugar normal.',
  },
  en: {
    'nav.play': 'Play', 'nav.versions': 'Versions', 'nav.settings': 'Settings', 'nav.news': 'News',
    'hero.sub': 'Experimental AMD port', 'play.version': 'Version', 'play.picture': 'Picture', 'play.button': 'PLAY',
    'pic.game': 'As the in-game menu says (F10)', 'pic.1440': '1440p (1080p scene)', 'pic.native': 'Native 1440p', 'pic.fsr': 'Series S + AMD FSR · recommended',
    'pic.s': 'Series S without FSR', 'pic.x': 'Series X (game default)', 'pic.1080fsr': '1440p (1080p scene) + AMD FSR (+FG)',
    'play.quality': 'Image quality', 'q.perf': 'Performance (AMD FSR)', 'q.native': 'Quality (native, fewer FPS)', 'q.native22': 'Quality (FSR Quality, 1/1.5)',
    'play.ultrawide': 'Ultrawide (21:9, 32:9)', 'play.ultrawideAuto': 'Auto: on screens wider than 16:9', 'play.ultrawideOn': 'On: your screen\u2019s shape', 'play.ultrawideOff': 'Off', 'play.ultrawideNote': 'A resolution you pick in the F10 menu is used exactly and wins over the \u201cPicture\u201d one until you change the picture here.',
    'play.vehicleCamera': 'Vehicle camera auto-center', 'play.cameraGame': 'Use the F10 setting', 'play.cameraAuto': 'Automatic', 'play.cameraOn': 'On', 'play.cameraOff': 'Off',
    's.rt': 'Ray tracing', 'play.fg': 'Frame generation', 'fg.fsr': 'AMD FSR 2X', 'fg.xess': 'XeSS', 'fg.off': 'Off', 'settings.rtnote': 'Better light, shadows and reflections; costs about 5 FPS. The first time it prepares its shaders.',
    'settings.rtwins': 'Ray tracing is on: the test mode is not used.', 'settings.rtmissing': 'The chosen version has no ray tracing switch the launcher could turn on.',
    rtPreparing: 'Ray tracing: its shaders are prepared first (this can take a few minutes), then the game starts.',
    'versions.title': 'Versions', 'versions.all': 'All', 'versions.releases': 'Releases', 'versions.betas': 'Betas',
    'versions.installed': 'Installed', 'versions.refresh': 'Refresh', loading: 'Loading…',
    'settings.title': 'Settings', 'settings.folders': 'Folders', 'settings.game': 'Game folder (holding game_scarlett_master.exe)',
    'settings.tables': 'BCPack texture tables (yours, not included)', pick: 'Choose…', findTables: 'Find',
    'tables.copied': 'BCPack tables found and put in place: ', 'tables.ok': 'BCPack tables are fine.', 'tables.invalid': 'That file is not a valid BCPack table file (size or content). Choose your bcpack-tables.bin.', 'tables.missing': 'Your BCPack tables were not found. They do not come with the project (they cannot be redistributed): you need your own bcpack-tables.bin. Leave it in Downloads, Desktop, Documents or the game folder and press Find, or pick it with Choose….',
    'open.game': 'Open game', 'open.versions': 'Open versions', 'open.logs': 'Open logs',
    'settings.picture': 'Picture and textures', 'settings.fsrq': 'AMD FSR quality', 'q.quality': 'Quality', 'q.balanced': 'Balanced',
    'q.performance': 'Performance', 'settings.fg': 'Frame generation (FSR picture). Below 30 real FPS fast things can look double: set it to Off. FSR 4 ML frame generation and driver frame pacing are RX 9000 only (AMD requirement); RX 6000/7000 use FSR 3.1 frame generation, which also works well.', off: 'Off',
    'settings.aniso': 'Texture filtering', 'aniso.game': "The game's own", 'aniso.16': '16x anisotropic',
    'settings.room': 'Room for textures (% of VRAM)',
    'mem.title': 'Memory (VRAM and RAM)', 'mem.auto': 'Automatic VRAM (the game decides; recommended)', 'mem.vram': 'VRAM target (% of the card memory the game may use)', 'mem.risk': 'Above 88 % the card can run out of memory: risk of a game or graphics hang (black screen, driver reset). Use at your own risk.', 'mem.kept': 'Kept fine textures (MB; 0 = automatic, 1024)', 'mem.stream': 'Streaming budget (MB; 0 = the game’s own, can only lower it)', 'mem.inflate': 'RAM for decompressed streaming data (MB; 0 = automatic by your RAM)', 'mem.note': 'Applied when you press PLAY on V2.2 and later. Out-of-range values are not saved.', 'mem.reset': 'Reset memory', 'mem.card': 'Card: {mb} MB of VRAM. If you set it by hand, recommended: {pct} %.', 'mem.cardunknown': 'The card’s VRAM could not be read. Recommended: {pct} %.', 'mem.range': 'Out of range: {min}-{max} MB, or 0 for automatic.',
    'settings.game.h': 'Game', 's.fps': 'FPS at the top', 's.panel': 'Stats panel', 's.full': 'Fullscreen',
    's.mouse': 'Capture the mouse', 's.ime': 'English keyboard', 's.discord': 'Discord Rich Presence',
    's.build': 'Build for your processor', 'build.auto': 'Automatic (recommended)', 'build.zen2': 'AMD Zen 2 or newer', 'build.generic': 'Generic (Intel and older AMD)',
    'build.again': 'Saved. To apply it, remove the version and install it again.', updateNow: 'Update now', updating: 'Downloading the launcher…',
    's.skip': 'Skip shader preparation', reset: 'Recommended', 'settings.note': 'These are the same settings as the in-game F10 menu.',
    'news.title': 'News',
    install: 'Install', installed: 'Installed', remove: 'Remove', notes: 'Release notes', beta: 'BETA', release: 'RELEASE',
    noZip: 'No verifiable package', downloading: 'Downloading', extracting: 'Checking and extracting',
    'chk.game': 'Game folder', 'chk.tables': 'Texture tables', 'chk.pwsh': 'PowerShell 7', 'chk.runner': 'bash and umu-run (Linux)', 'chk.proton': 'Proton / GE-Proton', 'chk.version': 'Installed version',
    noVersion: 'Install a version in "Versions"', started: 'Starting the game… its console opens.',
    saved: 'Saved', updateAvail: 'A new launcher is available: ', openReleases: 'Open downloads', removeAsk: 'Remove this installed version?',
    netErr: 'Could not reach the project web: ', none: 'No versions in this list.',
    latest: 'LATEST', newVersion: 'A newer version is available: ', installNew: 'Install', 'settings.exp': 'Test mode (advanced)', 'exp.none': 'None (recommended)', 'settings.expnote': 'Turns on a set of options of the chosen version to compare performance. Leave it on None to play normally.',
  },
};
// Launcher 0.1.5: profiles, auto-preparation, PC analysis, FPS summary and comparison, report, free space.
Object.assign(STRINGS.es, {
  'nav.pc': 'Mi PC', 'nav.perf': 'Rendimiento', 'nav.web': 'Web del proyecto', 'mods.repo': 'Repositorio', close: 'Cerrar', yes: 'Sí', no: 'No', unknown: 'No se sabe',
  'profile.label': 'Perfil', 'profile.apply': 'Aplicar', 'profile.save': 'Guardar actual…', 'profile.ok': 'Guardar', 'profile.delete': 'Borrar',
  'prof.quality': 'Calidad', 'prof.performance': 'Rendimiento', 'prof.rt-pretty': 'RT bonito', 'profile.ask': 'Nombre del perfil (guarda imagen, FSR, generación, filtrado, texturas, ray tracing, calidad de imagen y HDR):',
  'profile.applied': 'Perfil aplicado', 'profile.builtin': 'Los perfiles del launcher no se borran.', rollback: '↩ Jugar la anterior: ',
  'nav.saves': 'Partidas', 'prep.compiling': 'Compilando pipelines (la parte larga): ', 'prep.cancel': 'Cancelar', 'prep.skip': 'Jugar sin esperar',
  'prep.cancelled': 'Preparación parada. Lo ya hecho se conserva y la próxima vez sigue desde ahí.', 'prep.anyway': 'Puedes jugar sin preparar: habrá más tirones mientras compila.',
  'defaults.given': 'Nuevo ajuste por defecto: imagen Series S + FSR (o la tuya con FSR) y generación de fotogramas 2X. Puedes cambiarlo cuando quieras.',
  'pre.fsr': 'Faltan los archivos de AMD FSR: sin ellos no hay FSR ni generación de fotogramas. ¿Descargarlos ahora desde la web del proyecto, git.victorybogdy.com (se comprueba el SHA-256)? Si cancelas, el juego empieza sin FSR.',
  'pre.fgpic': 'La generación de fotogramas está en 2X, pero la imagen elegida no usa FSR y no se activará. ¿Cambiar la imagen a Series S + FSR? Si cancelas, el juego empieza con tu imagen y sin generación de fotogramas.',
  'pre.d3d12': 'Tu Windows 10 no llega a Shader Model 6.6 y el juego no puede dibujar. ¿Descargar D3D12Core.dll 1.614 de Microsoft (NuGet) en la carpeta de esta versión? Los archivos de Windows no se tocan.',
  'pre.d3d12.no': 'Sin ese archivo lo más probable es que el juego falle. ¿Continuar de todos modos?',
  'pre.rtretry': 'No se pudieron descargar los componentes que el juego necesita (no se puede jugar sin ellos). ¿Reintentar? ', 'pre.rtblock': 'JUGAR bloqueado: faltan componentes del juego. Revisa tu conexión y vuelve a pulsar JUGAR.',
  'pre.fetching': 'Descargando y comprobando...', 'pre.fetched': 'Instalado y comprobado', 'pre.fetchfail': 'No se pudo instalar. ¿Empezar sin ello? ', 'pre.rtfail': 'No se pudieron descargar las DLL de AMD/Microsoft (revisa la conexión): ',
  'pre.vcruntime': 'Falta Microsoft Visual C++ 2015-2022 x64: instálalo desde la web de Microsoft y vuelve a probar. ¿Continuar de todos modos?',
  'pre.cpu': 'Esta versión está compilada para AMD Zen 2 o superior y tu procesador no tiene todas sus instrucciones: puede cerrarse. Si la versión ofrece ZIP genérico, desinstálala y vuelve a instalarla. ¿Continuar de todos modos?',
  'saves.title': 'Partidas', 'saves.over': 'Empezar de cero', 'saves.now': 'En el juego ahora', 'saves.copies': 'Copias guardadas', 'saves.keep': 'Guardar copia',
  'saves.note': 'Cierra el juego antes de cambiar algo. Antes de cada cambio se guarda una copia automática de todo (se conservan las 10 últimas); tus copias con nombre no se borran solas.',
  'saves.slot': 'Partida ', 'saves.none': 'No hay partidas guardadas.', 'saves.nocopies': 'Todavía no hay copias.', 'saves.use': 'Usar esta', 'saves.delete': 'Borrar', 'saves.name': 'Mi partida', 'saves.slots': ' partida(s)', 'saves.auto': 'Automática', 'saves.done': 'Hecho',
  'saves.askOver': '¿Empezar la historia de cero? Se quitan las partidas y el perfil del jugador (los ajustes del juego se quedan). Antes se guarda una copia.',
  'saves.importedName': 'Importada: ', 'saves.importDir': 'Importar carpeta…', 'saves.importZip': 'Importar .zip…', 'saves.play': 'Jugar con esta', 'saves.imported': 'Partida importada a tus copias.',
  'saves.importNote': 'Trae partidas de otro PC o de un amigo: elige su carpeta saves (o la que tenga carpetas SARC0001~…) o un .zip. Se guardan como una copia más y tus ajustes del juego se conservan; tus partidas actuales no se tocan hasta que eliges «Usar esta» o «Jugar con esta».',
  'saves.askImportPlay': 'Partida importada. ¿Jugar ahora con ella? Sustituye a las partidas actuales, que antes se guardan.',
  'saves.askPlay': '¿Jugar con esta copia? Sustituye a las partidas actuales (antes se guardan) y arranca el juego.',
  'saves.askSlot': '¿Borrar esta partida? Antes se guarda una copia automática.', 'saves.askUse': '¿Jugar con esta copia? Sustituye a las partidas actuales, que antes se guardan.', 'saves.askCopy': '¿Borrar esta copia para siempre? No se puede deshacer.',
  'prep.start': 'Preparando shaders y pipelines de este modo (solo la primera vez)…', 'prep.shaders': 'Preparando shaders: ', 'prep.pipelines': 'Preparando pipelines: ',
  'prep.translating': 'Traduciendo shaders · ', 'prep.making': 'Preparando los pipelines de esta versión (los que ya creó el juego): ', 'prep.of': ' de ', 'prep.eta': ' · quedan ~', 'prep.done': 'Preparado. Arrancando…', 'prep.fail': 'La preparación falló: ',
  'pc.title': 'Analizar mi PC', 'pc.analyse': 'Analizar', 'pc.note': 'Se lee con las herramientas de Windows (DXGI, D3D12, registro). Nada sale de tu PC.',
  'pc.hw': 'Tu equipo', 'pc.rec': 'Recomendado para tu PC', 'pc.check': 'Comprobación del sistema', 'pc.none': 'Pulsa «Analizar».', 'pc.apply': 'Aplicar',
  'pc.analysing': 'Analizando…', 'pc.applied': 'Recomendación aplicada (el ray tracing queda como lo tenías).',
  'f.cpu': 'Procesador', 'f.gpu': 'Gráfica', 'f.driver': 'Driver', 'f.ram': 'RAM', 'f.screen': 'Pantalla', 'f.rebar': 'Resizable BAR / SAM',
  'f.hags': 'Programación de GPU acelerada por hardware', 'f.gamemode': 'Modo Juego', 'f.disk': 'Espacio libre (versiones y cachés)', 'f.win': 'Windows',
  'item.picture': 'Imagen', 'item.fsr': 'Calidad AMD FSR', 'item.framegen': 'Generación de fotogramas', 'item.rt': 'Ray tracing', 'item.room': 'Espacio para texturas',
  'rt.off': 'Apagado', 'why.picture.s': 'Series S + FSR es lo que mejor va medido en el PC de pruebas (6 núcleos): el procesador manda, y la escena de Series S le pide menos.',
  'why.picture.x': 'Tienes {cores} núcleos y {vram} GB de VRAM, más que el PC de pruebas: puedes probar la escena de Series X (1080p + FSR a 1440p). Si va peor, vuelve a Series S + FSR.',
  'why.fsr.quality': 'Con {vram} GB de VRAM «Calidad» se ve mejor y apenas cuesta: el límite es el procesador.', 'why.fsr.balanced': 'Con {vram} GB de VRAM, «Equilibrado» deja más memoria para las texturas.',
  'why.fg.on': 'La generación x2 dobla los fotogramas que ves; medido en el PC de pruebas, es lo recomendado.', 'why.fg.cpu': 'Con {cores} núcleos el procesador es el límite: la generación x2 ayuda mucho a que se vea fluido.',
  'why.fg.vram': 'Con {vram} GB de VRAM la generación de fotogramas quitaría memoria a las texturas: mejor apagada.',
  'why.rt.optional': 'Opcional: con {vram} GB puedes activarlo en Ajustes para mejor luz y reflejos, cuesta unos 5 FPS.', 'why.rt.tight': 'Con {vram} GB va justo: pruébalo solo si te sobra rendimiento.',
  'why.rt.no': 'Con menos de 8 GB de VRAM el ray tracing no cabe junto a las texturas: déjalo apagado.',
  'why.room.full': '80 % de la VRAM para texturas, lo medido con 16 GB.', 'why.room.low': 'Con {vram} GB se deja más VRAM libre para el resto (menos tirones y cierres).',
  'note.cpu.limit': 'Tu procesador tiene {cores} núcleos: el juego estará limitado por la CPU (menos FPS reales). Cierra otros programas mientras juegas.',
  'note.ram.low': 'Tienes {ram} GB de RAM: con menos de 16 GB puede haber tirones y cierres. Cierra el navegador y otros programas.',
  'note.vram.unknown': 'No se pudo leer tu VRAM: la recomendación es prudente.',
  'chk2.driver': 'Driver de la gráfica', 'chk2.rebar': 'Resizable BAR / SAM', 'chk2.hags': 'Programación de GPU acelerada por hardware', 'chk2.gamemode': 'Modo Juego de Windows',
  'chk2.disk': 'Espacio en disco (30 GB o más)', 'chk2.tables': 'Tablas BCPack',
  'fix.driver': 'Tu driver es anterior a 2025. Instala el último: AMD Software: Adrenalin Edition (amd.com/support).',
  'fix.rebar': 'Parece desactivado (o Windows no lo informa). Actívalo en la BIOS: «Above 4G Decoding» y «Re-Size BAR Support» (en AMD: Smart Access Memory).',
  'fix.hags': 'Actívalo en Configuración → Sistema → Pantalla → Gráficos → Cambiar configuración de gráficos predeterminada, y reinicia.',
  'fix.gamemode': 'Actívalo en Configuración → Juegos → Modo de juego.', 'fix.disk': 'Libera espacio (abajo en Ajustes → Liberar espacio, o en Windows): las versiones y la caché de shaders necesitan sitio.',
  'fix.tables': 'Falta tu archivo bcpack-tables.bin: en Ajustes pulsa «Buscar» o «Elegir…». No viene con el proyecto.',
  'perf.title': 'Rendimiento', 'perf.view': 'Ver informe', 'perf.copy': 'Copiar', 'perf.issue': 'Abrir incidencia en la web del proyecto', 'perf.compare': 'Comparar instalaciones',
  'perf.note': 'Medido con el registro del propio juego al cerrarlo: FPS reales (mediana de ventanas de 5 s). «Escenas ligeras» = pocas llamadas de dibujo por fotograma (cinemáticas y planos cerrados). El informe no lleva tu nombre, rutas ni identificadores, y nada se envía solo.',
  'perf.none': 'Aún no hay partidas medidas: juega desde el launcher y, al cerrar el juego, aparece aquí.', 'perf.last': 'Última partida', copied: 'Copiado',
  'perf.noSession': 'Aún no hay ninguna partida: juega unos minutos con esta versión y el informe llevará las cifras.',
  'perf.issueNote': 'Se abre la web del proyecto con el informe ya escrito: revísalo y envíalo tú si quieres.',
  'col.version': 'Versión', 'col.mode': 'Modo', 'col.sessions': 'Partidas', 'col.light': 'Escenas ligeras', 'col.world': 'Mundo', 'col.all': 'Todo', 'col.long': '>100 ms', 'col.errors': 'Errores',
  'win.min': 'Minimizar', 'win.max': 'Maximizar', 'win.close': 'Cerrar',
  'fps.title': 'Resumen de la partida', 'fps.light': 'FPS reales en escenas ligeras (cinemáticas)', 'fps.world': 'FPS reales en el mundo', 'fps.all': 'FPS reales (todo lo jugado)',
  'fps.long': 'Fotogramas de más de 100 ms', 'fps.errors': 'Errores en el registro', 'fps.minutes': 'Minutos medidos', 'fps.nodata': 'No se encontraron medidas en el registro (¿partida muy corta?).',
  'clean.title': 'Liberar espacio', 'clean.note': 'Solo lo que puso el launcher: versiones no elegidas, descargas a medias y registros de más de 30 días. Nunca las cachés de shaders.',
  'clean.scan': 'Buscar', 'clean.delete': 'Borrar lo marcado', 'clean.ask': '¿Borrar lo marcado? No se puede deshacer.', 'clean.freed': 'Liberado: ', 'clean.empty': 'Nada que liberar.',
  'kind.version': 'Versión no elegida', 'kind.partial': 'Descarga a medias', 'kind.logs': 'registros de más de 30 días',
});
Object.assign(STRINGS.en, {
  'nav.pc': 'My PC', 'nav.perf': 'Performance', 'nav.web': 'Project web', 'mods.repo': 'Repository', close: 'Close', yes: 'Yes', no: 'No', unknown: 'Unknown',
  'profile.label': 'Profile', 'profile.apply': 'Apply', 'profile.save': 'Save current…', 'profile.ok': 'Save', 'profile.delete': 'Delete',
  'prof.quality': 'Quality', 'prof.performance': 'Performance', 'prof.rt-pretty': 'Pretty RT', 'profile.ask': 'Profile name (keeps picture, FSR, frame generation, filtering, textures, ray tracing, image quality and HDR):',
  'profile.applied': 'Profile applied', 'profile.builtin': "The launcher's own profiles cannot be deleted.", rollback: '↩ Play the previous one: ',
  'nav.saves': 'Saved games', 'prep.compiling': 'Compiling pipelines (the long part): ', 'prep.cancel': 'Cancel', 'prep.skip': 'Play without waiting',
  'prep.cancelled': 'Preparation stopped. What was done is kept and the next time goes on from there.', 'prep.anyway': 'You can play without preparing: expect more stutters while it compiles.',
  'defaults.given': 'New default: Series S + FSR picture (or your own FSR picture) and 2X frame generation. You can change it whenever you like.',
  'pre.fsr': "AMD's FSR files are missing: without them there is no FSR and no frame generation. Download them now from the project web, git.victorybogdy.com (SHA-256 checked)? Cancel starts the game without FSR.",
  'pre.fgpic': 'Frame generation is set to 2X, but the chosen picture does not use FSR, so it will not turn on. Change the picture to Series S + FSR? Cancel starts with your picture and no frame generation.',
  'pre.d3d12': "Your Windows 10 stops below Shader Model 6.6 and the game cannot draw. Download Microsoft's D3D12Core.dll 1.614 (NuGet) into this version's folder? Windows' own files are not touched.",
  'pre.d3d12.no': 'Without that file the game will most likely fail. Continue anyway?',
  'pre.rtretry': 'The components the game needs could not be downloaded (it cannot be played without them). Retry? ', 'pre.rtblock': 'PLAY blocked: game components are missing. Check your connection and press PLAY again.',
  'pre.fetching': 'Downloading and checking...', 'pre.fetched': 'Installed and checked', 'pre.fetchfail': 'It could not be installed. Start without it? ', 'pre.rtfail': 'The AMD/Microsoft DLLs could not be downloaded (check the connection): ',
  'pre.vcruntime': 'Microsoft Visual C++ 2015-2022 x64 is missing: install it from Microsoft and try again. Continue anyway?',
  'pre.cpu': 'This version is built for AMD Zen 2 or newer and your processor lacks some of its instructions: it may crash. If the version offers a generic ZIP, remove it and install it again. Continue anyway?',
  'saves.title': 'Saved games', 'saves.over': 'Start from zero', 'saves.now': 'In the game now', 'saves.copies': 'Kept copies', 'saves.keep': 'Keep a copy',
  'saves.note': 'Close the game before changing anything. Every change first keeps an automatic copy of everything (the last 10 stay); your own named copies are never removed on their own.',
  'saves.slot': 'Saved game ', 'saves.none': 'There are no saved games.', 'saves.nocopies': 'No copies yet.', 'saves.use': 'Use this one', 'saves.delete': 'Delete', 'saves.name': 'My game', 'saves.slots': ' saved game(s)', 'saves.auto': 'Automatic', 'saves.done': 'Done',
  'saves.askOver': "Start the story from zero? The saved games and the player profile are taken away (the game's settings stay). A copy is kept first.",
  'saves.importedName': 'Imported: ', 'saves.importDir': 'Import folder…', 'saves.importZip': 'Import .zip…', 'saves.play': 'Play with this', 'saves.imported': 'Saved game imported into your copies.',
  'saves.importNote': "Bring saved games from another PC or a friend: choose their saves folder (or one holding SARC0001~… folders) or a .zip. They are kept as one more copy and your game settings stay; your current saved games are not touched until you choose “Use this one” or “Play with this”.",
  'saves.askImportPlay': 'Saved game imported. Play with it now? It replaces the current saved games, which are kept first.',
  'saves.askPlay': 'Play with this copy? It replaces the current saved games (kept first) and starts the game.',
  'saves.askSlot': 'Delete this saved game? An automatic copy is kept first.', 'saves.askUse': 'Play with this copy? It replaces the current saved games, which are kept first.', 'saves.askCopy': 'Delete this copy for good? This cannot be undone.',
  'prep.start': "Preparing this mode's shaders and pipelines (first time only)…", 'prep.shaders': 'Preparing shaders: ', 'prep.pipelines': 'Preparing pipelines: ',
  'prep.translating': 'Translating shaders · ', 'prep.making': "Preparing this version's pipelines (the ones the game made before): ", 'prep.of': ' of ', 'prep.eta': ' · about ', 'prep.done': 'Prepared. Starting…', 'prep.fail': 'The preparation failed: ',
  'pc.title': 'Analyse my PC', 'pc.analyse': 'Analyse', 'pc.note': "Read with Windows' own tools (DXGI, D3D12, registry). Nothing leaves your PC.",
  'pc.hw': 'Your PC', 'pc.rec': 'Recommended for your PC', 'pc.check': 'System check', 'pc.none': 'Press Analyse.', 'pc.apply': 'Apply',
  'pc.analysing': 'Analysing…', 'pc.applied': 'Recommendation applied (ray tracing stays as you had it).',
  'f.cpu': 'Processor', 'f.gpu': 'Graphics card', 'f.driver': 'Driver', 'f.ram': 'RAM', 'f.screen': 'Display', 'f.rebar': 'Resizable BAR / SAM',
  'f.hags': 'Hardware-accelerated GPU scheduling', 'f.gamemode': 'Game Mode', 'f.disk': 'Free space (versions and caches)', 'f.win': 'Windows',
  'item.picture': 'Picture', 'item.fsr': 'AMD FSR quality', 'item.framegen': 'Frame generation', 'item.rt': 'Ray tracing', 'item.room': 'Room for textures',
  'rt.off': 'Off', 'why.picture.s': 'Series S + FSR measured best on the test PC (6 cores): the processor is the limit, and the Series S scene asks less of it.',
  'why.picture.x': 'You have {cores} cores and {vram} GB of VRAM, more than the test PC: you can try the Series X scene (1080p + FSR to 1440p). If it runs worse, go back to Series S + FSR.',
  'why.fsr.quality': 'With {vram} GB of VRAM, Quality looks better and costs little: the processor is the limit.', 'why.fsr.balanced': 'With {vram} GB of VRAM, Balanced leaves more memory for textures.',
  'why.fg.on': 'Frame generation x2 doubles the frames you see; measured on the test PC, it is the recommended choice.', 'why.fg.cpu': 'With {cores} cores the processor is the limit: frame generation x2 helps a lot to make it look smooth.',
  'why.fg.vram': 'With {vram} GB of VRAM frame generation would take memory from textures: better off.',
  'why.rt.optional': 'Optional: with {vram} GB you can turn it on in Settings for better light and reflections, for about 5 FPS.', 'why.rt.tight': 'With {vram} GB it is tight: try it only if you have performance to spare.',
  'why.rt.no': 'With less than 8 GB of VRAM ray tracing does not fit next to the textures: leave it off.',
  'why.room.full': '80 % of VRAM for textures, as measured with 16 GB.', 'why.room.low': 'With {vram} GB more VRAM is left free for the rest (fewer stutters and crashes).',
  'note.cpu.limit': 'Your processor has {cores} cores: the game will be CPU-limited (fewer real FPS). Close other programs while playing.',
  'note.ram.low': 'You have {ram} GB of RAM: below 16 GB there can be stutters and crashes. Close the browser and other programs.',
  'note.vram.unknown': 'Your VRAM could not be read: the recommendation is cautious.',
  'chk2.driver': 'Graphics driver', 'chk2.rebar': 'Resizable BAR / SAM', 'chk2.hags': 'Hardware-accelerated GPU scheduling', 'chk2.gamemode': 'Windows Game Mode',
  'chk2.disk': 'Disk space (30 GB or more)', 'chk2.tables': 'BCPack tables',
  'fix.driver': 'Your driver is from before 2025. Install the latest: AMD Software: Adrenalin Edition (amd.com/support).',
  'fix.rebar': 'It looks off (or Windows does not report it). Turn it on in the BIOS: "Above 4G Decoding" and "Re-Size BAR Support" (AMD: Smart Access Memory).',
  'fix.hags': 'Turn it on in Settings → System → Display → Graphics → Change default graphics settings, then restart.',
  'fix.gamemode': 'Turn it on in Settings → Gaming → Game Mode.', 'fix.disk': 'Free some space (Settings → Free space below, or in Windows): versions and the shader cache need room.',
  'fix.tables': 'Your bcpack-tables.bin is missing: in Settings press Find or Choose…. It does not come with the project.',
  'perf.title': 'Performance', 'perf.view': 'View report', 'perf.copy': 'Copy', 'perf.issue': 'Open an issue on the project web', 'perf.compare': 'Compare installations',
  'perf.note': "Measured from the game's own log when it closes: real FPS (median of 5-second windows). Light scenes = few draws per frame (cutscenes and close shots). The report has no name, paths or identifiers, and nothing is sent by itself.",
  'perf.none': 'No measured sessions yet: play from the launcher and, when the game closes, it shows here.', 'perf.last': 'Last session', copied: 'Copied',
  'perf.noSession': 'Nothing played yet: play a few minutes with this version and the report will carry the numbers.',
  'perf.issueNote': 'The project web opens with the report already written: check it and submit it yourself if you want.',
  'col.version': 'Version', 'col.mode': 'Mode', 'col.sessions': 'Sessions', 'col.light': 'Light scenes', 'col.world': 'World', 'col.all': 'All', 'col.long': '>100 ms', 'col.errors': 'Errors',
  'win.min': 'Minimize', 'win.max': 'Maximize', 'win.close': 'Close',
  'fps.title': 'Session summary', 'fps.light': 'Real FPS in light scenes (cutscenes)', 'fps.world': 'Real FPS in the world', 'fps.all': 'Real FPS (all played)',
  'fps.long': 'Frames over 100 ms', 'fps.errors': 'Errors in the log', 'fps.minutes': 'Minutes measured', 'fps.nodata': 'No measurements were found in the log (a very short session?).',
  'clean.title': 'Free space', 'clean.note': 'Only what the launcher put there: versions not chosen, unfinished downloads and logs older than 30 days. Never the shader caches.',
  'clean.scan': 'Find', 'clean.delete': 'Delete the ticked ones', 'clean.ask': 'Delete the ticked items? This cannot be undone.', 'clean.freed': 'Freed: ', 'clean.empty': 'Nothing to free.',
  'kind.version': 'Version not chosen', 'kind.partial': 'Unfinished download', 'kind.logs': 'logs older than 30 days',
});
// Brazilian Portuguese: a separate, explicit catalog. Every key in the Spanish
// catalog is translated below or in the PT-BR extensions further down this file.
STRINGS.pt = {
  'nav.play':'Jogar', 'nav.versions':'Versões', 'nav.settings':'Configurações', 'nav.news':'Notícias',
  'hero.sub':'Port experimental para AMD', 'play.version':'Versão', 'play.picture':'Imagem', 'play.button':'JOGAR',
  'pic.game':'Como no menu do jogo (F10)', 'pic.1440':'1440p (cena em 1080p)', 'pic.native':'1440p nativo', 'pic.fsr':'Series S + AMD FSR · recomendado',
  'play.quality':'Qualidade de imagem', 'q.perf':'Desempenho (AMD FSR)', 'q.native':'Qualidade (nativa, menos FPS)',
  'play.fg':'Geração de quadros', 'fg.fsr':'AMD FSR 2X', 'fg.xess':'XeSS', 'fg.off':'Desativada',
  'versions.title':'Versões', 'versions.all':'Todas', 'versions.releases':'Versões estáveis', 'versions.betas':'Betas',
  'versions.installed':'Instaladas', 'versions.refresh':'Atualizar', loading:'Carregando…',
  'settings.title':'Configurações', 'settings.folders':'Pastas', 'settings.game':'Pasta do jogo (com game_scarlett_master.exe)',
  'settings.picture':'Imagem e texturas', 'settings.fsrq':'Qualidade AMD FSR', 'q.quality':'Qualidade', 'q.balanced':'Equilibrado',
  'q.performance':'Desempenho', 'settings.fg':'Geração de quadros (imagem com FSR). Abaixo de 30 FPS reais, o movimento pode parecer duplicado: desative.',
  off:'Desativada', 'settings.aniso':'Filtragem de texturas', 'aniso.game':'A do jogo', 'aniso.16':'Anisotrópica 16x',
  'settings.game.h':'Jogo', 's.fps':'FPS no topo', 's.panel':'Painel de estatísticas', 's.full':'Tela cheia',
  's.mouse':'Capturar mouse', 's.ime':'Teclado em inglês', 's.discord':'Presença no Discord',
  's.build':'Compilação para seu processador', 'build.auto':'Automática (recomendado)', 'build.zen2':'AMD Zen 2 ou mais recente', 'build.generic':'Genérica (Intel e AMD mais antigos)',
  'build.again':'Salvo. Para aplicar, remova e instale a versão novamente.', updateNow:'Atualizar agora', updating:'Baixando o launcher…',
  's.skip':'Pular preparação dos shaders', reset:'Recomendado', 'settings.note':'São as mesmas configurações do menu F1 dentro do jogo.',
  'news.title':'Notícias', install:'Instalar', installed:'Instalada', remove:'Remover', notes:'Notas da versão', beta:'BETA', release:'ESTÁVEL',
  noZip:'Sem pacote verificável', downloading:'Baixando', extracting:'Verificando e extraindo',
  'chk.game':'Pasta do jogo', 'chk.tables':'Tabelas de texturas', 'chk.pwsh':'PowerShell 7', 'chk.runner':'bash e umu-run (Linux)', 'chk.proton':'Proton / GE-Proton', 'chk.version':'Versão instalada',
  noVersion:'Instale uma versão em “Versões”', started:'Iniciando o jogo… o console será aberto.', saved:'Salvo',
  updateAvail:'Há uma nova versão do launcher: ', openReleases:'Abrir downloads', removeAsk:'Remover esta versão instalada?',
  netErr:'Não foi possível acessar o site do projeto: ', none:'Não há versões nesta lista.', latest:'MAIS RECENTE', newVersion:'Há uma nova versão: ', installNew:'Instalar',
  'settings.exp':'Modo de teste (avançado)', 'exp.none':'Nenhum (recomendado)', 'settings.expnote':'Ativa um conjunto de opções da versão escolhida para comparar o desempenho. Deixe em “Nenhum” para jogar normalmente.',
  'win.min':'Minimizar', 'win.max':'Maximizar', 'win.close':'Fechar',
  'fps.title':'Resumo da sessão', 'fps.light':'FPS reais em cenas leves (cutscenes)', 'fps.world':'FPS reais no mundo', 'fps.all':'FPS reais (todas as sessões)',
  'fps.long':'Quadros acima de 100 ms', 'fps.errors':'Erros no registro', 'fps.minutes':'Minutos medidos',
  'clean.title':'Espaço livre', 'clean.note':'Somente arquivos criados pelo launcher: versões não escolhidas, downloads incompletos e registros com mais de 30 dias. Os caches de shaders nunca são removidos.',
  'clean.scan':'Verificar', 'clean.delete':'Excluir os itens selecionados', 'clean.ask':'Excluir os itens selecionados? Esta ação não pode ser desfeita.', 'clean.freed':'Liberado: ', 'clean.empty':'Nada para liberar.',
  'f10.k.language':'Idioma do menu F10', 'f10.v.en':'Inglês', 'f10.v.es':'Espanhol', 'f10.v.pt':'Português (Brasil)',
  // Tradução complementar PT-BR — navegação, telas secundárias e diálogos.
  'nav.saves':'Salvamentos', 'nav.storage':'Armazenamento', 'nav.pc':'Meu PC', 'nav.perf':'Desempenho', 'nav.mods':'Mods', 'nav.mobile':'Celular',
  'hero.tagline':'Port experimental para PC, otimizado para placas de vídeo AMD.', 'dc.sub':'Participe da comunidade', 'nv.sub':'VIctory Suspect · para placas NVIDIA',
  'kofi.title':'Pague um café', 'kofi.sub':'Apoie o projeto no Ko-fi', 'xmas.ribbon':'Feliz Natal e um próspero Ano Novo!', 'xmas.splash':'Feliz Natal!',
  'cap.none':'Nenhum', 'cap.own':'Personalizado', 'close':'Fechar', 'findTables':'Localizar', 'pick':'Escolher…', 'off':'Desativado',
  'f10.title':'Configurações do menu F10', 'f10.note':'Estas opções são aplicadas pelo menu do jogo. Algumas alterações exigem reiniciar o jogo.', 'f10.reset':'Restaurar padrões',
  'fg.needsUpscaler':'A geração de quadros exige um modo de imagem com upscaling ativado.',
  'fsrver.31':'FSR 3.1', 'fsrver.4':'FSR 4', 'fsrver.auto':'Automático (mais recente)',
  'g.input':'Entrada', 'g.look':'Visual', 'g.other':'Outros', 'g.perf':'Desempenho', 'g.picture':'Imagem',
  'gpu.suspect':'Placa de vídeo não reconhecida ou não compatível.', 'hdr.off':'Desativado', 'hdr.on':'Ativado', 'hdr.windowsOff':'HDR desativado no Windows',
  'install.default':'Instalação padrão', 'install.label':'Opções de instalação', 'install.note':'Escolha as opções desejadas antes de instalar.',
  'interior.game':'Padrão do jogo', 'interior.high':'Alto', 'interior.low':'Baixo', 'interior.medium':'Médio',
  'key.a':'Tecla A', 'key.b':'Tecla B', 'key.back':'Voltar', 'key.enter':'Enter', 'key.space':'Espaço', 'key.x':'Tecla X', 'key.xdef':'Padrão X', 'key.y':'Tecla Y', 'key.ydef':'Padrão Y',
  'last.button':'Ver resumo', 'last.title':'Última sessão',
  'lvl.shadows':'Sombras locais limpas (RX 9000)', 'lvl.shadowsnote':'Reduz sombras em blocos em ambientes internos; as sombras das luminárias terão menos detalhes.',
  'mem.auto':'VRAM automática (decisão do jogo; recomendado)', 'mem.inflate':'RAM para dados de streaming descompactados (MB; 0 = automático)', 'mem.kept':'Texturas detalhadas mantidas (MB; 0 = automático)', 'mem.note':'Aplicado ao clicar em JOGAR. Valores fora do intervalo não são salvos.', 'mem.reset':'Redefinir memória', 'mem.risk':'Acima de 88%, a placa pode ficar sem memória e causar travamentos ou reinicialização do driver.', 'mem.stream':'Orçamento de streaming (MB; 0 = padrão do jogo)', 'mem.title':'Memória (VRAM e RAM)', 'mem.vram':'Limite de VRAM (% da memória da placa disponível para o jogo)',
  'm.title':'Menu', 'm.intro':'Configurações e atalhos do menu.', 'm.check':'Verificar', 'm.fps.h':'Contador de FPS', 'm.fps.p':'Exibe a taxa de quadros durante o jogo.', 'm.go.h':'Iniciar', 'm.go.p':'Inicie o jogo para aplicar as configurações.', 'm.add.h':'Adicionar', 'm.add.p':'Adicionar um item à lista.', 'm.away.h':'Ausente', 'm.away.p':'Nenhum item disponível.', 'm.moon.h':'Modo noturno', 'm.moon.p':'Ativa o tema escuro.', 'm.sun.h':'Modo claro', 'm.sun.p':'Ativa o tema claro.', 'm.pad.h':'Controle', 'm.pad.p':'Configurações do controle.', 'm.pin.h':'Fixar', 'm.pin.p':'Manter esta janela visível.', 'm.touch.h':'Toque', 'm.touch.p':'Opções de toque.', 'm.pad.b':'Configurar controle', 'm.pin.b':'Fixar janela', 'm.add.b':'Adicionar item', 'm.moon.b':'Modo noturno', 'm.sun.b':'Modo claro',
  'mods.title':'Mods', 'mods.intro':'Mods opcionais. Eles ficam desativados por padrão.', 'mods.choice':'Escolha o mod que deseja instalar.', 'mods.credits':'Créditos', 'mods.credits.p':'Agradecimentos aos autores e colaboradores.', 'mods.install':'Instalar mod', 'mods.menu':'Menu Bogdy', 'mods.off.name':'Desativado', 'mods.repo':'Repositório', 'mods.uninstall':'Desinstalar', 'mods.warn':'Use por sua conta e risco.', 'mods.bogdy.by':'Por Bogdy', 'mods.lic.bogdy':'Licença do Bogdy',
  'pc.analyse':'Analisar PC', 'pc.apply':'Aplicar', 'pc.check':'Verificar', 'pc.hw':'Hardware', 'pc.none':'Nenhuma informação disponível.', 'pc.note':'As recomendações são estimativas e podem não refletir o desempenho real.', 'pc.rec':'Recomendação', 'pc.title':'Meu PC', 'pc.unmeasured':'Ainda não medido',
  'perf.compare':'Comparar', 'perf.copy':'Copiar', 'perf.issue':'Relatar problema', 'perf.note':'Os dados são coletados durante as sessões de jogo.', 'perf.title':'Desempenho', 'perf.view':'Visualizar',
  'pic.1080fsr':'1440p (cena em 1080p) + AMD FSR (+FG)', 'pic.s':'Series S sem FSR', 'pic.x':'Series X (padrão do jogo)',
  'play.amdDefault':'Padrão', 'play.amdNitidez':'Nitidez', 'play.amdProfile':'Perfil AMD', 'play.amdProfileNote':'Texturas mais nítidas, com a reverberação de convolução desativada. Se o volume do telefone ficar baixo nas chamadas, experimente o perfil Padrão.',
  'play.cameraAuto':'Automático', 'play.cameraGame':'Usar configuração do F1', 'play.cameraOff':'Desativado', 'play.cameraOn':'Ativado', 'play.ultrawide':'Ultrawide (21:9, 32:9)', 'play.ultrawideAuto':'Automático: em telas mais largas que 16:9', 'play.ultrawideNote':'A resolução escolhida no menu F10 será usada exatamente e terá prioridade sobre a opção Imagem até você alterá-la aqui.', 'play.ultrawideOff':'Não', 'play.ultrawideOn':'Sim: proporção da sua tela', 'play.vehicleCamera':'Centralização automática da câmera do veículo',
  'prep.cancel':'Cancelar', 'prep.skip':'Iniciar sem aguardar', 'profile.apply':'Aplicar perfil', 'profile.delete':'Excluir perfil', 'profile.label':'Nome do perfil', 'profile.ok':'Salvar', 'profile.own':'Personalizado', 'profile.save':'Salvar perfil',
  'rep.copy':'Copiar caminho', 'rep.crashbtn':'Relatar travamento', 'rep.dump':'Incluir arquivo de despejo do travamento (pode ocupar alguns MB; sem dados pessoais)', 'rep.folder':'Abrir pasta do relatório', 'rep.help':'Anexe o ZIP ao relato. É necessária uma conta gratuita no site do projeto.', 'rep.issue':'Abrir relato no site do projeto', 'rep.k.bug':'Outro problema', 'rep.k.crash':'Travamento / fechamento', 'rep.k.perf':'Desempenho', 'rep.kind':'Tipo de problema', 'rep.note':'O que aconteceu (opcional)', 'rep.problem':'Relatar este problema', 'rep.step1':'Etapa 1: criar o relatório', 'rep.step2':'Etapa 2: abrir o relato', 'rep.title':'Relatar um problema', 'report.zip':'Criar relatório (ZIP)',
  's.autoupd':'Atualizar o launcher automaticamente', 's.autoupdnote':'Ao abrir e periodicamente, verifica se há uma nova versão no site do projeto. Instala somente versões estáveis com SHA-256 válido. Se a atualização falhar, tenta restaurar a versão anterior.', 's.cap':'Limite', 's.closeplay':'Fechar o launcher ao iniciar o jogo', 's.closeplaynote':'Assim, o launcher não consome recursos enquanto você joga. Ao abri-lo novamente, você verá o resumo de FPS da sessão. Se o jogo não iniciar, o launcher permanecerá aberto e informará o motivo.', 's.fsrver':'Versão do FSR', 's.fx':'Efeitos', 's.fxnote':'Configurações de efeitos visuais.', 's.interior':'Qualidade dos interiores', 's.intro':'Configurações do launcher', 's.intronote':'As opções abaixo controlam o comportamento do launcher.', 's.invert':'Inverter', 's.rt':'Ray tracing', 's.sens':'Sensibilidade', 's.skipnote':'Pular esta etapa pode aumentar o tempo de carregamento.', 's.xmas':'Tema de Natal', 's.xmasnote':'Ativa ou desativa os elementos visuais de Natal.',
  'saves.copies':'Cópias', 'saves.importDir':'Importar pasta', 'saves.importNote':'Importe uma pasta ou arquivo ZIP de salvamento.', 'saves.importZip':'Importar ZIP', 'saves.keep':'Manter cópia', 'saves.note':'Gerencie e faça cópias de segurança dos seus salvamentos.', 'saves.now':'Salvar agora', 'saves.over':'Substituir salvamento?', 'saves.title':'Salvamentos',
  'settings.reserve':'Reserva de VRAM (MiB)', 'settings.room':'Espaço para texturas (% da VRAM)', 'settings.rtmissing':'A versão escolhida não oferece um controle de ray tracing que o launcher possa ativar.', 'settings.rtnote':'Melhora a iluminação, as sombras e os reflexos; custa cerca de 5 FPS. Na primeira execução, os shaders serão preparados.', 'settings.rtwins':'O ray tracing já está ativado; o modo de teste não será usado.', 'settings.tables':'Tabelas de textura BCPack (suas; não incluídas)',
  'size.note':'O tamanho é estimado com base nos arquivos encontrados.', 'size.scan':'Verificar tamanho', 'size.title':'Tamanho', 'st.backupdir':'Pasta de backup', 'st.cachenote':'Os caches de shaders não são removidos.', 'st.caches':'Caches', 'st.default':'Padrão', 'st.measure':'Medir', 'st.note':'Gerencie o espaço usado pelo jogo e pelo launcher.', 'st.saves':'Salvamentos', 'st.savesnote':'Os arquivos de salvamento permanecem no seu computador.', 'st.settings':'Configurações', 'st.title':'Armazenamento',
  'q.native22':'Qualidade (FSR em modo Qualidade, escala 1/1,5)',
  'tables.copied':'Tabelas BCPack encontradas e copiadas: ',
  'tables.ok':'Tabelas BCPack válidas.',
  'tables.invalid':'Este arquivo não é uma tabela BCPack válida (tamanho ou conteúdo). Selecione seu arquivo bcpack-tables.bin.',
  'tables.missing':'Não foram encontradas suas tabelas BCPack. Elas não acompanham o projeto e não podem ser redistribuídas. Você precisa do seu próprio arquivo bcpack-tables.bin. Coloque-o em Downloads, na Área de Trabalho, em Documentos ou na pasta do jogo e clique em “Buscar”, ou selecione-o em “Escolher…”.',
  'open.game':'Abrir pasta do jogo', 'open.versions':'Abrir pasta das versões', 'open.logs':'Abrir pasta dos registros',
  'mem.card':'Placa de vídeo', 'mem.cardunknown':'Placa de vídeo não identificada',
  'mem.range':'Faixa recomendada',

};


// Complemento integral da localização PT-BR: diálogos, F10, salvamentos,
// análise, desempenho, preparação, armazenamento e recursos auxiliares.
Object.assign(STRINGS.pt, {
  'nav.pc':'Meu PC', 'nav.perf':'Desempenho', 'mods.repo':'Repositório',
  'nav.saves':'Partidas salvas', 'win.min':'Minimizar', 'win.max':'Maximizar', 'win.close':'Fechar',
  'profile.label':'Perfil', 'profile.apply':'Aplicar', 'profile.save':'Salvar configuração atual…', 'profile.ok':'Salvar', 'profile.delete':'Excluir',
  'prof.quality':'Qualidade', 'prof.performance':'Desempenho', 'prof.rt-pretty':'Ray tracing aprimorado', 'profile.ask':'Nome do perfil (salva imagem, FSR, geração de quadros, filtragem, texturas, ray tracing, qualidade de imagem e HDR):', 'profile.applied':'Perfil aplicado', 'profile.builtin':'Os perfis originais do launcher não podem ser excluídos.', 'rollback':'↩ Jogar com a versão anterior: ',
  'prep.compiling':'Compilando pipelines (etapa mais demorada): ', 'prep.cancel':'Cancelar', 'prep.skip':'Jogar sem aguardar', 'prep.cancelled':'Preparação interrompida. O que já foi feito será mantido e continuará na próxima vez.', 'prep.anyway':'Você pode jogar sem preparar; haverá mais travamentos durante a compilação.',
  'defaults.given':'Nova configuração padrão: imagem Series S + FSR (ou sua imagem personalizada com FSR) e geração de quadros 2X. Você pode alterar quando quiser.',
  'pre.fsr':'Os arquivos do AMD FSR estão ausentes. Sem eles, não há FSR nem geração de quadros. Deseja baixá-los agora do site do projeto? O SHA-256 será verificado. Se cancelar, o jogo será iniciado sem FSR.',
  'pre.fgpic':'A geração de quadros está configurada em 2X, mas a imagem escolhida não usa FSR e o recurso não será ativado. Deseja mudar para Series S + FSR? Se cancelar, o jogo será iniciado com sua imagem e sem geração de quadros.',
  'pre.d3d12':'Seu Windows 10 não oferece Shader Model 6.6 e o jogo não consegue renderizar. Deseja baixar o D3D12Core.dll 1.614 da Microsoft (NuGet) para a pasta desta versão? Os arquivos do Windows não serão alterados.',
  'pre.d3d12.no':'Sem esse arquivo, provavelmente o jogo não funcionará. Deseja continuar mesmo assim?', 'pre.rtretry':'Não foi possível baixar os componentes necessários para o jogo. Sem eles, não é possível jogar. Tentar novamente? ', 'pre.rtblock':'JOGAR bloqueado: faltam componentes do jogo. Verifique sua conexão e clique em JOGAR novamente.',
  'pre.fetching':'Baixando e verificando…', 'pre.fetched':'Instalado e verificado', 'pre.fetchfail':'Não foi possível instalar. Deseja iniciar sem esse componente? ', 'pre.rtfail':'Não foi possível baixar as DLLs da AMD/Microsoft. Verifique sua conexão: ', 'pre.vcruntime':'O Microsoft Visual C++ 2015–2022 x64 não está instalado. Instale-o pelo site da Microsoft e tente novamente. Continuar mesmo assim?',
  'pre.cpu':'Esta versão foi compilada para AMD Zen 2 ou mais recente, mas seu processador não possui algumas instruções necessárias e o jogo pode fechar. Se houver um ZIP genérico disponível, remova esta versão e instale-o. Continuar mesmo assim?', 'pre.cpu3':'Esta versão foi compilada para x86-64-v3 (AVX2, BMI2 e FMA: Ryzen e Intel a partir da geração Haswell), mas seu processador não possui algumas dessas instruções. O jogo provavelmente fechará ao iniciar. Continuar mesmo assim?',
  'saves.title':'Salvamentos', 'saves.over':'Começar do zero', 'saves.now':'Salvamento atual do jogo', 'saves.copies':'Cópias salvas', 'saves.keep':'Guardar uma cópia', 'saves.note':'Feche o jogo antes de fazer alterações. Antes de cada alteração, uma cópia automática de tudo será criada (as 10 mais recentes são mantidas); suas cópias nomeadas nunca são excluídas automaticamente.',
  'saves.slot':'Salvamento ', 'saves.none':'Não há salvamentos.', 'saves.nocopies':'Ainda não há cópias.', 'saves.use':'Usar este salvamento', 'saves.delete':'Excluir', 'saves.name':'Meu jogo', 'saves.slots':' salvamento(s)', 'saves.auto':'Automático', 'saves.done':'Concluído',
  'saves.askOver':'Deseja começar a história do zero? Os salvamentos e o perfil do jogador serão removidos do jogo (as configurações permanecem). Uma cópia será criada antes.', 'saves.importedName':'Importado: ', 'saves.importDir':'Importar pasta…', 'saves.importZip':'Importar arquivo .zip…', 'saves.play':'Jogar com este', 'saves.imported':'Salvamento importado para suas cópias.',
  'saves.importNote':'Traga salvamentos de outro PC ou de um amigo: escolha a pasta de salvamentos (ou uma pasta que contenha diretórios SARC0001~…) ou um arquivo .zip. O conteúdo será guardado como outra cópia; suas configurações serão mantidas e o salvamento atual não será alterado até você escolher “Usar este salvamento” ou “Jogar com este”.',
  'saves.askImportPlay':'Salvamento importado. Deseja jogar com ele agora? Ele substituirá o salvamento atual, que será copiado antes.', 'saves.askPlay':'Deseja jogar com esta cópia? Ela substituirá o salvamento atual (que será copiado antes) e iniciará o jogo.', 'saves.askSlot':'Excluir este salvamento? Uma cópia automática será criada antes.', 'saves.askUse':'Usar esta cópia? Ela substituirá o salvamento atual, que será copiado antes.', 'saves.askCopy':'Excluir esta cópia permanentemente? Esta ação não pode ser desfeita.',
  'prep.start':'Preparando os shaders e pipelines deste modo (somente na primeira vez)…', 'prep.shaders':'Preparando shaders: ', 'prep.pipelines':'Preparando pipelines: ', 'prep.translating':'Traduzindo shaders · ', 'prep.making':'Preparando os pipelines desta versão (os que o jogo já criou): ', 'prep.of':' de ', 'prep.eta':' · aproximadamente ', 'prep.done':'Preparação concluída. Iniciando…', 'prep.fail':'Falha na preparação: ',
  'pc.title':'Analisar meu PC', 'pc.analyse':'Analisar', 'pc.note':'Informações obtidas com ferramentas do próprio Windows (DXGI, D3D12 e Registro). Nada é enviado para fora do seu PC.', 'pc.hw':'Seu PC', 'pc.rec':'Recomendado para seu PC', 'pc.check':'Verificação do sistema', 'pc.none':'Clique em Analisar.', 'pc.apply':'Aplicar', 'pc.analysing':'Analisando…', 'pc.applied':'Recomendação aplicada (o ray tracing permanece como estava).',
  'f.cpu':'Processador', 'f.gpu':'Placa de vídeo', 'f.driver':'Driver', 'f.ram':'Memória RAM', 'f.screen':'Tela', 'f.rebar':'Resizable BAR / SAM', 'f.hags':'Agendamento de GPU acelerado por hardware', 'f.gamemode':'Modo de Jogo do Windows', 'f.disk':'Espaço livre (versões e caches)', 'f.win':'Windows',
  'item.picture':'Imagem', 'item.fsr':'Qualidade do AMD FSR', 'item.framegen':'Geração de quadros', 'item.rt':'Ray tracing', 'item.room':'Espaço para texturas', 'rt.off':'Desativado',
  'why.picture.s':'Series S + FSR apresentou o melhor resultado no PC de teste (6 núcleos): o processador é o limite, e a cena da Series S exige menos dele.', 'why.picture.x':'Seu processador tem {cores} núcleos e sua placa possui {vram} GB de VRAM, mais que o PC de teste. Você pode experimentar a cena Series X (1080p + FSR para 1440p). Se o desempenho piorar, volte para Series S + FSR.',
  'why.fsr.quality':'Com {vram} GB de VRAM, o modo Qualidade oferece uma imagem melhor com pouco custo: o limite está no processador.', 'why.fsr.balanced':'Com {vram} GB de VRAM, o modo Equilibrado deixa mais memória disponível para as texturas.', 'why.fg.on':'A geração de quadros 2X dobra os quadros exibidos. Foi medida no PC de teste e é a opção recomendada.', 'why.fg.cpu':'Com {cores} núcleos, o processador é o limite. A geração de quadros 2X ajuda bastante a deixar o movimento mais fluido.', 'why.fg.vram':'Com {vram} GB de VRAM, a geração de quadros consumiria memória necessária às texturas. É melhor deixá-la desativada.',
  'why.rt.optional':'Opcional: com {vram} GB, você pode ativar o recurso em Configurações para melhorar a iluminação e os reflexos, com custo aproximado de 5 FPS.', 'why.rt.tight':'Com {vram} GB, a memória fica apertada. Experimente somente se houver desempenho sobrando.', 'why.rt.no':'Com menos de 8 GB de VRAM, o ray tracing não cabe junto com as texturas. Deixe-o desativado.', 'why.room.full':'80% da VRAM para texturas, conforme medido com 16 GB.', 'why.room.low':'Com {vram} GB, mais VRAM fica livre para o restante, reduzindo travamentos e fechamentos.',
  'note.cpu.limit':'Seu processador tem {cores} núcleos: o jogo ficará limitado pela CPU (menos FPS reais). Feche outros programas enquanto joga.', 'note.ram.low':'Você tem {ram} GB de RAM. Abaixo de 16 GB podem ocorrer travamentos e fechamentos. Feche o navegador e outros programas.', 'note.vram.unknown':'Não foi possível identificar sua VRAM. A recomendação será conservadora.',
  'chk2.driver':'Driver da placa de vídeo', 'chk2.rebar':'Resizable BAR / SAM', 'chk2.hags':'Agendamento de GPU acelerado por hardware', 'chk2.gamemode':'Modo de Jogo do Windows', 'chk2.disk':'Espaço em disco (30 GB ou mais)', 'chk2.tables':'Tabelas BCPack',
  'fix.driver':'Seu driver é anterior a 2025. Instale a versão mais recente pelo AMD Software: Adrenalin Edition.', 'fix.rebar':'O recurso parece estar desativado (ou o Windows não informa o estado). Ative na BIOS: “Above 4G Decoding” e “Re-Size BAR Support” (na AMD: Smart Access Memory).', 'fix.hags':'Ative em Configurações → Sistema → Tela → Elementos gráficos → Alterar configurações gráficas padrão e reinicie o PC.', 'fix.gamemode':'Ative em Configurações → Jogos → Modo de Jogo.', 'fix.disk':'Libere espaço em disco. As versões e o cache de shaders precisam de espaço.', 'fix.tables':'O arquivo bcpack-tables.bin está ausente. Em Configurações, clique em Localizar ou Escolher. Esse arquivo não acompanha o projeto.',
  'perf.title':'Desempenho', 'perf.view':'Ver relatório', 'perf.copy':'Copiar', 'perf.issue':'Abrir relato no site do projeto', 'perf.compare':'Comparar instalações', 'perf.note':'Medições obtidas do registro do próprio jogo ao fechar: FPS reais (mediana de janelas de 5 segundos). Cenas leves têm poucos elementos desenhados por quadro (cutscenes e planos próximos). O relatório não contém nome, caminhos ou identificadores e não é enviado automaticamente.', 'perf.none':'Ainda não há sessões medidas. Inicie o jogo pelo launcher; quando ele for fechado, os dados aparecerão aqui.', 'perf.last':'Última sessão', 'copied':'Copiado', 'perf.noSession':'Ainda não há sessões. Jogue alguns minutos com esta versão para que o relatório registre os números.', 'perf.issueNote':'O site do projeto será aberto com o relato preenchido. Revise e envie você mesmo, se desejar.',
  'col.version':'Versão', 'col.mode':'Modo', 'col.sessions':'Sessões', 'col.light':'Cenas leves', 'col.world':'Mundo aberto', 'col.all':'Todas', 'col.long':'>100 ms', 'col.errors':'Erros',
  'fps.title':'Resumo da sessão', 'fps.light':'FPS reais em cenas leves (cutscenes)', 'fps.world':'FPS reais no mundo aberto', 'fps.all':'FPS reais (todas as sessões)', 'fps.long':'Quadros acima de 100 ms', 'fps.errors':'Erros no registro', 'fps.minutes':'Minutos medidos', 'fps.nodata':'Não foram encontradas medições no registro (a sessão foi muito curta?).',
  'clean.title':'Liberar espaço', 'clean.note':'Somente arquivos criados pelo launcher: versões não selecionadas, downloads incompletos e registros com mais de 30 dias. Os caches de shaders nunca são removidos.', 'clean.scan':'Verificar', 'clean.delete':'Excluir itens selecionados', 'clean.ask':'Excluir os itens selecionados? Esta ação não pode ser desfeita.', 'clean.freed':'Espaço liberado: ', 'clean.empty':'Não há nada para liberar.', 'kind.version':'Versão não selecionada', 'kind.partial':'Download incompleto', 'kind.logs':'Registros com mais de 30 dias',
  'safe.ask':'A última sessão terminou com uma falha. Deseja iniciar em modo de segurança desta vez? Sem geração de quadros nem Anti-Lag, FSR 3.1 no modo Desempenho, ray tracing no mínimo e texturas um nível abaixo. Isso vale somente para esta inicialização; suas configurações não serão alteradas. “Não” inicia normalmente.',
  'lvl.low':'Baixo', 'lvl.medium':'Médio', 'lvl.high':'Alto', 'lvl.recommended':'Recomendado para seu PC', 'lvl.note':'Ponto de partida baseado na memória do PC e da placa de vídeo, não em uma medição. Altera somente os itens indicados quando você aplica; o restante permanece igual.', 'lvl.ask':'Aplicar o nível {level}? Alterações: {changes}. Se a imagem mudar, será necessário preparar os pipelines novamente.', 'lvl.shadows':'Sombras locais aprimoradas (RX 9000)', 'lvl.shadowsnote':'Reduz sombras quadriculadas em ambientes internos; as sombras das luminárias terão menos detalhes. Aplicado somente nos níveis Médio ou Alto.',
  's.autoupd':'Atualizar o launcher automaticamente', 's.autoupdnote':'Ao abrir e periodicamente, verifica se há uma nova versão no site do projeto. Instala somente versões estáveis com SHA-256 válido. Se a atualização falhar, tenta restaurar a versão anterior. Desativado, apenas avisa.', 'autoupd.now':'Há uma nova versão do launcher ({v}). Atualizando…', 'autoupd.fail':'Não foi possível atualizar o launcher automaticamente: ',
  'rep.title':'Relatar um problema', 'rep.kind':'Tipo de problema', 'rep.k.crash':'Travamento (o jogo fecha)', 'rep.k.bug':'Outro problema', 'rep.k.perf':'Desempenho', 'rep.note':'O que aconteceu (opcional)', 'rep.crashbtn':'Relatar travamento', 'rep.problem':'Relatar este problema', 'rep.step1':'Etapa 1: criar o relatório', 'rep.step2':'Etapa 2: abrir o relato', 'rep.help':'Anexe o ZIP ao relato. É necessária uma conta gratuita no site do projeto. Nada é enviado automaticamente: o relatório fica em Documentos e o relato abre no navegador para você revisar e enviar. Nomes de usuário, e-mails e chaves são removidos; arquivos do jogo e salvamentos não são incluídos.', 'rep.issue':'Abrir relato no site do projeto', 'rep.folder':'Abrir pasta do relatório', 'rep.copy':'Copiar caminho', 'rep.last':'Último fechamento do mecanismo: {reason}.', 'rep.nolog':'O mecanismo não gerou crashes.log; serão usados os dados disponíveis.', 'rep.dump':'Incluir despejo de memória do travamento (pode ocupar alguns MB; sem dados pessoais)', 'rep.dump.none':'Não há despejo de memória salvo.', 'rep.dump.size':'Despejo salvo: {mb} MB (máximo de {limit} MB). Se o ZIP ultrapassar aproximadamente {warn} MB, o site do projeto poderá recusá-lo. Crie o relatório novamente sem marcar essa opção.', 'rep.made':'Criado: {name} ({size})', 'rep.dump.included':'despejo incluído', 'rep.dump.missing':'não havia despejo', 'rep.dump.too_big':'despejo muito grande; não foi incluído', 'rep.dump.personal':'o despejo contém dados pessoais; não foi incluído', 'rep.big':'O arquivo tem {mb} MB. Se o site do projeto recusá-lo (limite de aproximadamente {warn} MB), crie novamente sem o despejo.', 'rep.offer':'Relatório criado. Deseja abrir o relato no site do projeto agora? Anexe o ZIP; é necessária uma conta gratuita.', 'rep.opened':'O site do projeto foi aberto. Revise o texto e envie você mesmo, se desejar.', 'rep.nozip':'Ainda não há relatório. Clique na etapa 1.', 'rep.copied':'Caminho copiado.',
  'report.zip':'Criar relatório (ZIP)', 'report.making':'Criando relatório…', 'report.done':'Relatório criado: {path}', 'report.ask':'Criar um ZIP com os registros das últimas sessões, as configurações do launcher e do jogo e informações do PC (placa de vídeo, driver, memória, processador e Windows)? Nomes de usuário, e-mails e chaves são removidos; arquivos do jogo e salvamentos não são incluídos. O arquivo não é enviado automaticamente: fica em Documentos e você decide com quem compartilhá-lo.', 'inst.fail':'Falha na instalação: ',
  'hdr.auto':'Automático (conforme o Windows)', 'hdr.on':'Sempre ativado', 'hdr.off':'Desativado (SDR)', 'hdr.windowsOff':'O HDR está desativado no Windows; o jogo será executado em SDR. Ative em Configurações → Sistema → Tela.', 'fg.needsUpscaler':'A geração de quadros exige um upscaler. Esta opção de imagem o desativa. Escolha AMD FSR ou XeSS em “Mais opções do menu do jogo”.',
  'f10.title':'Mais opções do menu do jogo (F10)', 'f10.count':'{n} selecionadas', 'f10.reset':'Restaurar opções do menu do jogo', 'f10.note':'As opções mantidas “como no menu do jogo” não serão alteradas. O que você escolher aqui será aplicado a cada inicialização; o F10 dentro do jogo ainda pode alterar as opções durante a sessão.',
  'f10.g.picture':'Tela', 'f10.g.upscaling':'Upscaling', 'f10.g.latency':'Latência', 'f10.g.performance':'Desempenho', 'f10.g.detail':'Texturas e detalhes', 'f10.g.rt':'Ray tracing', 'f10.g.effects':'Efeitos de imagem', 'f10.g.game':'Jogo', 'f10.g.other':'Outros', 'f10.g.controller':'Controle DualSense',
  'f10.k.resolution':'Resolução', 'f10.k.display_mode':'Modo de exibição', 'f10.k.vsync':'Sincronização vertical (V-Sync)', 'f10.k.frame_rate':'Limite de FPS', 'f10.k.exposure':'Exposição (EV)', 'f10.k.gamma':'Gama (15 = padrão do jogo)', 'f10.k.upscaler':'Upscaler', 'f10.k.upscaler_mode':'Modo do upscaler', 'f10.k.upscaler_sharpening':'Nitidez do upscaler', 'f10.k.fsr_version':'Versão do AMD FSR', 'f10.k.antilag2':'AMD Anti-Lag 2', 'f10.k.antilag2_max_fps':'Limite de FPS do Anti-Lag 2', 'f10.k.fps_mode':'Modo de FPS', 'f10.k.crowd_density':'Densidade de pessoas', 'f10.k.traffic_density':'Densidade do trânsito', 'f10.k.draw_scale':'Distância de renderização', 'f10.k.texture_detail':'Detalhe das texturas', 'f10.k.anisotropy':'Filtragem anisotrópica', 'f10.k.lod_scale':'Distância de detalhes dos objetos', 'f10.k.ray_tracing':'Nível de ray tracing', 'f10.k.rt_directional_shadows':'Sombras direcionais com RT', 'f10.k.rt_local_shadows':'Sombras locais com RT', 'f10.k.motion_blur':'Desfoque de movimento', 'f10.k.depth_of_field':'Profundidade de campo', 'f10.k.vignette':'Vinheta', 'f10.k.aim_vignette':'Vinheta ao mirar ou em alta velocidade', 'f10.k.dark_edges':'Bordas escuras', 'f10.k.heat_haze':'Distorção de calor', 'f10.k.first_person':'Primeira pessoa', 'f10.k.first_person_fov':'Campo de visão em primeira pessoa', 'f10.k.weather_fix':'Correção do clima dinâmico', 'f10.k.language':'Idioma do menu F10', 'f10.k.discord_presence':'Presença no Discord', 'f10.k.panel_scale':'Tamanho do painel F9', 'f10.k.ds_triggers':'Gatilhos adaptáveis', 'f10.k.ds_haptics':'Resposta tátil', 'f10.k.ds_lightbar':'Barra de luz', 'f10.k.ds_strength_left':'Intensidade do gatilho esquerdo', 'f10.k.ds_strength_right':'Intensidade do gatilho direito',
  'f10.n.resolution':'Tem prioridade sobre “Imagem”. Ao alterá-la, os pipelines serão preparados novamente.', 'f10.n.upscaler_mode':'Substitui a opção “Qualidade de imagem”.', 'f10.n.antilag2':'Nos testes (V1.4), houve alguma perda de FPS.', 'f10.n.fps_mode':'Ativado: 60% de pessoas e veículos e efeitos mais leves. Máximo: aproximadamente 40%.', 'f10.n.dark_edges':'Experimental: se aparecerem quadrados, desative novamente.', 'f10.n.first_person':'A tecla F7 também alterna esta opção. Somente no jogo 1.0.2.1.',
  'f10.v.off':'Desativado', 'f10.v.on':'Ativado', 'f10.v.borderless':'Sem bordas (tela cheia)', 'f10.v.windowed':'Em janela', 'f10.v.unlimited':'Ilimitado', 'f10.v.fsr':'AMD FSR', 'f10.v.xess':'Intel XeSS', 'f10.v.upscaler.off':'Upscaler do jogo (TAAU)', 'f10.v.native':'Nativo', 'f10.v.ultra quality':'Qualidade ultra', 'f10.v.quality':'Qualidade', 'f10.v.balanced':'Equilibrado', 'f10.v.performance':'Desempenho', 'f10.v.ultra performance':'Desempenho ultra', 'f10.v.rcas':'AMD RCAS', 'f10.v.cas':'AMD CAS', 'f10.v.boost':'Ativado + Boost', 'f10.v.max':'Máximo', 'f10.v.full':'Completo', 'f10.v.lite':'Leve', 'f10.v.1 level down':'1 nível abaixo', 'f10.v.2 levels down':'2 níveis abaixo', 'f10.v.low':'Baixo', 'f10.v.medium':'Médio', 'f10.v.high':'Alto', 'f10.v.ultra':'Ultra', 'f10.v.auto':'Automático', 'f10.v.strong':'Forte', 'f10.v.weak':'Fraco', 'f10.v.blue':'Azul', 'f10.v.red':'Vermelho', 'f10.v.amber':'Âmbar', 'f10.v.magenta':'Magenta', 'f10.v.white':'Branco', 'f10.v.en':'Inglês', 'f10.v.es':'Espanhol', 'f10.v.pt':'Português (Brasil)',
  'st.settings':'Arquivo de configurações (menu F1)', 'st.backupdir':'Pasta de backup', 'st.default':'Padrão', 'st.open':'Abrir pasta', 'st.delete':'Excluir', 'st.backup':'Fazer backup agora', 'st.restore':'Restaurar backup…', 'st.openbackups':'Abrir backups', 'st.measuring':'medindo…', 'st.missing':'ainda não existe', 'st.files':'{n} arquivos', 'st.modified':'última modificação: {when}', 'st.askDelete':'Excluir “{what}” ({size})?\n\nO jogo deve estar fechado. Seus salvamentos e configurações não serão alterados. Na próxima inicialização, os shaders serão preparados novamente e isso levará mais tempo (somente uma vez).', 'st.deleted':'Cache excluído: {size} liberados. Os shaders serão preparados novamente na próxima inicialização.', 'st.backedup':'Backup salvo: {path}', 'st.askRestore':'Restaurar os salvamentos de “{file}”?\n\nO jogo deve estar fechado. Os salvamentos atuais serão copiados primeiro para a pasta de backup e depois movidos para outro local.', 'st.restored':'Salvamentos restaurados. Backup dos anteriores: {path}', 'st.restoredNone':'Salvamentos restaurados.', 'st.pickzip':'Escolha um backup de salvamentos (.zip)',
  'wm.title':'Mods da comunidade', 'wm.intro':'O catálogo da comunidade não está mais disponível.', 'wm.warn':'São programas de terceiros, não do projeto. Verifique o código antes de usá-los. Não foram testados no VIctory-AMD, salvo indicação em contrário.', 'wm.refresh':'Atualizar lista', 'wm.site':'Abrir site', 'wm.download':'Baixar', 'wm.update':'Atualizar', 'wm.open':'Abrir pasta', 'wm.remove':'Remover', 'wm.source':'Código-fonte', 'wm.installed':'Baixado: {tag}', 'wm.works':'Compatível com: {list}', 'wm.offline':'sem conexão: cópia salva', 'wm.updated':'atualizado {when}', 'wm.empty':'Não há mods na lista.', 'wm.done':'{name} baixado.',
  'bg.translating':'Shaders de {tag} em segundo plano: {done} de {total}', 'bg.making':'Pipelines de {tag} em segundo plano: {done} de {total}', 'bg.done':'Os pipelines da nova versão estão preparados.',
  'nav.web':'Site do projeto', 'nav.donate':'Apoiar o projeto', 'f1.own':'Personalizado', 'loading':'Carregando…', 'm.pass':'Senha', 'm.user':'Usuário', 'open.game':'Abrir pasta do jogo', 'open.logs':'Abrir registros', 'open.versions':'Abrir pasta das versões', 'pad.a':'Botão A', 'pad.adef':'Padrão A', 'pad.b':'Botão B', 'pad.bdef':'Padrão B', 'pad.x':'Botão X', 'pad.xdef':'Padrão X', 'pad.y':'Botão Y', 'pad.ydef':'Padrão Y', 'reset':'Recomendado', 'sens.05':'0,5×', 'sens.1':'1×', 'sens.15':'1,5×', 'sens.2':'2×', 'sens.3':'3×', 'button':'Botão', 'yes':'Sim', 'no':'Não', 'unknown':'Desconhecido', 'close':'Fechar', 'ok':'OK', 'on':'Ativado', 'off':'Desativado', 'warn':'Aviso', 'err':'Erro', 'fail.title':'Falha ao iniciar', 'fail.help':'Consulte o registro para obter mais informações.', 'fail.error':'Erro', 'fail.internal':'Erro interno', 'fail.memory':'Memória insuficiente', 'fail.cpu':'Processador incompatível', 'fail.dll':'DLL ausente', 'fail.olddll':'DLL do sistema desatualizada', 'fail.crash':'Falha durante a preparação', 'fail.code':'Código de saída', 'fail.other':'Outro erro', 'fail.nothing':'Nenhuma alteração foi feita', 'fail.src.console':'Console', 'fail.src.log':'Arquivo de registro', 'fail.src.script':'Script',
});


Object.assign(STRINGS.pt, {
  'cache.title':'Preparação e cache', 'cache.shaders':'Shaders', 'cache.pipes':'Pipelines', 'cache.rt':'Ray tracing', 'cache.lib':'Bibliotecas', 'cache.kept':'Mantido', 'cache.new':'Novo', 'cache.last':'Última preparação', 'cache.first':'Primeira preparação', 'cache.ingame':'Preparado pelo jogo', 'cache.ingame.first':'Preparação inicial do jogo', 'cache.nopipes':'Nenhum pipeline preparado',
  'ch.beta':'Beta', 'ch.candidate':'Candidato', 'ch.test':'Teste', 'beta':'BETA', 'gpu.warn':'Aviso sobre a placa de vídeo', 'install.saved':'Pasta de instalação salva.', 'f1.own.switches':'Opções personalizadas do menu F1', 'own.note':'Configurações personalizadas desta instalação.',
  'last.all':'Todas as sessões', 'last.before':'Sessão anterior', 'last.better':'Melhor', 'last.breakdown':'Detalhamento', 'last.compare':'Comparação', 'last.differs':'Configurações diferentes', 'last.errors':'Erros', 'last.length':'Duração', 'last.light':'Cenas leves', 'last.live':'Ao vivo', 'last.loading':'Carregando resumo…', 'last.long':'Quadros lentos', 'last.low':'Menor resultado', 'last.min':'Mínimo', 'last.none':'Nenhuma sessão encontrada', 'last.noprev':'Não há sessão anterior para comparar', 'last.real':'FPS reais', 'last.same':'Configurações iguais', 'last.setup':'Configuração', 'last.share':'Compartilhar relatório', 'last.warnings':'Avisos', 'last.when':'Quando', 'last.world':'Mundo aberto', 'last.worse':'Pior',
  'mem.card':'Placa: {mb} MB de VRAM. Se ajustar manualmente, recomendado: {pct}%.', 'mem.cardunknown':'Não foi possível ler a VRAM da placa. Recomendado: {pct}%.', 'mem.range':'Valor fora do intervalo: {min}–{max} MB, ou 0 para automático.', 'mem.tier.high':'Alto', 'mem.tier.info':'Informações', 'mem.tier.low':'Baixo', 'mem.tier.mid':'Médio', 'mem.tier.noplan':'Sem recomendação', 'mem.tier.off':'Desativado', 'mem.tier.unknown':'Desconhecido',
  'm.added':'Adicionado', 'mobile.badLogin':'Usuário ou senha incorretos.', 'mobile.noLogin':'Informe o usuário e a senha.', 'mobile.notRunning':'O serviço de transmissão não está em execução.',
  'mods.done':'Mod instalado.', 'mods.local':'Mod local', 'mods.needinstall':'Instale uma versão do jogo primeiro.', 'mods.none':'Nenhum mod disponível.', 'mods.offnow':'Mod desativado.', 'mods.on':'Ativado', 'mods.ready':'Pronto para instalar.', 'mods.state':'Estado do mod', 'mods.working':'Instalando mod…',
  'note.ram.16':'Com 16 GB de RAM, feche outros programas para evitar falta de memória.', 'note.ram.32':'Com 32 GB de RAM, há mais espaço para o jogo e os dados de streaming.', 'note.try.x':'Você pode experimentar o modo de imagem Series X; se o desempenho cair, volte para Series S + FSR.',
  'pp.title':'Verificação antes de jogar', 'pp.allok':'Tudo certo. Você pode iniciar o jogo.', 'pp.unknown':'Não foi possível verificar este item.', 'pp.appdata0':'Pasta de dados do usuário', 'pp.appdata0.warn':'Não foi possível acessar a pasta de dados do usuário.', 'pp.appdata0.warn':'Não foi possível acessar a pasta de dados do usuário.', 'pp.commit':'Arquivos do projeto', 'pp.commit.warn':'Há arquivos do projeto ausentes ou alterados.', 'pp.disk':'Espaço em disco', 'pp.disk.warn':'Espaço livre insuficiente em disco.', 'pp.dlls':'Bibliotecas necessárias', 'pp.dlls.ask':'Deseja instalar os componentes necessários?', 'pp.dlls.warn':'Faltam bibliotecas necessárias para executar o jogo.', 'pp.driver':'Driver da placa de vídeo', 'pp.driver.warn':'O driver da placa de vídeo pode estar desatualizado.', 'pp.firststart':'Primeira inicialização', 'pp.firststart.info':'A primeira inicialização pode demorar enquanto os componentes são preparados.', 'pp.folder':'Pasta do jogo', 'pp.folder.warn':'A pasta do jogo não foi encontrada ou não é válida.', 'pp.gpu':'Placa de vídeo', 'pp.gpu.ask':'Deseja continuar com esta placa de vídeo?', 'pp.gpu.warn':'A placa de vídeo pode não ser compatível.', 'pp.prepared':'Preparação', 'pp.prepared.info':'Os componentes necessários estão preparados.', 'pp.ram':'Memória RAM', 'pp.ram.warn':'A memória RAM disponível pode ser insuficiente.', 'pp.running':'Preparação em andamento', 'pp.running.block':'Aguarde ou cancele a preparação antes de iniciar o jogo.', 'pp.ttpf':'Tabelas de textura', 'pp.ttpf.warn':'As tabelas de textura BCPack não foram encontradas.',
  'pwsh.busy':'O PowerShell está ocupado. Aguarde e tente novamente.', 'pwsh.error':'Falha ao iniciar o PowerShell: ', 'pwsh.ready':'PowerShell 7 está pronto.', 'pwsh.retry':'Tentar novamente',
  'q.native22':'Qualidade (FSR Qualidade, escala 1/1,5)', 'reset.ask':'Restaurar todas as configurações recomendadas?', 'settings.version':'Versão do launcher', 'web.moved':'O endereço do site do projeto foi atualizado.',
  'size.title':'Tamanho do armazenamento', 'size.note':'Os tamanhos são estimativas com base nos arquivos encontrados.', 'size.scan':'Verificar tamanho', 'size.copies':'Cópias', 'size.engine':'Cache do mecanismo', 'size.files':'Arquivos', 'size.images':'Imagens', 'size.list':'Itens selecionáveis', 'size.logs':'Registros', 'size.measuring':'Medindo…', 'size.never':'Nunca excluir', 'size.pipelines':'Pipelines', 'size.saves':'Salvamentos', 'size.shaders':'Shaders', 'size.shared':'Compartilhado', 'size.total':'Total', 'size.versions':'Versões',
  'st.askpurge':'Excluir os arquivos selecionados? Esta ação não pode ser desfeita.', 'st.c.engine':'Cache do mecanismo', 'st.c.old':'Cache antigo', 'st.c.preload':'Cache de pré-carregamento', 'st.driver':'Driver', 'st.move':'Mover', 'st.moved':'Movido', 'st.purge':'Limpar', 'st.purged':'Cache limpo', 'st.usual':'Local padrão',
  'tables.copied':'Tabelas BCPack encontradas e copiadas para: ', 'tables.invalid':'O arquivo não é uma tabela BCPack válida (tamanho ou conteúdo). Escolha seu arquivo bcpack-tables.bin.', 'tables.missing':'Suas tabelas BCPack não foram encontradas. Elas não acompanham o projeto; você precisa do seu próprio arquivo bcpack-tables.bin.', 'tables.ok':'Tabelas BCPack válidas.',
  'tier.8':'8 GB', 'tier.12':'12 GB', 'tier.16':'16 GB', 'tier.low':'Baixo', 'v2.20':'Versão 2.20', 'kind.marks':'Marcas de preparação', 'engUpd.btn':'Atualizar mecanismo', 'engUpd.keep':'Manter versão atual', 'engUpd.launcher':'Atualizar launcher', 'engUpd.reprep':'Preparar novamente', 'menuUpd.btn':'Atualizar menu', 'menuUpd.done':'Menu atualizado.',
  '1080p-fsr':'1440p (cena em 1080p) + AMD FSR (+FG)', '1080p-to-1440p':'1440p (cena em 1080p)', 'native-1440p':'1440p nativo', 'series-s':'Series S sem FSR', 'series-s-fsr':'Series S + AMD FSR', 'series-x':'Series X (padrão do jogo)',
});


Object.assign(STRINGS.pt, {
  'ps5.name':'Preset PS5 (qualidade)', 'ps5.on':'Ativado', 'ps5.off':'Desativado',
  'ps5.tip':'Preset de qualidade para placas com 12 GB ou mais: usa mais VRAM e não aumenta os FPS. Apenas eleva as configurações; nunca as reduz.',
  'ps5.needs':'Requer V2.8 ou posterior: selecione essa versão para ativar.',
  'ps5.lowvram':'Sua placa tem {gb} GB de VRAM. Com menos de 12 GB, pode ficar sem memória (engasgos ou texturas atrasadas). Mesmo assim, você pode usar.',
  'ps5.asklow':'Sua placa tem {gb} GB de VRAM e o preset PS5 foi pensado para 12 GB ou mais. Deseja ativá-lo mesmo assim?',
  'g.preset':'Preset de qualidade', 'ctl.title':'Controles',
  'ctl.note':'Altere as teclas e o mouse no jogo: F10 → Controles. A partir da V2.8, seus controles ficam salvos em um único arquivo e são mantidos ao atualizar a versão.',
  'ctl.open':'Abrir arquivo', 'ctl.reset':'Restaurar',
  'ctl.ask':'Restaurar os controles de fábrica? Será criada uma cópia (bindings.ini.bak), e o jogo criará os controles padrão ao iniciar.',
  'ctl.done':'Controles restaurados: uma cópia foi salva em bindings.ini.bak.',
  'ctl.none':'Nenhum controle foi alterado: os padrões já estão ativos.',
  'gs.title':'Configurações do jogo', 'gs.advanced':'Avançado', 'gs.default':'Padrão',
  'gs.note':'Estas são as mesmas configurações do menu F10 do jogo e do mesmo arquivo (settings.ini): o que você alterar aqui aparecerá no F10, e vice-versa. Com o jogo aberto, as alterações são aplicadas imediatamente ou na próxima inicialização.',
  'gs.origin.file':'sua escolha', 'gs.origin.default':'padrão', 'gs.origin.forced':'forçado', 'gs.origin.suggested':'sugerido', 'gs.origin.preset':'por um preset',
  'gs.locked':'BLOQUEADO', 'gs.pending':'na próxima inicialização', 'gs.restart':'ao reiniciar', 'gs.inuse':'em uso',
  'gs.toast.pending':'Salvo: será aplicado na próxima inicialização.', 'gs.toast.sent':'Enviado ao jogo: será aplicado assim que for recebido.', 'gs.toast.applied':'Aplicado no jogo.',
  'gs.ps5.on':'Ativado: o jogo está usando o preset PS5.', 'gs.ps5.off':'Desativado (desligado explicitamente).',
  'gs.rt.note':'Atalho para a configuração “Nível de ray tracing”: ativado = completo; desativado = sem ray tracing.',
  'gs.missing':'Faltam textos desta configuração em um idioma; será exibido o outro idioma.',
  'f10.v.pt':'Português (Brasil)',
});

 
// Complemento PT-BR: avisos de drivers AMD, Linux e erros de inicialização.
Object.assign(STRINGS.pt, {
  'fix.driver.rdna4': 'Seu driver é anterior a 2025. Para RX 9000: instale o Adrenalin 26.10.1 ou mais recente (recomendado: 26.12.1, de 16/12/2026), disponível em amd.com/support.',
  'fix.driver.rdna3': 'Seu driver é anterior a 2025. Para RX 7000: recomenda-se o Adrenalin 26.12.1 (16/12/2026) ou mais recente, disponível em amd.com/support.',
  'fix.driver.rdna12': 'Seu driver é anterior a 2025. Para RX 5000/6000: instale a versão mais recente disponibilizada pela AMD para sua placa (amd.com/support).',
  'tip.adrenalin': 'Dica: desative AFMF, HYPR-RX, RSR e Radeon Anti-Lag no Adrenalin para este jogo. O próprio jogo já inclui FSR FG e Anti-Lag 2.',
  'fix.driver.mesa': 'Sua versão do Mesa é anterior a 2025 (ou não foi possível identificá-la). Atualize o Mesa para a versão 25.0 ou mais recente (RADV, driver Vulkan da AMD no Linux; para RX 9000, use a versão mais recente disponível na sua distribuição) e reinicie.',
  'fix.driver.radv': 'Sua Radeon não está usando o RADV (Mesa). O jogo funciona com vkd3d-proton, desenvolvido e testado com RADV. Remova o AMDVLK ou o driver proprietário da AMD e utilize o Mesa 25.0 ou mais recente.',
  'pp.driver.warn.linux': 'O Vulkan encontrou apenas um renderizador por software (llvmpipe). Instale o Mesa (RADV) e o suporte Vulkan da sua distribuição para sua placa AMD.',
  'pp.disk.warn.linux': 'Restam {n} GB livres no disco usado pelos caches (menos de 10 GB). A preparação dos shaders e o prefixo do Proton precisam de espaço. Libere espaço em disco.',
  'pp.commit.warn.linux': 'Restam apenas {n} GB de RAM livre mais memória swap (menos de 8 GB), e o jogo reserva entre 9 e 12 GB. Ele pode fechar por falta de memória. Feche programas ou aumente a memória swap.',
  'fail.memory.linux': 'O sistema ficou sem memória. Feche outros programas ou aumente a memória swap.',
  'fail.notamd': 'O VIctory Bogdy é compatível somente com placas de vídeo AMD.',
  'fail.mixed': 'Instalação inconsistente: a pasta desta versão contém scripts de outra versão. Desinstale-a na seção Versões e instale-a novamente.',
  'fail.nodriver': 'Foi detectada uma placa Radeon sem o driver da AMD. Instale o AMD Software (Adrenalin) e tente novamente.',
  'fail.nodriver.linux': 'Foi detectada uma placa Radeon sem um driver AMD em uso. Instale o Mesa 25.0 ou mais recente (RADV) e tente novamente.',
});


// Revisão adicional: rótulos curtos que ainda herdavam o texto em espanhol.
Object.assign(STRINGS.pt, {
  'hero.sub': 'Port experimental para PC com placas AMD',
  'pic.native': '1440p nativo',
  'pic.fsr': 'Series S + AMD FSR · recomendado',
  'play.cameraAuto': 'Automático',
  's.rt': 'Ray tracing',
  'fg.fsr': 'AMD FSR 2X',
  'fg.xess': 'XeSS',
  'versions.all': 'Todas',
  'versions.betas': 'Versões beta',
  'versions.installed': 'Instaladas',
  'open.logs': 'Abrir arquivos de registro',
  'q.balanced': 'Equilibrado',
  'settings.aniso': 'Filtragem de texturas',
  'build.auto': 'Automática (recomendado)',
  'chk.pwsh': 'PowerShell 7',
  'chk.proton': 'Proton / GE-Proton',
  'latest': 'MAIS RECENTE',
  'newVersion': 'Há uma nova versão disponível: ',
  'installNew': 'Instalar',
  'settings.exp': 'Modo de teste (avançado)',
});


Object.assign(STRINGS.pt, {
  rtPreparing: 'Ray tracing: primeiro os shaders serão preparados (isso pode levar alguns minutos); em seguida, o jogo será iniciado.',
  'settings.note': 'São as mesmas configurações do menu F10 dentro do jogo.',
});

let lang = (() => {
  try {
    const saved = String(localStorage.getItem('lang') || 'pt').trim().toLowerCase();
    if (saved === 'pt' || saved.startsWith('pt-')) return 'pt';
    if (saved === 'en' || saved.startsWith('en-')) return 'en';
    if (saved === 'es' || saved.startsWith('es-')) return 'es';
    return 'pt';
  } catch { return 'pt'; }
})();
const t = (k) => (STRINGS[lang] || STRINGS.es)[k] ?? (lang === 'pt' ? STRINGS.en[k] : STRINGS.es[k]) ?? k;
// Linux: the `.linux` twin of a text that names Windows, when there is one.
// Called only after the page has its state (`state` is declared further down, before any drawing).
const tp = (k) => (state?.platform === 'linux' && (STRINGS[lang][`${k}.linux`] ?? (lang === 'pt' ? STRINGS.en[`${k}.linux`] : STRINGS.es[`${k}.linux`])) ? t(`${k}.linux`) : t(k));

// Safe start after a crash (V2.4 on).
Object.assign(STRINGS.es, {
  'safe.ask': 'La última partida se cerró por un fallo. ¿Arrancar esta vez en modo seguro? Sin generación de fotogramas ni Anti-Lag, FSR 3.1 en modo rendimiento, ray tracing al mínimo y texturas un nivel menos. Solo para esta vez: tus ajustes no se cambian. «No» arranca como siempre.',
});
Object.assign(STRINGS.en, {
  'safe.ask': 'The last session ended in a crash. Start in safe mode this time? No frame generation or Anti-Lag, FSR 3.1 in performance mode, ray tracing at its lowest and textures one level down. This time only: your settings are not changed. \u201cNo\u201d starts as usual.',
});

// Low / Medium / High (V2.4 on).
Object.assign(STRINGS.es, {
  'lvl.low': 'Bajo', 'lvl.medium': 'Medio', 'lvl.high': 'Alto', 'lvl.recommended': 'Recomendado para tu PC',
  'lvl.note': 'Un punto de partida según la memoria de tu PC y de tu gráfica, no una medición. Solo cambia lo que se indica y solo cuando pulsas; lo demás se queda como está.',
  's.autoupd': 'Actualizar el launcher automáticamente', 's.autoupdnote': 'Al abrirlo y cada pocas horas busca un launcher nuevo en la web del proyecto; solo instala el estable cuyo SHA-256 coincide, y si el nuevo no arranca vuelve al anterior. Apagado, solo avisa.', 'autoupd.now': 'Hay un launcher nuevo {v}, se está actualizando…', 'autoupd.fail': 'No se pudo actualizar el launcher solo: ',
  'lvl.shadows': 'Sombras de luces locales limpias (RX 9000)', 'lvl.shadowsnote': 'Evita sombras en bloques en interiores; las sombras de lámparas tendrán menos detalle. Solo se aplica al poner el nivel Medio o Alto; apagada, esos niveles no tocan esa opción.',
  'lvl.ask': '¿Poner el nivel {level}? Cambia: {changes}. Si cambia la imagen, habrá que preparar los pipelines otra vez.',
});
Object.assign(STRINGS.en, {
  'lvl.low': 'Low', 'lvl.medium': 'Medium', 'lvl.high': 'High', 'lvl.recommended': 'Recommended for your PC',
  'lvl.note': 'A starting point by your PC\u2019s and card\u2019s memory, not a measurement. It changes only what is listed and only when you press; the rest stays as it is.',
  's.autoupd': 'Update the launcher automatically', 's.autoupdnote': 'On opening and every few hours it looks for a new launcher on the project web; it installs only the stable one whose SHA-256 matches, and if the new one does not start it goes back to the previous one. Off, it only tells you.', 'autoupd.now': 'There is a new launcher {v}, updating…', 'autoupd.fail': 'The launcher could not update itself: ',
  'lvl.shadows': 'Clean local shadows (RX 9000)', 'lvl.shadowsnote': 'Avoids blocky shadows indoors; lamp shadows will have less detail. It applies only when you set the Medium or High level; turned off, those levels leave that option alone.',
  'lvl.ask': 'Set the {level} level? It changes: {changes}. If the picture changes, pipelines have to be prepared again.',
});

// Driver advice by Radeon family and the Adrenalin tip (launcher 2.2.0).
Object.assign(STRINGS.es, {
  'fix.driver.rdna4': 'Tu driver es anterior a 2025. Para RX 9000: Adrenalin 26.10.1 o posterior (recomendado 26.12.1, del 16-12-2026), desde amd.com/support.',
  'fix.driver.rdna3': 'Tu driver es anterior a 2025. Para RX 7000: recomendado Adrenalin 26.12.1 (16-12-2026) o posterior, desde amd.com/support.',
  'fix.driver.rdna12': 'Tu driver es anterior a 2025. Para RX 5000/6000: instala el último que AMD ofrezca para tu tarjeta (amd.com/support).',
  'tip.adrenalin': 'Consejo: apaga AFMF, HYPR-RX, RSR y Radeon Anti-Lag en Adrenalin para este juego: el juego ya trae FSR FG y Anti-Lag 2.',
});
Object.assign(STRINGS.en, {
  'fix.driver.rdna4': 'Your driver is from before 2025. For RX 9000: Adrenalin 26.10.1 or newer (26.12.1, Dec 16 2026, recommended), from amd.com/support.',
  'fix.driver.rdna3': 'Your driver is from before 2025. For RX 7000: Adrenalin 26.12.1 (Dec 16 2026) or newer recommended, from amd.com/support.',
  'fix.driver.rdna12': 'Your driver is from before 2025. For RX 5000/6000: install the latest AMD offers for your card (amd.com/support).',
  'tip.adrenalin': 'Tip: turn off AFMF, HYPR-RX, RSR and Radeon Anti-Lag in Adrenalin for this game: the game already has FSR FG and Anti-Lag 2.',
});

// Linux (launcher 2.2.0): the driver is Mesa's RADV, not Adrenalin; texts that name Windows have a
// `.linux` twin that `tp` takes on Linux. V2.8 exit codes 25 (AMD only) and 32 (mixed install).
Object.assign(STRINGS.es, {
  'fix.driver.mesa': 'Tu Mesa es anterior a 2025 (o no se pudo leer su versión). Actualiza Mesa a 25.0 o posterior (RADV, el driver Vulkan de AMD en Linux; para RX 9000, el más reciente de tu distribución) y reinicia.',
  'fix.driver.radv': 'Tu Radeon no usa RADV (Mesa): el juego funciona sobre vkd3d-proton, hecho y probado con RADV. Quita AMDVLK o el driver propietario de AMD y usa Mesa 25.0 o posterior.',
  'pp.driver.warn.linux': 'Vulkan solo encuentra un renderizador por software (llvmpipe): instala Mesa (RADV) y el soporte Vulkan de tu distribución para tu gráfica AMD.',
  'pp.disk.warn.linux': 'Quedan {n} GB libres en el disco de las cachés (menos de 10): la preparación de shaders y el prefijo de Proton necesitan sitio. Libera espacio.',
  'pp.commit.warn.linux': 'Solo quedan {n} GB de RAM libre más swap (menos de 8) y el juego reserva entre 9 y 12 GB: puede cerrarse por falta de memoria. Cierra programas o añade swap.',
  'fail.memory.linux': 'El sistema se quedó sin memoria: cierra programas o añade swap.',
  'fail.notamd': 'VIctory Bogdy solo es compatible con tarjetas gráficas AMD.',
  'fail.mixed': 'Instalación mezclada: la carpeta de esta versión tiene scripts de otra versión. Desinstálala en Versiones y vuelve a instalarla.',
  'fail.nodriver': 'Hay una Radeon sin el driver de AMD: instala AMD Software (Adrenalin) y vuelve a intentarlo.',
  'fail.nodriver.linux': 'Hay una Radeon sin driver de AMD en uso: instala Mesa 25.0 o posterior (RADV) y vuelve a intentarlo.',
});
Object.assign(STRINGS.en, {
  'fix.driver.mesa': 'Your Mesa is from before 2025 (or its version could not be read). Update Mesa to 25.0 or newer (RADV, AMD\'s Vulkan driver on Linux; for RX 9000, the newest your distribution has) and restart.',
  'fix.driver.radv': 'Your Radeon does not use RADV (Mesa): the game runs on vkd3d-proton, made and tested on RADV. Remove AMDVLK or AMD\'s proprietary driver and use Mesa 25.0 or newer.',
  'pp.driver.warn.linux': 'Vulkan only finds a software renderer (llvmpipe): install Mesa (RADV) and your distribution\'s Vulkan support for your AMD card.',
  'pp.disk.warn.linux': 'Only {n} GB free on the caches\' disk (under 10): preparing shaders and the Proton prefix need room. Free some space.',
  'pp.commit.warn.linux': 'Only {n} GB of free RAM plus swap left (under 8) and the game reserves 9 to 12 GB: it may close for lack of memory. Close programs or add swap.',
  'fail.memory.linux': 'The system ran out of memory: close programs or add swap.',
  'fail.notamd': 'VIctory Bogdy is only compatible with AMD graphics cards.',
  'fail.mixed': 'Mixed install: this version\'s folder holds scripts of another version. Uninstall it in Versions and install it again.',
  'fail.nodriver': 'A Radeon has no AMD driver: install AMD Software (Adrenalin) and try again.',
  'fail.nodriver.linux': 'A Radeon has no AMD driver in use: install Mesa 25.0 or newer (RADV) and try again.',
});

// PS5 preset (quality), launcher 2.2.0 / engine V2.8 on.
Object.assign(STRINGS.es, {
  'ps5.name': 'Preset PS5 (calidad)', 'ps5.on': 'Activado', 'ps5.off': 'Desactivado',
  'ps5.tip': 'Preset de calidad para gráficas de 12 GB o más: usa más VRAM y no da más FPS. Solo sube ajustes, nunca los baja.',
  'ps5.needs': 'Requiere V2.8 o posterior: elige esa versión para activarlo.',
  'ps5.lowvram': 'Tu gráfica tiene {gb} GB de VRAM. Con menos de 12 GB puede quedarse sin memoria (tirones o texturas tardías). Puedes usarlo igualmente.',
  'ps5.asklow': 'Tu gráfica tiene {gb} GB de VRAM y el Preset PS5 está pensado para 12 GB o más. ¿Activarlo igualmente?',
  'g.preset': 'Preset de calidad',
  'ctl.title': 'Controles',
  'ctl.note': 'Cambia teclas y ratón en el juego: F10 → Controles. Desde V2.8 tus controles se guardan en un solo archivo y se conservan al actualizar de versión.',
  'ctl.open': 'Abrir archivo',
  'ctl.reset': 'Restaurar',
  'ctl.ask': '¿Volver a los controles de fábrica? Se guarda una copia (bindings.ini.bak) y el juego crea los de fábrica al arrancar.',
  'ctl.done': 'Controles restaurados: se guardó una copia en bindings.ini.bak.',
  'ctl.none': 'Todavía no hay controles cambiados: ya están los de fábrica.',
});
Object.assign(STRINGS.en, {
  'ps5.name': 'PS5 preset (quality)', 'ps5.on': 'On', 'ps5.off': 'Off',
  'ps5.tip': 'Quality preset for 12 GB+ cards: it uses more VRAM and gives no more FPS. It only raises settings, never lowers them.',
  'ps5.needs': 'Requires V2.8 or later: choose that version to turn it on.',
  'ps5.lowvram': 'Your card has {gb} GB of VRAM. Under 12 GB it may run out of memory (stutter or late textures). You can still use it.',
  'ps5.asklow': 'Your card has {gb} GB of VRAM and the PS5 preset is meant for 12 GB or more. Turn it on anyway?',
  'g.preset': 'Quality preset',
  'ctl.title': 'Controls',
  'ctl.note': 'Change keys and mouse in game: F10 → Controls. From V2.8 your controls are kept in one file and survive version updates.',
  'ctl.open': 'Open file',
  'ctl.reset': 'Restore',
  'ctl.ask': 'Go back to the factory controls? A copy is kept (bindings.ini.bak) and the game creates the factory ones at its start.',
  'ctl.done': 'Controls restored: a copy was kept in bindings.ini.bak.',
  'ctl.none': 'No controls changed yet: the factory ones are in use.',
});

// Guided report: ZIP, then the project web's issue (launcher 1.8.0).
Object.assign(STRINGS.es, {
  'rep.title': 'Informar de un problema', 'rep.kind': 'Tipo de incidencia',
  'rep.k.crash': 'Crash (el juego se cierra)', 'rep.k.bug': 'Otro fallo', 'rep.k.perf': 'Rendimiento',
  'rep.note': 'Qué pasó (opcional)', 'rep.crashbtn': 'Informar de un crash', 'rep.problem': 'Informar de este problema',
  'rep.step1': 'Paso 1: crear el informe', 'rep.step2': 'Paso 2: abrir la incidencia',
  'rep.help': 'Arrastra el ZIP a la incidencia; hace falta una cuenta gratuita en git.victorybogdy.com. Nada se envía solo: el informe se queda en Documentos y la incidencia se abre en tu navegador para que la revises y la envíes tú. Se quitan nombres de usuario, correos y claves; no incluye archivos del juego ni partidas.',
  'rep.issue': 'Abrir incidencia en la web del proyecto', 'rep.folder': 'Abrir carpeta del informe', 'rep.copy': 'Copiar ruta',
  'rep.last': 'Último cierre del motor: {reason}.', 'rep.nolog': 'El motor no ha dejado crashes.log: se usará lo que haya.',
  'rep.dump': 'Incluir volcado de crash (puede pesar unos MB; sin datos personales)',
  'rep.dump.none': 'No hay volcado de crash guardado.',
  'rep.dump.size': 'Volcado guardado: {mb} MB (máximo {limit} MB). Si el ZIP pasa de unos {warn} MB, la web del proyecto puede rechazarlo (su límite de adjuntos): crea el informe otra vez sin la casilla.',
  'rep.made': 'Creado: {name} ({size})',
  'rep.dump.included': 'incluye el volcado', 'rep.dump.missing': 'no había volcado', 'rep.dump.too_big': 'volcado demasiado grande: no se incluyó',
  'rep.dump.personal': 'el volcado lleva datos tuyos: no se incluyó',
  'rep.big': 'Pesa {mb} MB: si la web del proyecto lo rechaza (su límite de adjuntos es de unos {warn} MB), créalo otra vez sin el volcado.',
  'rep.offer': 'Informe creado. ¿Abrir ahora la incidencia en la web del proyecto? Arrastra el ZIP a la incidencia; hace falta una cuenta gratuita en git.victorybogdy.com.',
  'rep.opened': 'Se abrió la web del proyecto: revisa el texto y envíalo tú si quieres.',
  'rep.nozip': 'Aún no hay informe: pulsa el paso 1.', 'rep.copied': 'Ruta copiada.',
  'inst.fail': 'La instalación falló: ',
});
Object.assign(STRINGS.en, {
  'rep.title': 'Report a problem', 'rep.kind': 'Kind of issue',
  'rep.k.crash': 'Crash (the game closes)', 'rep.k.bug': 'Other fault', 'rep.k.perf': 'Performance',
  'rep.note': 'What happened (optional)', 'rep.crashbtn': 'Report a crash', 'rep.problem': 'Report this problem',
  'rep.step1': 'Step 1: create the report', 'rep.step2': 'Step 2: open the issue',
  'rep.help': 'Drag the ZIP onto the issue; a free account on git.victorybogdy.com is needed. Nothing is sent by itself: the report stays in Documents and the issue opens in your browser for you to read and submit. User names, email addresses and keys are removed; no game files or saved games are in it.',
  'rep.issue': 'Open an issue on the project web', 'rep.folder': 'Open report folder', 'rep.copy': 'Copy path',
  'rep.last': "The engine's last close: {reason}.", 'rep.nolog': 'The engine left no crashes.log: what there is will be used.',
  'rep.dump': 'Include crash dump (may weigh a few MB; no personal data)',
  'rep.dump.none': 'No crash dump is saved.',
  'rep.dump.size': "Saved dump: {mb} MB (at most {limit} MB). If the ZIP goes over about {warn} MB, the project web may reject it (its attachment limit): make the report again with the box off.",
  'rep.made': 'Created: {name} ({size})',
  'rep.dump.included': 'the dump is in', 'rep.dump.missing': 'there was no dump', 'rep.dump.too_big': 'dump too big: left out',
  'rep.dump.personal': 'the dump holds your own data: left out',
  'rep.big': 'It weighs {mb} MB: if the project web rejects it (its attachment limit is about {warn} MB), make it again without the dump.',
  'rep.offer': 'Report created. Open the issue on the project web now? Drag the ZIP onto the issue; a free account on git.victorybogdy.com is needed.',
  'rep.opened': 'The project web opened: read the text and submit it yourself if you want.',
  'rep.nozip': 'No report yet: press step 1.', 'rep.copied': 'Path copied.',
  'inst.fail': 'The installation failed: ',
});

// "Create report" (ZIP).
Object.assign(STRINGS.es, {
  'report.zip': 'Crear informe (ZIP)', 'report.making': 'Creando el informe…', 'report.done': 'Informe creado: {path}',
  'report.ask': '¿Crear un ZIP con los registros de las últimas partidas, los ajustes del launcher y del juego y los datos del PC (gráfica, driver, memoria, procesador y Windows)? Se quitan nombres de usuario, correos y claves; no incluye archivos del juego ni partidas. No se envía a ningún sitio: se guarda en Documentos y tú decides a quién dárselo.',
});
Object.assign(STRINGS.en, {
  'report.zip': 'Create report (ZIP)', 'report.making': 'Creating the report…', 'report.done': 'Report created: {path}',
  'report.ask': 'Create a ZIP with the logs of the last sessions, the launcher and game settings and the PC facts (GPU, driver, memory, processor and Windows)? User names, email addresses and keys are removed; no game files or saved games are in it. It is not sent anywhere: it is saved in Documents and you decide who gets it.',
});

// Game menu (F10) options of the Play page (V2.4 on).
Object.assign(STRINGS.es, {
  'hdr.auto': 'Automático (según Windows)', 'hdr.on': 'Siempre activado', 'hdr.off': 'Desactivado (SDR)',
  'hdr.windowsOff': 'Windows no tiene el HDR activado: el juego saldrá en SDR. Actívalo en Configuración > Sistema > Pantalla.',
  'fg.needsUpscaler': 'Sin escalador no hay generación de fotogramas: esta imagen lo apaga. Elige AMD FSR o XeSS en «Más opciones del menú del juego».',
  'f10.title': 'Más opciones del menú del juego (F10)', 'f10.count': '{n} elegidas', 'f10.reset': 'Todo como en el menú del juego',
  'f10.note': 'Lo que dejes «como en el menú del juego» no se toca. Lo que elijas aquí se aplica en cada arranque; dentro del juego F10 puede cambiarlo para esa partida.',
  'f10.g.picture': 'Pantalla', 'f10.g.upscaling': 'Escalado', 'f10.g.latency': 'Latencia', 'f10.g.performance': 'Rendimiento', 'f10.g.detail': 'Texturas y detalle',
  'f10.g.rt': 'Ray tracing', 'f10.g.effects': 'Efectos de imagen', 'f10.g.game': 'Juego', 'f10.g.other': 'Otros', 'f10.g.controller': 'Mando DualSense',
  'f10.k.resolution': 'Resolución', 'f10.k.display_mode': 'Ventana', 'f10.k.vsync': 'V-Sync', 'f10.k.frame_rate': 'Límite de FPS', 'f10.k.exposure': 'Exposición (EV)', 'f10.k.gamma': 'Gamma (15 = la del juego)',
  'f10.k.upscaler': 'Escalador', 'f10.k.upscaler_mode': 'Modo del escalador', 'f10.k.upscaler_sharpening': 'Nitidez del escalador', 'f10.k.fsr_version': 'Versión de AMD FSR', 
  'f10.k.antilag2': 'AMD Anti-Lag 2', 'f10.k.antilag2_max_fps': 'Límite de FPS de Anti-Lag 2',
  'f10.k.fps_mode': 'Modo FPS', 'f10.k.crowd_density': 'Cantidad de gente', 'f10.k.traffic_density': 'Cantidad de tráfico', 'f10.k.draw_scale': 'Distancia de dibujado',
  'f10.k.texture_detail': 'Detalle de texturas', 'f10.k.anisotropy': 'Filtrado anisotrópico', 'f10.k.lod_scale': 'Distancia del detalle de objetos',
  'f10.k.ray_tracing': 'Nivel de ray tracing', 'f10.k.rt_directional_shadows': 'Sombras del sol con RT', 'f10.k.rt_local_shadows': 'Sombras de luces con RT',
  'f10.k.motion_blur': 'Desenfoque de movimiento', 'f10.k.depth_of_field': 'Profundidad de campo', 'f10.k.vignette': 'Viñeta', 'f10.k.aim_vignette': 'Viñeta al apuntar o ir rápido', 'f10.k.dark_edges': 'Bordes oscuros', 'f10.k.heat_haze': 'Calima',
  'f10.k.first_person': 'Primera persona', 'f10.k.first_person_fov': 'Campo de visión en primera persona', 'f10.k.weather_fix': 'Arreglo del clima dinámico',
  'f10.k.language': 'Idioma del menú F10', 'f10.k.discord_presence': 'Presencia en Discord', 'f10.k.panel_scale': 'Tamaño del panel F9',
  'f10.k.ds_triggers': 'Gatillos adaptativos', 'f10.k.ds_haptics': 'Vibración háptica', 'f10.k.ds_lightbar': 'Barra de luz', 'f10.k.ds_strength_left': 'Fuerza del gatillo izquierdo', 'f10.k.ds_strength_right': 'Fuerza del gatillo derecho',
  'f10.n.resolution': 'Manda sobre «Imagen». Al cambiarla se preparan los pipelines otra vez.', 'f10.n.upscaler_mode': 'Sustituye a «Calidad de imagen».', 'f10.n.antilag2': 'En las pruebas (V1.4) costó algo de FPS.',
  'f10.n.fps_mode': 'Activado: 60 % de gente y coches y efectos más baratos. Máximo: cerca del 40 %.', 'f10.n.dark_edges': 'Experimental: si salen cuadrados, vuelve a activarlo.', 'f10.n.first_person': 'F7 también la cambia. Solo con el juego 1.0.2.1.',
  'f10.v.off': 'Apagado', 'f10.v.on': 'Activado', 'f10.v.borderless': 'Sin bordes (pantalla completa)', 'f10.v.windowed': 'En ventana', 'f10.v.unlimited': 'Sin límite',
  'f10.v.fsr': 'AMD FSR', 'f10.v.xess': 'Intel XeSS', 'f10.v.upscaler.off': 'El del juego (TAAU)', 'f10.v.native': 'Nativo', 'f10.v.ultra quality': 'Ultra calidad', 'f10.v.quality': 'Calidad', 'f10.v.balanced': 'Equilibrado', 'f10.v.performance': 'Rendimiento', 'f10.v.ultra performance': 'Ultra rendimiento',
  'f10.v.rcas': 'AMD RCAS', 'f10.v.cas': 'AMD CAS', 'f10.v.boost': 'Activado + Boost', 'f10.v.max': 'Máximo', 'f10.v.full': 'Completo', 'f10.v.lite': 'Ligero', 'f10.v.1 level down': '1 nivel menos', 'f10.v.2 levels down': '2 niveles menos',
  'f10.v.low': 'Bajo', 'f10.v.medium': 'Medio', 'f10.v.high': 'Alto', 'f10.v.ultra': 'Ultra', 'f10.v.auto': 'Automático', 'f10.v.strong': 'Fuerte', 'f10.v.weak': 'Suave',
  'f10.v.blue': 'Azul', 'f10.v.red': 'Rojo', 'f10.v.amber': 'Ámbar', 'f10.v.magenta': 'Magenta', 'f10.v.white': 'Blanco', 'f10.v.en': 'English', 'f10.v.es': 'Español',
});
Object.assign(STRINGS.en, {
  'hdr.auto': 'Automatic (as Windows says)', 'hdr.on': 'Always on', 'hdr.off': 'Off (SDR)',
  'hdr.windowsOff': 'Windows HDR is off: the game will run in SDR. Turn it on in Settings > System > Display.',
  'fg.needsUpscaler': 'No frame generation without an upscaler: this picture turns it off. Choose AMD FSR or XeSS under \u201cMore game menu options\u201d.',
  'f10.title': 'More game menu options (F10)', 'f10.count': '{n} chosen', 'f10.reset': 'Everything as in the game menu',
  'f10.note': 'What you leave \u201cas in the game menu\u201d is not touched. What you choose here is applied at every start; in the game F10 can change it for that session.',
  'f10.g.picture': 'Display', 'f10.g.upscaling': 'Upscaling', 'f10.g.latency': 'Latency', 'f10.g.performance': 'Performance', 'f10.g.detail': 'Textures and detail',
  'f10.g.rt': 'Ray tracing', 'f10.g.effects': 'Picture effects', 'f10.g.game': 'Game', 'f10.g.other': 'Other', 'f10.g.controller': 'DualSense controller',
  'f10.k.resolution': 'Resolution', 'f10.k.display_mode': 'Window mode', 'f10.k.vsync': 'V-Sync', 'f10.k.frame_rate': 'Frame-rate cap', 'f10.k.exposure': 'Exposure (EV)', 'f10.k.gamma': 'Gamma (15 = the game\u2019s)',
  'f10.k.upscaler': 'Upscaler', 'f10.k.upscaler_mode': 'Upscaler mode', 'f10.k.upscaler_sharpening': 'Upscaler sharpening', 'f10.k.fsr_version': 'AMD FSR version', 
  'f10.k.antilag2': 'AMD Anti-Lag 2', 'f10.k.antilag2_max_fps': 'Anti-Lag 2 frame limit',
  'f10.k.fps_mode': 'FPS mode', 'f10.k.crowd_density': 'Crowd density', 'f10.k.traffic_density': 'Traffic density', 'f10.k.draw_scale': 'Draw distance',
  'f10.k.texture_detail': 'Texture detail', 'f10.k.anisotropy': 'Anisotropic filtering', 'f10.k.lod_scale': 'Object detail distance',
  'f10.k.ray_tracing': 'Ray tracing level', 'f10.k.rt_directional_shadows': 'Ray-traced sun shadows', 'f10.k.rt_local_shadows': 'Ray-traced local shadows',
  'f10.k.motion_blur': 'Motion blur', 'f10.k.depth_of_field': 'Depth of field', 'f10.k.vignette': 'Vignette', 'f10.k.aim_vignette': 'Aim and speed vignette', 'f10.k.dark_edges': 'Dark screen edges', 'f10.k.heat_haze': 'Heat haze',
  'f10.k.first_person': 'First-person view', 'f10.k.first_person_fov': 'First-person field of view', 'f10.k.weather_fix': 'Dynamic weather fix',
  'f10.k.language': 'F10 menu language', 'f10.k.discord_presence': 'Discord presence', 'f10.k.panel_scale': 'F9 overlay size',
  'f10.k.ds_triggers': 'Adaptive triggers', 'f10.k.ds_haptics': 'Haptics', 'f10.k.ds_lightbar': 'Lightbar', 'f10.k.ds_strength_left': 'Left trigger strength', 'f10.k.ds_strength_right': 'Right trigger strength',
  'f10.n.resolution': 'Wins over \u201cPicture\u201d. Changing it prepares pipelines again.', 'f10.n.upscaler_mode': 'Takes the place of \u201cImage quality\u201d.', 'f10.n.antilag2': 'It cost some FPS in testing (V1.4).',
  'f10.n.fps_mode': 'On: 60% of people and cars and cheaper effects. Max: about 40%.', 'f10.n.dark_edges': 'Experimental: if square blocks show, turn it back on.', 'f10.n.first_person': 'F7 also toggles it. Game 1.0.2.1 only.',
  'f10.v.off': 'Off', 'f10.v.on': 'On', 'f10.v.borderless': 'Borderless (full screen)', 'f10.v.windowed': 'Windowed', 'f10.v.unlimited': 'Unlimited',
  'f10.v.fsr': 'AMD FSR', 'f10.v.xess': 'Intel XeSS', 'f10.v.upscaler.off': 'The game\u2019s (TAAU)', 'f10.v.native': 'Native', 'f10.v.ultra quality': 'Ultra quality', 'f10.v.quality': 'Quality', 'f10.v.balanced': 'Balanced', 'f10.v.performance': 'Performance', 'f10.v.ultra performance': 'Ultra performance',
  'f10.v.rcas': 'AMD RCAS', 'f10.v.cas': 'AMD CAS', 'f10.v.boost': 'On + Boost', 'f10.v.max': 'Max', 'f10.v.full': 'Full', 'f10.v.lite': 'Lite', 'f10.v.1 level down': '1 level down', 'f10.v.2 levels down': '2 levels down',
  'f10.v.low': 'Low', 'f10.v.medium': 'Medium', 'f10.v.high': 'High', 'f10.v.ultra': 'Ultra', 'f10.v.auto': 'Automatic', 'f10.v.strong': 'Strong', 'f10.v.weak': 'Weak',
  'f10.v.blue': 'Blue', 'f10.v.red': 'Red', 'f10.v.amber': 'Amber', 'f10.v.magenta': 'Magenta', 'f10.v.white': 'White', 'f10.v.en': 'English', 'f10.v.es': 'Español',
});

// The launcher's own messages come in English; the ones a player meets, in Spanish too.
const ERRORS_ES = [
  ['no saved game of this game was found there (folders named SARC0001~... and so on)', 'ahí no hay partidas de este juego (carpetas llamadas SARC0001~… y similares)'],
  ['that is too big to be a saved game of this game: nothing was imported', 'es demasiado grande para ser una partida de este juego: no se importó nada'],
  ['the zip holds a name that leaves its folder: nothing was imported', 'el zip tiene una ruta que sale de su carpeta: no se importó nada'],
  ['the zip holds a link: nothing was imported', 'el zip tiene un enlace: no se importó nada'],
  ['the saved game holds a link: nothing was imported', 'la partida tiene un enlace: no se importó nada'],
  ['the zip is damaged: nothing was imported', 'el zip está dañado: no se importó nada'],
  ['not a zip file the launcher can read', 'no es un zip que el launcher pueda leer'],
  ["choose a folder outside the launcher's copies", 'elige una carpeta fuera de las copias del launcher'],
  ['choose a folder or a .zip file', 'elige una carpeta o un archivo .zip'],
  ['that file or folder is not there', 'ese archivo o carpeta no existe'],
  ['the import failed, nothing was changed', 'la importación falló, no se cambió nada'],
  ['a DLL is missing: install Microsoft Visual C++ 2015-2022 x64 and try again', 'falta una DLL: instala Microsoft Visual C++ 2015-2022 x64 y vuelve a probar'],
  ['a system DLL is too old: update Windows and the graphics driver', 'una DLL del sistema es antigua: actualiza Windows y el driver de la gráfica'],
  ['this processor does not have an instruction this version uses: choose a build for your processor', 'tu procesador no tiene una instrucción que usa esta versión: hace falta una compilada para él'],
  ['the preparation crashed (often the graphics driver): update the driver and try again', 'la preparación se cerró de golpe (a menudo es el driver de la gráfica): actualízalo y vuelve a probar'],
  ['Windows ran out of memory: close other programs or enlarge the page file', 'Windows se quedó sin memoria: cierra programas o amplía el archivo de paginación'],
  ['the preparation stopped itself after an internal error', 'la preparación se paró por un error interno'],
  ['the preparation reported an error: its log says which', 'la preparación dio un error: su registro dice cuál'],
  ['the preparation failed', 'la preparación falló'],
  ['What was finished is kept.', 'Lo ya hecho se conserva.'],
  ['close the game before preparing', 'cierra el juego antes de preparar'],
  ['close the game before changing the saved games', 'cierra el juego antes de cambiar las partidas'],
  ['there are no saved games yet', 'todavía no hay partidas guardadas'],
  ['the name of the copy is not valid', 'el nombre de la copia no es válido'],
  ['the copy failed, nothing was changed', 'la copia falló, no se cambió nada'],
  ['close the game first', 'cierra antes el juego y la preparación'],
  ['close the game (or wait for the preparation) before installing or removing a version', 'cierra el juego primero (o espera a que acabe la preparación) antes de instalar o quitar una versión'],
  ['the game folder does not exist', 'esa carpeta del juego no existe'],
  ["this version takes these settings only in the game's F10 menu", 'esta versión solo toma estos ajustes en el menú del propio juego (F10)'],
  ['the game is already running', 'el juego ya está abierto: ciérralo antes de arrancarlo otra vez'],
  ['no newer launcher', 'no hay un launcher más nuevo'],
  ['unexpected download address', 'dirección de descarga inesperada: no se descargó nada'],
  ['invalid graphics card', 'gráfica no válida'],
  ["the download does not match the project web's SHA-256: nothing was changed", 'la descarga no coincide con el SHA-256 de la web del proyecto: no se cambió nada'],
  ['unexpected download', 'la descarga no es la esperada: no se cambió nada'],
];
const errText = (e) => (lang === 'es' ? ERRORS_ES.reduce((s, [en, es]) => s.replace(en, es), String(e)) : String(e));

let state = null;
let releases = [];
let filter = 'all';
const busy = new Set();

function applyLang() {
  document.documentElement.lang = lang;
  $$('[data-i18n]').forEach((el) => { el.textContent = t(el.dataset.i18n); });
  $$('[data-i18n-ph]').forEach((el) => { el.placeholder = t(el.dataset.i18nPh); });
  $$('[data-i18n-tt]').forEach((el) => { const s = t(el.dataset.i18nTt); el.title = s; el.setAttribute('aria-label', s); });
  $$('.lang button').forEach((b) => { b.classList.toggle('active', b.dataset.lang === lang); b.setAttribute('aria-pressed', String(b.dataset.lang === lang)); });
  renderChecks(); renderReleases(); renderProfiles(); renderAnalysis(); renderPerf(); renderSaves(); renderCache(); renderPreplay(); renderSizes(); renderStorage(); renderGpu(); renderPlayNotes(); renderF10(); renderGameSettings();
}

// Pictures that turn the PC upscaler off (engine PICTURE_MODES): frame generation needs one.
const NO_UPSCALER_PICTURES = ['series-s', '1080p-to-1440p', 'native-1440p', 'series-x'];

function renderPlayNotes() {
  if (!state) return;
  $('#play-hdr-note').hidden = !(state.windows_hdr === false && state.launcher_switches && !state.config.hdr_off);
  const upscaler = state.f10?.length ? (state.config.f10?.upscaler || '') : '';
  const off = upscaler === 'off' || (!upscaler && state.picture_modes && NO_UPSCALER_PICTURES.includes(state.config.own_picture));
  const fg = state.config.frame_generator;
  $('#play-fg-note').hidden = !(off && (fg === 'fsr' || fg === 'xess'));
}

const f10Text = (key, fallback) => (t(key) === key ? fallback : t(key));
const f10Value = (row, value) => f10Text(`f10.v.${row}.${value}`, f10Text(`f10.v.${value}`, value));

// The rows the launcher's backend says work with this version and card; the first choice of each
// sends nothing.
function renderF10() {
  if (!state) return;
  const rows = state.f10 || [];
  const panel = $('#f10-panel');
  panel.hidden = !rows.length;
  const chosen = state.config.f10 || {};
  const rtOff = state.config.rt_chosen && !state.config.ray_tracing;
  const box = $('#f10-groups');
  const focused = document.activeElement?.id;
  box.replaceChildren();
  let grid = null; let group = '';
  for (const row of rows) {
    if (row.group !== group) {
      group = row.group;
      const head = document.createElement('h3'); head.textContent = t(`f10.g.${group}`);
      grid = document.createElement('div'); grid.className = 'f10-grid';
      box.append(head, grid);
    }
    const field = document.createElement('div'); field.className = 'field';
    const label = document.createElement('label'); label.htmlFor = `f10-${row.key}`; label.textContent = t(`f10.k.${row.key}`);
    const select = document.createElement('select'); select.id = `f10-${row.key}`;
    select.append(new Option(t('pic.game'), ''));
    for (const v of row.values) select.append(new Option(f10Value(row.key, v), v));
    select.value = row.values.includes(chosen[row.key]) ? chosen[row.key] : '';
    select.disabled = row.group === 'rt' && rtOff;
    select.onchange = (e) => {
      const f10 = { ...state.config.f10 };
      if (e.target.value) f10[row.key] = e.target.value; else delete f10[row.key];
      saveConfig({ f10 });
    };
    field.append(label, select);
    const note = f10Text(`f10.n.${row.key}`, '');
    if (note) { const small = document.createElement('small'); small.textContent = note; field.append(small); }
    grid.append(field);
  }
  const count = rows.filter((r) => r.values.includes(chosen[r.key])).length;
  $('#f10-count').textContent = count ? t('f10.count').replace('{n}', count) : '';
  if (focused?.startsWith('f10-')) document.getElementById(focused)?.focus();
}

// ---------------------------------------------------------------------------------------------
// V3.0: one source of truth for the game's settings. A version with a settings schema (the engine's
// settings.schema.json) has its rows built here from the schema; the values live in the engine's
// settings.ini and the launcher only reads and writes that file (or sends a request to a running game).
// ---------------------------------------------------------------------------------------------
Object.assign(STRINGS.es, {
  'gs.title': 'Ajustes del juego', 'gs.advanced': 'Avanzado', 'gs.default': 'Por defecto',
  'gs.note': 'Estos ajustes son los del menú F10 del juego y el mismo archivo (settings.ini): lo que cambies aquí aparece en F10 y lo que cambies en F10 aparece aquí. Con el juego abierto se aplican al momento o en el siguiente arranque.',
  'gs.origin.file': 'tu elección', 'gs.origin.default': 'por defecto', 'gs.origin.forced': 'forzado', 'gs.origin.suggested': 'sugerido', 'gs.origin.preset': 'por un preset',
  'gs.locked': 'BLOQUEADO', 'gs.pending': 'en el siguiente arranque', 'gs.restart': 'al reiniciar', 'gs.inuse': 'en uso',
  'gs.toast.pending': 'Guardado: se aplica en el siguiente arranque.', 'gs.toast.sent': 'Enviado al juego: se aplicará en cuanto lo recoja.', 'gs.toast.applied': 'Aplicado en el juego.',
  'gs.ps5.on': 'Activado: el juego usa el preset PS5.', 'gs.ps5.off': 'Desactivado (apagado de forma explícita).',
  'gs.rt.note': 'Atajo del ajuste «Nivel de ray tracing»: activado = completo, apagado = sin ray tracing.',
  'gs.missing': 'Faltan textos de este ajuste en un idioma: se muestra el otro.',
});
Object.assign(STRINGS.en, {
  'gs.title': 'Game settings', 'gs.advanced': 'Advanced', 'gs.default': 'Default',
  'gs.note': 'These are the same settings as the in-game F10 menu and the same file (settings.ini): what you change here shows in F10 and what you change in F10 shows here. With the game open they apply at once or at the next start.',
  'gs.origin.file': 'your choice', 'gs.origin.default': 'default', 'gs.origin.forced': 'forced', 'gs.origin.suggested': 'suggested', 'gs.origin.preset': 'by a preset',
  'gs.locked': 'LOCKED', 'gs.pending': 'at the next start', 'gs.restart': 'on restart', 'gs.inuse': 'in use',
  'gs.toast.pending': 'Saved: it applies at the next start.', 'gs.toast.sent': 'Sent to the game: it applies as soon as it picks it up.', 'gs.toast.applied': 'Applied in the game.',
  'gs.ps5.on': 'On: the game uses the PS5 preset.', 'gs.ps5.off': 'Off (explicitly turned off).',
  'gs.rt.note': 'Shortcut for the "Ray tracing level" setting: on = full, off = no ray tracing.',
  'gs.missing': 'A text of this setting is missing in one language: the other one is shown.',
});

// Tradução PT-BR das configurações dinâmicas vindas do settings.schema.json do jogo.
Object.assign(STRINGS.pt, {
  'gs.g.display':'Tela', 'gs.g.upscaling':'Upscaling', 'gs.g.rt':'Ray tracing',
  'gs.g.textures':'Texturas e memória', 'gs.g.quality':'Predefinição de qualidade', 'gs.g.game':'Jogo',
  'gs.k.picture_mode':'Modo de imagem', 'gs.k.hdr':'HDR10', 'gs.k.vsync':'Sincronização vertical (V-Sync)',
  'gs.k.upscaler':'Upscaler', 'gs.k.frame_generation':'Geração de quadros', 'gs.k.frame_generator':'Tecnologia de geração de quadros',
  'gs.k.ray_tracing':'Nível de ray tracing', 'gs.k.texture_preset':'Qualidade das texturas',
  'gs.k.texture_detail':'Detalhamento das texturas', 'gs.k.vram_target':'Limite de uso da memória de vídeo (VRAM)',
  'gs.k.bogdy_preset':'Predefinição PS5', 'gs.k.weather_fix':'Correção do clima dinâmico',
  'gs.k.engine_version':'Versão do mecanismo', 'gs.k.internal_flag':'Opção interna', 'gs.k.f10_only':'Somente no menu F10',
  'gs.about.picture_mode':'Escolha o perfil de imagem do jogo. A alteração exige reiniciar o jogo.',
  'gs.about.hdr':'Define o uso de HDR na imagem.', 'gs.about.vsync':'Sincroniza os quadros com a taxa de atualização da tela.',
  'gs.about.upscaler':'Escolha a tecnologia de upscaling usada pelo jogo.',
  'gs.about.frame_generation':'Define o multiplicador de geração de quadros.',
  'gs.about.frame_generator':'Escolha a tecnologia usada para gerar quadros adicionais.',
  'gs.about.ray_tracing':'Define o nível de ray tracing. A alteração exige reiniciar o jogo.',
  'gs.about.texture_preset':'Aplica uma predefinição de qualidade e uso de memória das texturas.',
  'gs.about.texture_detail':'Ajusta o nível de detalhes das texturas.',
  'gs.about.vram_target':'Define a porcentagem da VRAM que o jogo pode utilizar.',
  'gs.about.bogdy_preset':'Aplica a predefinição de qualidade inspirada no PS5.',
  'gs.about.weather_fix':'Ativa ou desativa a correção do clima dinâmico.',
  'gs.v.off':'Desativado', 'gs.v.on':'Ativado', 'gs.v.auto':'Automático', 'gs.v.default':'Padrão',
  'gs.v.fsr':'AMD FSR', 'gs.v.xess':'Intel XeSS', 'gs.v.dlss':'NVIDIA DLSS',
  'gs.v.2x':'2x', 'gs.v.3x':'3x', 'gs.v.4x':'4x', 'gs.v.6x':'6x',
  'gs.v.lite':'Leve', 'gs.v.full':'Completo', 'gs.v.max':'Máximo', 'gs.v.balanced':'Equilibrado',
  'gs.v.8gb':'Perfil para 8 GB de VRAM', 'gs.v.ps5':'PS5',
  'gs.v.60%':'60%', 'gs.v.70%':'70%', 'gs.v.75%':'75%', 'gs.v.80%':'80%', 'gs.v.88%':'88%',
  'gs.v.1 level down':'1 nível abaixo', 'gs.v.2 levels down':'2 níveis abaixo',
});


Object.assign(STRINGS.pt, {
  // Traduções das opções e descrições que vêm do settings.schema.json.
  'gs.title': 'Configurações do jogo', 'gs.advanced': 'Avançado', 'gs.default': 'Padrão',
  'gs.g.display': 'Tela', 'gs.g.upscaling': 'Escalonamento de imagem',
  'gs.g.rt': 'Ray tracing', 'gs.g.textures': 'Texturas e memória',
  'gs.g.quality': 'Predefinição de qualidade', 'gs.g.game': 'Jogo',
  'gs.k.language': 'Idioma',
  'gs.k.resolution': 'Resolução',
  'gs.k.display_mode': 'Modo de janela',
  'gs.k.frame_rate': 'Limite de taxa de quadros',
  'gs.k.hdr': 'HDR10',
  'gs.k.vsync': 'Sincronização vertical (V-Sync)',
  'gs.k.upscaler': 'Upscaler',
  'gs.k.upscaler_mode': 'Modo do upscaler',
  'gs.k.upscaler_sharpening': 'Nitidez do upscaler',
  'gs.k.frame_generation': 'Geração de quadros',
  'gs.k.frame_generator': 'Tecnologia de geração de quadros',
  'gs.k.ray_tracing': 'Nível de ray tracing',
  'gs.k.texture_preset': 'Qualidade das texturas',
  'gs.k.texture_detail': 'Detalhamento das texturas',
  'gs.k.vram_target': 'Limite de uso da memória de vídeo (VRAM)',
  'gs.k.bogdy_preset': 'Predefinição PS5',
  'gs.k.weather_fix': 'Correção do clima dinâmico',
  'gs.k.engine_version': 'Versão do mecanismo',
  'gs.k.internal_flag': 'Opção interna',
  'gs.k.f10_only': 'Disponível somente no menu F10',
  'gs.about.language': 'Define o idioma dos menus e da interface do jogo.',
  'gs.about.resolution': 'Define a resolução de saída do jogo. A alteração exige reiniciar o jogo.',
  'gs.about.display_mode': 'Tela cheia ocupa todo o monitor; o modo em janela sem bordas permite alternar de janela sem minimizar o jogo.',
  'gs.about.frame_rate': 'Define o limite de quadros por segundo. A opção ilimitada permite que o jogo renderize o máximo possível.',
  'gs.about.hdr': 'Define o uso de HDR na imagem.',
  'gs.about.vsync': 'Sincroniza os quadros com a taxa de atualização da tela.',
  'gs.about.upscaler': 'Escolha a tecnologia de upscaling usada pelo jogo.',
  'gs.about.upscaler_mode': 'Define o equilíbrio entre qualidade de imagem e desempenho.',
  'gs.about.upscaler_sharpening': 'Ajusta a nitidez aplicada à imagem pelo upscaler.',
  'gs.about.frame_generation': 'Define o multiplicador de geração de quadros.',
  'gs.about.frame_generator': 'Escolha a tecnologia usada para gerar quadros adicionais.',
  'gs.about.ray_tracing': 'Define o nível de ray tracing. A alteração exige reiniciar o jogo.',
  'gs.about.texture_preset': 'Aplica uma predefinição de qualidade e uso de memória das texturas.',
  'gs.about.texture_detail': 'Ajusta o nível de detalhes das texturas.',
  'gs.about.vram_target': 'Define a porcentagem da VRAM que o jogo pode utilizar.',
  'gs.about.bogdy_preset': 'Aplica a predefinição de qualidade inspirada no PS5.',
  'gs.about.weather_fix': 'Ativa ou desativa a correção do clima dinâmico.',
  'gs.v.off': 'Desativado', 'gs.v.on': 'Ativado', 'gs.v.auto': 'Automático',
  'gs.v.default': 'Padrão', 'gs.v.fullscreen': 'Tela cheia',
  'gs.v.borderless': 'Sem bordas', 'gs.v.windowed': 'Em janela',
  'gs.v.unlimited': 'Ilimitado',
  'gs.v.fsr': 'AMD FSR', 'gs.v.xess': 'Intel XeSS', 'gs.v.dlss': 'NVIDIA DLSS',
  'gs.v.2x': '2x', 'gs.v.3x': '3x', 'gs.v.4x': '4x', 'gs.v.6x': '6x',
  'gs.v.lite': 'Leve', 'gs.v.full': 'Completo', 'gs.v.max': 'Máximo',
  'gs.v.balanced': 'Equilibrado', 'gs.v.quality': 'Qualidade',
  'gs.v.ultra quality': 'Ultra qualidade', 'gs.v.performance': 'Desempenho',
  'gs.v.ultra performance': 'Ultra desempenho',
  'gs.v.8gb': 'Perfil para 8 GB de VRAM', 'gs.v.ps5': 'PS5',
  'gs.v.60%': '60%', 'gs.v.70%': '70%', 'gs.v.75%': '75%',
  'gs.v.80%': '80%', 'gs.v.88%': '88%',
  'gs.v.1 level down': '1 nível abaixo', 'gs.v.2 levels down': '2 níveis abaixo',
  'gs.origin.file': 'sua escolha', 'gs.origin.default': 'padrão',
  'gs.origin.forced': 'forçado', 'gs.origin.suggested': 'sugerido',
  'gs.origin.preset': 'por uma predefinição',
  'gs.locked': 'BLOQUEADO', 'gs.pending': 'no próximo início',
  'gs.restart': 'ao reiniciar', 'gs.inuse': 'em uso',
  'gs.toast.pending': 'Salvo: será aplicado na próxima inicialização.',
  'gs.toast.sent': 'Enviado ao jogo: será aplicado assim que o jogo receber a alteração.',
  'gs.toast.applied': 'Aplicado no jogo.',
  'gs.ps5.on': 'Ativado: o jogo está usando a predefinição PS5.',
  'gs.ps5.off': 'Desativado explicitamente.',
  'gs.rt.note': 'Atalho para o ajuste “Nível de ray tracing”: ativado = completo; desativado = sem ray tracing.',
  'gs.missing': 'Falta a tradução deste ajuste; o outro idioma será exibido.',
});

let gs = null; // { tag, schema, rows, values } of the version the page shows, or null (old path)
let gsBusy = false;
let gsAgain = false; // a refresh asked while one was running: done right after it
const gsRow = (key) => gs?.rows?.find((r) => r.key === key);
const gsSchemaRow = (key) => gs?.schema?.settings?.find((s) => s.key === key);
const gsFile = (key) => gs?.values?.file?.[key] ?? 'default';
const gsEffective = (key) => gs?.values?.effective?.settings?.[key] || null;
// What a row shows: what the running game says it uses, else what the file says.
const gsShown = (key) => gsEffective(key)?.value ?? gsFile(key);
const gsLang = (o) => (o && (o[lang] || o.en || o.es)) || '';
const gsText = (key, fallback = '') => {
  const translated = t(`gs.${key}`);
  return translated === `gs.${key}` ? fallback : translated;
};
function gsValueLabel(row, value) {
  if (value === 'default') return t('gs.default');
  const translated = gsText(`v.${value}`);
  if (translated) return translated;
  return row.value_labels?.[lang]?.[value] ?? row.value_labels?.en?.[value] ?? f10Text(`f10.v.${value}`, value);
}
// The version the page shows (the chosen one when installed, else the newest).
function gsTag() {
  const inst = state?.installed || [];
  const sel = state?.config?.selected;
  return inst.includes(sel) ? sel : inst[inst.length - 1] || '';
}

async function gsLoad(reloadSchema) {
  if (!state?.game_settings) { if (gs) { gs = null; renderGameSettings(); } return; }
  const tag = gsTag();
  if (!tag) return;
  if (gsBusy) { gsAgain = true; return; }
  gsBusy = true;
  try {
    if (!gs || gs.tag !== tag || reloadSchema) {
      const r = await invoke('game_settings_schema', { tag });
      gs = r.single_source ? { tag, schema: r.schema, rows: r.rows, values: null } : null;
    }
    if (gs) gs.values = await invoke('game_settings_values', { tag });
  } catch (e) { gs = null; toast(errText(e), 'err'); }
  finally { gsBusy = false; }
  renderGameSettings();
  if (gsAgain) { gsAgain = false; gsLoad(false); }
}

// Changes settings; the result of each key (saved, applied, pending, sent, refused) is said once.
async function gsSet(changes) {
  if (!gs) return false;
  let ok = true;
  try {
    const res = await invoke('game_settings_set', { tag: gs.tag, changes });
    const refused = res.filter((r) => r.status === 'refused');
    if (refused.length) { ok = false; toast(refused.map((r) => `${r.key}: ${r.message || ''}`).join(' · '), 'err'); }
    else if (res.some((r) => r.status === 'sent')) toast(t('gs.toast.sent'), 'ok');
    else if (res.some((r) => r.status === 'pending')) toast(t('gs.toast.pending'), 'ok');
    else if (res.some((r) => r.status === 'applied')) toast(t('gs.toast.applied'), 'ok');
    else toast(t('saved'), 'ok');
  } catch (e) { ok = false; toast(errText(e), 'err'); }
  await gsLoad(false);
  return ok;
}

// The ray tracing shortcut and the PS5 switch read the same keys the rows do.
function gsRtOn() {
  const v = gsShown('ray_tracing');
  if (v !== 'default') return v !== 'off';
  return (gsSchemaRow('ray_tracing')?.layer_default ?? 'full') !== 'off';
}

function gsField(row) {
  const field = document.createElement('div'); field.className = 'field gs-field';
  const label = document.createElement('label'); label.htmlFor = `gs-${row.key}`; label.textContent = gsText(`k.${row.key}`, gsLang(row.label) || row.key);
  field.append(label);
  const eff = gsEffective(row.key);
  const file = gsFile(row.key);
  const locked = eff?.lock || '';
  if (row.kind === 'info' || !row.choices.length) {
    const v = document.createElement('div'); v.className = 'gs-info'; v.textContent = eff?.value ?? (file === 'default' ? '' : file);
    field.append(v);
  } else {
    const select = document.createElement('select'); select.id = `gs-${row.key}`;
    const shown = file;
    const choices = row.choices.includes(shown) ? row.choices : [...row.choices, shown];
    for (const v of choices) select.append(new Option(gsValueLabel(row, v), v));
    select.value = shown;
    select.disabled = !!row.read_only || !!locked;
    select.onchange = (e) => gsSet({ [row.key]: e.target.value });
    field.append(select);
  }
  // Where the value comes from, what locks it, what waits for a restart.
  const marks = document.createElement('div'); marks.className = 'gs-marks';
  const origin = eff?.origin || (file === 'default' ? 'default' : 'file');
  const badge = document.createElement('span'); badge.className = `gs-badge gs-origin-${origin}`; badge.textContent = t(`gs.origin.${origin}`) === `gs.origin.${origin}` ? origin : t(`gs.origin.${origin}`);
  marks.append(badge);
  if (eff && eff.value !== undefined && eff.value !== file && !(file === 'default' && eff.origin === 'default')) {
    const used = document.createElement('span'); used.className = 'gs-used'; used.textContent = `${t('gs.inuse')}: ${gsValueLabel(row, String(eff.value))}`;
    marks.append(used);
  }
  if (locked) {
    const lock = document.createElement('span'); lock.className = 'gs-lock'; lock.textContent = `${t('gs.locked')}: ${locked}`;
    marks.append(lock);
  }
  if (eff?.pending) {
    const p = document.createElement('span'); p.className = 'gs-pending'; p.textContent = t('gs.pending');
    marks.append(p);
  } else if (row.apply === 'restart') {
    const r = document.createElement('span'); r.className = 'gs-restart'; r.textContent = t('gs.restart');
    if (row.restart_reason) r.title = row.restart_reason;
    marks.append(r);
  }
  field.append(marks);
  const about = gsText(`about.${row.key}`, gsLang(row.about));
  if (about) { const small = document.createElement('small'); small.textContent = about; field.append(small); field.title = about; }
  return field;
}

function renderGameSettings() {
  const panel = $('#gs-panel');
  if (!panel) return;
  const on = !!(gs && gs.rows);
  panel.hidden = !on;
  const ps5Switch = $('#gs-ps5-switch');
  if (ps5Switch) ps5Switch.hidden = true;
  if (!on) return;
  // Controls the schema replaces on the Play page: the old ones stay hidden for this version.
  for (const id of ['#play-fg-field', '#play-quality-field', '#play-hdr-field']) { const e = $(id); if (e) e.hidden = true; }
  if (gsRow('ultrawide')) $('#play-ultrawide-field').hidden = true;
  const pic = $('#play-picture')?.closest('.field'); if (pic) pic.hidden = true;
  // The PS5 preset: a switch of its own on the Play page, writing bogdy_preset=ps5 or an explicit bogdy_preset=off.
  const ps5Row = gsRow('bogdy_preset');
  if (ps5Switch) {
    ps5Switch.hidden = !ps5Row;
    const eff = gsEffective('bogdy_preset');
    const box = $('#gs-ps5'); box.checked = gsShown('bogdy_preset') === 'ps5'; box.disabled = !!eff?.lock;
    $('#gs-ps5-note').textContent = eff?.lock ? `${t('gs.locked')}: ${eff.lock}` : t(box.checked ? 'gs.ps5.on' : 'gs.ps5.off');
    ps5Switch.title = t('ps5.tip');
  }
  // One ray tracing control: the old switch is a shortcut of the "ray_tracing" row (full / off).
  const rtRow = gsRow('ray_tracing');
  for (const sw of [$('#play-rt-switch'), $('#rt-switch')]) if (sw) sw.hidden = !rtRow;
  for (const id of ['#rt-missing', '#rt-wins']) { const e = $(id); if (e) e.hidden = true; }
  if (rtRow) {
    const rtLock = gsEffective('ray_tracing')?.lock;
    for (const box of [$('#play-rt'), $('#ray-tracing')]) { box.checked = gsRtOn(); box.disabled = !!rtLock; }
    const note = $('#rt-note'); if (note) { note.hidden = false; note.textContent = t('gs.rt.note'); }
  }
  // The rows, by group; advanced and expert rows behind the toggle.
  const advanced = $('#gs-advanced').checked;
  const box = $('#gs-groups');
  const focused = document.activeElement?.id;
  box.replaceChildren();
  for (const group of gs.schema.groups) {
    const rows = gs.rows.filter((r) => r.group === group.id && r.special !== 'ps5' && (advanced || r.level === 'basic'));
    if (!rows.length) continue;
    const head = document.createElement('h3'); head.textContent = gsText(`g.${group.id}`, gsLang(group.label) || group.id);
    const grid = document.createElement('div'); grid.className = 'f10-grid';
    for (const row of rows) grid.append(gsField(row));
    box.append(head, grid);
  }
  if (focused?.startsWith('gs-')) document.getElementById(focused)?.focus();
}

function wireGameSettings() {
  try { $('#gs-advanced').checked = localStorage.getItem('gs.advanced') === '1'; } catch { /* private mode */ }
  $('#gs-advanced').onchange = (e) => { try { localStorage.setItem('gs.advanced', e.target.checked ? '1' : '0'); } catch { /* not kept */ } renderGameSettings(); };
  $('#gs-ps5').onchange = async (e) => {
    const on = e.target.checked;
    if (on && state?.preset_ps5?.low_vram && !await ask(fill(t('ps5.asklow'), { gb: Math.round((state.preset_ps5.vram_mb || 0) / 1024) }))) { e.target.checked = false; return; }
    if (!await gsSet({ bogdy_preset: on ? 'ps5' : 'off' })) renderGameSettings();
  };
  // A running game answers within seconds: its values are read again while it is open.
  setInterval(() => { if (gs?.values?.game_open && !document.hidden) gsLoad(false); }, 3000);
}
function toast(msg, kind = '', ms = 4500) {
  const el = $('#toast');
  el.textContent = msg; el.className = `toast ${kind}`; el.hidden = false;
  clearTimeout(toast.timer); toast.timer = setTimeout(() => { el.hidden = true; }, ms);
}

// Launcher 2.0.0: downloads and updates come from the project web. Said once per PC (the page's own storage).
function sayWebMoved() {
  try { if (localStorage.getItem('webMoved200')) return; localStorage.setItem('webMoved200', '1'); } catch { return; }
  toast(t('web.moved'), 'ok', 14000);
}

// Yes/No question in a native window. Never use window.confirm/alert/prompt here: the dialog plugin
// turns them into promises (a bare `if (!confirm(...))` never stops), and prompt() has no Tauri side.
// A failed dialog counts as "No", so nothing destructive happens without an answer.
async function ask(message) {
  try {
    return await T.dialog.confirm(String(message), { title: 'VIctory Bogdy', kind: 'warning', okLabel: t('yes'), cancelLabel: t('no') });
  } catch (e) { toast(String(e), 'err'); return false; }
}

// A short text asked for inside the launcher's own window; null when cancelled.
function askText(label) {
  const dlg = $('#text-dialog'); const input = $('#text-dialog-input');
  $('#text-dialog-label').textContent = label; input.value = '';
  return new Promise((resolve) => {
    dlg.onclose = () => resolve(dlg.returnValue === 'ok' ? input.value : null);
    dlg.returnValue = '';
    try { dlg.showModal(); input.focus(); } catch { resolve(null); }
  });
}

function show(view) {
  $$('.nav[data-view]').forEach((b) => {
    b.classList.toggle('active', b.dataset.view === view);
    if (b.dataset.view === view) b.setAttribute('aria-current', 'page'); else b.removeAttribute('aria-current');
  });
  $('main').scrollTop = 0;
  $$('.view').forEach((v) => v.classList.toggle('active', v.id === `view-${view}`));
  if (view === 'versions' && !releases.length) loadReleases();
  if (view === 'news') loadNews();
  if (view === 'saves') loadSaves();
  if (view === 'storage') loadStorage();
  if (view === 'pc' && !analysis) analyse();
  if (view === 'perf') loadPerf();
  if (view === 'mobile') loadMobile();
  if (view === 'mods') loadMods();
}

Object.assign(STRINGS.es, {
  'pwsh.busy': 'Descargando y verificando PowerShell 7…',
  'pwsh.retry': 'PowerShell 7 · Reintentar',
  'pwsh.ready': 'PowerShell 7 está listo.',
  'pwsh.error': 'No se pudo instalar PowerShell 7. Pulsa Reintentar. ',
});
Object.assign(STRINGS.en, {
  'pwsh.busy': 'Downloading and verifying PowerShell 7…',
  'pwsh.retry': 'PowerShell 7 · Retry',
  'pwsh.ready': 'PowerShell 7 is ready.',
  'pwsh.error': 'Could not install PowerShell 7. Click Retry. ',
});

// Startup, install and Play can overlap. Share one download and leave a retry control on failure.
let shellTask = null, shellError = '';
function ensureShell() {
  if (state.platform === 'linux' || state.pwsh_ok) return Promise.resolve(state.pwsh_ok);
  if (shellTask) return shellTask;
  shellError = '';
  shellTask = Promise.resolve().then(() => invoke('ensure_pwsh')).then((installed) => {
    state.pwsh_ok = true;
    if (installed) toast(t('pwsh.ready'), 'ok');
    return true;
  }).catch((e) => {
    shellError = errText(e);
    toast(t('pwsh.error') + shellError, 'err');
    return false;
  }).finally(() => { shellTask = null; renderChecks(); });
  renderChecks();
  return shellTask;
}

let starting = false;
function renderChecks() {
  if (!state) return;
  const box = $('#checks'); box.replaceChildren();
  // The table file is asked for only by versions before beta.23 (later ones carry it).
  const items = [
    [state.game_ok, 'chk.game', 'settings'], ...(state.tables_needed ? [[state.tables_ok, 'chk.tables', 'settings']] : []),
    // Linux (experimental): bash and umu-run start the game, under a Proton the launcher can find.
    ...(state.platform === 'linux'
      ? [[state.pwsh_ok, 'chk.runner', null], [!!state.proton, 'chk.proton', null]]
      : [[state.pwsh_ok, state.pwsh_ok ? 'chk.pwsh' : shellTask ? 'pwsh.busy' : 'pwsh.retry', 'shell']]),
    [state.installed.length > 0, 'chk.version', 'versions'],
  ];
  const note = $('#own-note');
  if (note) { note.hidden = !state.self_contained; note.textContent = t('own.note'); }
  const tf = $('#tables-field'); if (tf) tf.hidden = !state.tables_needed;
  for (const [ok, key, go] of items) {
    // A failed check that leads somewhere is a button, so the keyboard reaches it too.
    const c = document.createElement(!ok && go ? 'button' : 'div');
    c.className = `chip ${ok ? 'ok' : 'bad'}`;
    c.append(document.createElement('i'), document.createTextNode(t(key)));
    if (!ok && go === 'shell') {
      c.disabled = !!shellTask;
      c.onclick = ensureShell;
      c.setAttribute('aria-busy', String(c.disabled));
      if (shellError) c.title = shellError;
    } else if (!ok && go) c.onclick = () => show(go);
    box.append(c);
  }
  const sel = $('#play-version'); const keep = state.config.selected; sel.replaceChildren();
  const tags = [...state.installed].reverse();
  if (!tags.length) { const o = new Option(t('noVersion'), ''); sel.append(o); }
  for (const tag of tags) sel.append(new Option(versionLabel(tag), tag));
  if (tags.includes(keep)) sel.value = keep;
  const runnerReady = state.platform === 'linux' ? state.pwsh_ok && state.proton : !shellTask;
  $('#btn-play').disabled = preparing || starting || !(state.game_ok && runnerReady && tags.length);
  renderRollback();
}

function renderSettings() {
  const s = state.settings;
  // From beta23 the version keeps its own picture (Series X, the engine's own, until chosen);
  // the earlier ones the F10 menu's.
  // V2.3: the Xbox modes, or "" for what the game's own menu says.
  const inMenu = $('#play-picture option[value=""]');
  inMenu.hidden = inMenu.disabled = !state.picture_modes;
  $('#play-picture').value = state.picture_modes ? (state.config.own_picture || '')
    : state.self_contained ? (state.config.own_picture || 'series-x') : (s.VICTORY_MENU_PICTURE || 'series-s-fsr');
  // Only what the chosen version takes (its own table): the rest is hidden, never saved.
  $$('select[data-key]').forEach((el) => {
    const takes = allowedOf(el.dataset.key);
    el.closest('.field').hidden = !takes.length;
    [...el.options].forEach((o) => { o.hidden = o.disabled = !takes.includes(o.value); });
    const v = s[el.dataset.key]; const first = el.dataset.default ?? el.options[0].value;
    el.value = [...el.options].some((o) => o.value === v && !o.disabled) ? v : first;
  });
  $$('input[type=checkbox][data-key]').forEach((el) => {
    el.closest('.switch').hidden = !allowedOf(el.dataset.key).length;
    const v = s[el.dataset.key];
    // Not saved, or saved empty where "off" has a value of its own: the start's own default.
    const unset = v === undefined || (v === '' && el.dataset.on !== '' && offValue(el) !== '');
    el.checked = unset ? defaultOn(el) : v === el.dataset.on;
  });
  const note = $('#settings-version');
  if (note) { note.hidden = !state.config.selected; note.textContent = t('settings.version') + versionLabel(state.config.selected); }
  $('#game-dir').value = state.config.game_dir; $('#install-dir').value = state.versions_path || ''; $('#tables-path').value = state.config.tables_path;
  $('#skip-prep').checked = state.config.skip_preparation;
  $('#skip-intro').checked = !!state.config.skip_intro;
  $('#auto-update').checked = !state.config.auto_update_off;
  $('#local-shadows-box').hidden = !state.local_shadows_switch; $('#clean-local-shadows').checked = !state.config.clean_local_shadows_off;
  $('#cpu-build').value = state.config.cpu_build || '';
  // V2.2 on: what is not chosen here is left to the game's own menu (ray tracing: on there).
  const v22 = isV22(state.config.selected);
  const rtOn = state.config.ray_tracing || (v22 && !state.config.rt_chosen);
  $('#ray-tracing').checked = rtOn;
  $('#play-rt').checked = rtOn;
  for (const id of ['#play-fg', '#play-quality']) { const o = $(`${id} option[value=""]`); o.hidden = o.disabled = !v22; }
  $('#play-fg').value = state.config.frame_generator || (v22 ? '' : 'fsr');
  // "Always on" goes by name to V2.2 on; earlier ones are always sent the automatic HDR.
  const hdr = $('#play-hdr');
  hdr.options[0].dataset.i18n = v22 ? 'pic.game' : 'hdr.auto';
  hdr.options[0].textContent = t(hdr.options[0].dataset.i18n);
  hdr.options[1].hidden = hdr.options[1].disabled = !v22;
  hdr.value = state.config.hdr_off ? 'off' : (v22 && state.config.hdr_on ? 'on' : '');
  $('#play-quality').value = state.config.quality || (v22 ? '' : 'performance');
  $('#play-vehicle-camera').value = state.config.vehicle_auto_center || '';
  $('#play-vehicle-camera-field').hidden = !state.vehicle_auto_center_supported;
  $('#play-ultrawide').value = state.config.ultrawide || '';
  $('#play-ultrawide-field').hidden = !state.ultrawide_supported;
  // Only a start that takes them (V1.8 on) hands the frame generator, HDR and picture quality to the
  // engine; an earlier one clears them, so the controls would do nothing.
  const switches = !!state.launcher_switches;
  $('#play-fg-field').hidden = !switches; $('#play-quality-field').hidden = !switches || (!!state.picture_modes && !!state.config.own_picture); $('#play-hdr-field').hidden = !switches;
  renderPlayNotes();
  renderF10();
  renderGpu();
  // From beta23 the engine takes its FPS cap from the game's own menu: the launcher's select would do nothing.
  $('#cap-field').hidden = !!state.self_contained;
  $('#cap-own').hidden = !state.self_contained;
  // A version whose start never reads the settings file (V1.7, V1.8): every setting is in its F10 menu.
  const inGame = !!state.settings_in_game;
  // V1.8 takes the Play page's frame generator, HDR and image quality over the F10 menu: the note says so.
  $('#f1-own').dataset.i18n = switches ? 'f1.own.switches' : 'f1.own'; $('#f1-own').textContent = t($('#f1-own').dataset.i18n);
  // A profile changes nothing on V1.5-V1.7 (keys, texture room and ray tracing all unused there).
  const profiles = state.profiles_useful !== false;
  for (const id of ['#profile-field', '#profile-apply', '#profile-save', '#profile-delete']) $(id).hidden = !profiles;
  $('#profile-own').hidden = profiles;
  $('#f1-own').hidden = !inGame; $('#input-panel').hidden = inGame; $('#settings-note').hidden = inGame;
  $('#texture-room-field').hidden = !!state.texture_room_unused;
  renderRtNotes();
  $('#texture-room').value = state.config.texture_room; $('#texture-room-v').textContent = `${state.config.texture_room} %`;
  renderMemory();
  // Launcher 2.2.0: the PS5 preset is reachable from Settings too (not only from Analyze my PC).
  const ps5Box = $('#ps5-box'); if (ps5Box) ps5Box.replaceChildren(ps5Item());
  $('#launcher-version').textContent = `Launcher v${state.launcher_version}`;
  $('#close-on-play').checked = state.config.close_on_play !== false;
  // V3.0: a version with a settings schema builds its rows from it (last, so it wins over the old controls).
  if (!state.game_settings) gs = null; else if (!gs || gs.tag !== gsTag()) gsLoad(false);
  renderGameSettings();
}

// The chosen version's comparison sets (its PLAY_AMD.ps1); ray tracing needs its 'rt-lite'.
let versionSets = null;

async function loadExperiments() {
  const sel = $('#experiment'); if (!sel || !state) return;
  const tag = $('#play-version').value;
  const names = tag ? await invoke('experiments', { tag }).catch(() => []) : [];
  versionSets = names;
  sel.replaceChildren(new Option(t('exp.none'), ''));
  for (const n of names) sel.append(new Option(n, n));
  sel.value = names.includes(state.config.experiment) ? state.config.experiment : '';
  renderRtNotes();
}

// The chosen version is known and has nothing the ray tracing box would turn on.
const noRtSwitch = () => !isV22($('#play-version').value) && !!(versionSets && $('#play-version').value && !versionSets.includes('rt-lite'));

// Ray tracing over the test mode, said where both are chosen; and a version without it.
function renderRtNotes() {
  if (!state) return;
  const rt = state.config.ray_tracing;
  const has = !!versionSets && versionSets.includes('rt-lite');
  const none = noRtSwitch();
  $('#rt-note').textContent = isV22($('#play-version').value)
    ? (lang === 'es' ? 'Hasta que toques este interruptor decide el menú del juego (F10); después se aplica al iniciar. La calidad se ajusta en F10.' : lang === 'pt' ? 'Até você alterar esta opção, o menu do jogo (F10) decide; depois, ela será aplicada ao iniciar. Ajuste a qualidade no F10.' : 'Until you use this switch the in-game menu (F10) decides; after that it applies at startup. Adjust quality in F10.')
    : t('settings.rtnote');
  $('#rt-switch').hidden = none; $('#rt-note').hidden = none;
  $('#play-rt-switch').hidden = none;
  $('#rt-missing').hidden = !none;
  $('#rt-wins').hidden = !(rt && has && state.config.experiment);
  renderProfiles();
  renderAnalysis();
}

// Keep the three-component install key for paths, version checks and cache identity.
function versionLabel(tag) {
  return tag === 'v2.2.0' || tag === 'v2.2.0-carreteras' ? 'v2.20' : tag;
}

// The launcher is updated first (its own notice), then the engine: the engine notice waits for the
// launcher check and stays away while a launcher update is pending.
let launcherChecked = false, launcherPending = false;
// A newer engine than the one played, from the catalog: never installed without the player's click.
async function showNewVersion() {
  const box = $('#new-version'); if (!box || !state || !launcherChecked) return;
  box.hidden = true;
  if (launcherPending || busy.size) return;
  let u = null;
  try { u = await invoke('engine_update', { lang }); } catch { /* offline: nothing to say */ }
  if (!u || launcherPending || busy.size) return;
  const parts = [document.createTextNode(`${t('engUpd')}${u.name}${u.channel === 'stable' ? '' : ` (${t('ch.' + u.channel)})`} · ${(u.size / 1048576).toFixed(0)} MB. `)];
  const info = document.createElement('span'); info.className = 'muted small';
  info.textContent = [u.notes, t('engUpd.keep'), u.reprepare ? t('engUpd.reprep') : ''].filter(Boolean).join(' ');
  parts.push(info, document.createTextNode(' '));
  if (u.launcher_too_old) {
    const w = document.createElement('b'); w.textContent = t('engUpd.launcher'); parts.push(w);
  } else {
    const b = document.createElement('button'); b.className = 'ghost'; b.textContent = t('engUpd.btn');
    b.onclick = () => { show('versions'); install(u.tag); };
    parts.push(b);
  }
  box.replaceChildren(...parts); box.hidden = false;
}

// A newer Bogdy Menu in the menu's own repository: said once the launcher check is done, installed on a click.
async function showMenuUpdate() {
  const box = $('#menu-update'); if (!box || !launcherChecked) return;
  box.hidden = true;
  if (launcherPending) return;
  let u = null;
  try { u = await invoke('menu_update'); } catch { /* offline */ }
  if (!u) return;
  const b = document.createElement('button'); b.className = 'ghost'; b.textContent = t('menuUpd.btn');
  b.onclick = async () => {
    b.disabled = true;
    try { await invoke('mods_install', { id: 'bogdy' }); toast(t('menuUpd.done'), 'ok'); box.hidden = true; }
    catch (e) { toast(errText(e), 'err'); b.disabled = false; }
  };
  box.replaceChildren(document.createTextNode(`${t('menuUpd')}${u[0]} (${u[1]}). `), b); box.hidden = false;
}
// The values the chosen version takes for a key (its PLAY_AMD.ps1 table; the launcher's own without one).
const allowedOf = (key) => (state && state.allowed && state.allowed[key]) || [];
// A switch's "off": the first of its values (`0|`: "0", else unset) the version takes.
function offValue(el) {
  const all = el.dataset.off.split('|'); const takes = allowedOf(el.dataset.key);
  return all.find((v) => takes.includes(v)) ?? all[all.length - 1];
}
// `data-default="on"`, or `on:<value>`: on where the version takes that value as "off".
function defaultOn(el) {
  const d = el.dataset.default || '';
  return d === 'on' || (d.startsWith('on:') && allowedOf(el.dataset.key).includes(d.slice(3)));
}
const valueOf = (el) => (el.type === 'checkbox' ? (el.checked ? el.dataset.on : offValue(el)) : el.value);

// Saves these settings alone, over the file: what the F10 menu saved meanwhile stays.
async function saveSettings(changes) {
  try { state = await invoke('save_settings', { settings: changes }); renderSettings(); renderChecks(); }
  catch (e) { toast(String(e), 'err'); }
}

// Reads the settings file again: a change made in the F10 menu shows here without restarting the launcher.
let refreshing = false;
async function refreshState() {
  if (refreshing || !state) return;
  refreshing = true;
  try { state = await invoke('get_state'); renderSettings(); renderChecks(); loadCache(); loadPreplay(); gsLoad(false); }
  catch { /* the next focus tries again */ }
  finally { refreshing = false; }
}

// Returns whether it was saved, so a caller does not put its own toast over the error.
async function saveConfig(patch) {
  try { state = await invoke('save_config', { config: { ...state.config, ...patch } }); renderSettings(); renderChecks(); return true; }
  catch (e) { toast(errText(e), 'err'); return false; }
}

// The list comes newest first, betas included: the "latest" one is the first that is not a beta.
const latestRelease = () => releases.find((r) => !r.prerelease);

function renderReleases() {
  const list = $('#release-list'); if (!list) return; list.replaceChildren();
  const latest = latestRelease();
  const shown = releases.filter((r) => filter === 'all' || (filter === 'beta' && r.prerelease)
    || (filter === 'release' && !r.prerelease) || (filter === 'installed' && state?.installed.includes(r.tag)));
  if (!shown.length) { const d = document.createElement('div'); d.className = 'muted'; d.textContent = releases.length ? t('none') : t('loading'); list.append(d); return; }
  for (const r of shown) {
    const card = document.createElement('div'); card.className = 'panel release';
    const left = document.createElement('div');
    const h = document.createElement('h4'); h.textContent = r.name;
    const meta = document.createElement('div'); meta.className = 'meta';
    const b = document.createElement('span'); b.className = `badge ${r.prerelease ? 'beta' : 'rel'}`; b.textContent = r.prerelease ? t('beta') : t('release');
    const inst = state.installed.includes(r.tag);
    const facts = [versionLabel(r.tag), r.published ? new Date(r.published).toLocaleDateString(lang) : '', r.zip_size ? `${(r.zip_size / 1048576).toFixed(1)} MB` : ''];
    meta.append(b, document.createTextNode(` ${facts.filter(Boolean).join(' · ')} `));
    if (latest && r.tag === latest.tag) { const n = document.createElement('span'); n.className = 'badge rel'; n.textContent = t('latest'); meta.append(n); }
    if (inst) { const i = document.createElement('span'); i.className = 'badge inst'; i.textContent = t('installed'); meta.append(i); }
    left.append(h, meta);
    const actions = document.createElement('div'); actions.className = 'actions';
    if (inst) {
      const rm = document.createElement('button'); rm.className = 'ghost'; rm.textContent = t('remove');
      rm.onclick = async () => { if (!await ask(t('removeAsk'))) return; try { state = await invoke('uninstall_release', { tag: r.tag }); renderChecks(); renderReleases(); } catch (e) { toast(errText(e), 'err'); } };
      const pl = document.createElement('button'); pl.className = 'ghost'; pl.textContent = t('play.button');
      pl.onclick = () => { $('#play-version').value = r.tag; saveConfig({ selected: r.tag }); show('play'); };
      actions.append(rm, pl);
    } else {
      const ins = document.createElement('button'); ins.className = 'ghost'; ins.disabled = !r.installable || busy.has(r.tag);
      ins.textContent = r.installable ? t('install') : t('noZip');
      ins.onclick = () => install(r.tag, card);
      actions.append(ins);
    }
    const bar = document.createElement('div'); bar.className = 'bar'; bar.id = `bar-${r.tag.replaceAll('.', '_')}`; bar.hidden = !busy.has(r.tag); bar.append(document.createElement('div'));
    const det = document.createElement('details'); const sum = document.createElement('summary'); sum.textContent = t('notes');
    const pre = document.createElement('pre'); pre.textContent = r.notes; det.append(sum, pre);
    card.append(left, actions, bar, det);
    list.append(card);
  }
}

async function loadReleases(force = false) {
  // First paint at once from what is already known (no network); the fetch below then refreshes it.
  if (!releases.length) { try { releases = await invoke('list_releases', { lang, force: false, cached: true }); renderReleases(); } catch { /* the fetch below says why */ } }
  try { releases = await invoke('list_releases', { lang, force }); renderReleases(); showNewVersion(); }
  catch (e) {
    const list = $('#release-list');
    if (!releases.length) list.textContent = t('netErr') + String(e);
    toast(t('netErr') + e, 'err');
  }
}

async function install(tag) {
  busy.add(tag); renderReleases();
  try {
    state = await invoke('install_release', { tag });
    await saveConfig({ selected: tag });
    if (isV22(tag) && state.game_ok && !(await invoke('prepare_status', { tag })).prepared) {
      if (!(await ensureShell()) || preparing || starting) return;
      show('play');
      preparing = true;
      $('#btn-play').disabled = true;
      $('#prep-skip').hidden = true;
      $('#prep-cancel').hidden = false;
      $('#prep-tail').hidden = true;
      showPrep(t('prep.start'), null, tag);
      try {
        if (!(await ensureRuntime(tag))) { showPrep(t('pre.rtblock'), 0); return; }
        await invoke('prepare_version', { tag });
      } catch (e) {
        const stopped = String(e) === 'cancelled';
        showPrep(stopped ? t('prep.cancelled') : t('prep.fail') + errText(e), 0, '', !stopped);
        if (!stopped) repProblem = String(e);
        return;
      } finally {
        preparing = false;
        $('#prep-cancel').hidden = true;
        renderChecks();
      }
    }
    toast(`${versionLabel(tag)} ✓`, 'ok');
  }
  catch (e) {
    toast(errText(e), 'err');
    // A download or install that failed: the problem can be reported with the same guided flow.
    repProblem = String(e); showPrep(t('inst.fail') + errText(e), 0, '', true);
  }
  finally { busy.delete(tag); renderReleases(); renderChecks(); showNewVersion(); loadExperiments(); }
}

T.event.listen('launcher-progress', ({ payload }) => {
  const b = $('#launcher-update button'); if (!b || !payload.total) return;
  b.textContent = `${t('updating')} ${Math.min(100, (payload.done / payload.total) * 100).toFixed(0)} %`;
});

T.event.listen('install-progress', ({ payload }) => {
  const bar = document.getElementById(`bar-${payload.tag.replaceAll('.', '_')}`); if (!bar) return;
  bar.hidden = false;
  const pct = payload.total ? Math.min(100, (payload.done / payload.total) * 100) : 0;
  bar.firstChild.style.width = `${payload.stage === 'download' ? pct : 100}%`;
  bar.title = payload.stage === 'download' ? `${t('downloading')} ${pct.toFixed(0)} %` : t('extracting');
});

async function loadNews() {
  const box = $('#news'); box.textContent = t('loading');
  try {
    const text = await invoke('latest_news', { lang });
    const [title, ...rest] = text.trim().split('\n');
    const h = document.createElement('h1'); h.textContent = title;
    const p = document.createElement('div'); p.textContent = rest.join('\n').trim();
    box.replaceChildren(h, p);
  } catch (e) { box.textContent = t('netErr') + e; }
}

let autoTried = '';
async function checkUpdate() {
  try {
    const v = await invoke('launcher_update');
    if (!v) return;
    launcherPending = true;
    const el = $('#launcher-update'); el.hidden = false; el.replaceChildren(document.createTextNode(t('updateAvail') + v + ' '));
    const now = document.createElement('button'); now.className = 'ghost'; now.textContent = t('updateNow');
    now.onclick = async () => {
      if (preparing) { toast(t('prep.start'), 'err'); return; }
      now.disabled = true; now.textContent = t('updating');
      try { await invoke('update_launcher'); }
      catch (e) { toast(errText(e), 'err'); now.disabled = false; now.textContent = t('updateNow'); }
    };
    // On by default: the player is told and the launcher updates itself (never while preparing; once per version per session).
    if (!state?.config?.auto_update_off && !preparing && autoTried !== v) {
      autoTried = v; toast(fill(t('autoupd.now'), { v }), 'ok', 9000); now.disabled = true; now.textContent = t('updating');
      invoke('update_launcher', { auto: true }).catch((e) => { toast(t('autoupd.fail') + errText(e), 'err', 9000); now.disabled = false; now.textContent = t('updateNow'); });
    }
    const b = document.createElement('button'); b.className = 'ghost'; b.textContent = t('openReleases');
    b.onclick = () => invoke('open_link', { which: 'releases' }); el.append(now, document.createTextNode(' '), b);
  } catch { /* offline: nothing to say */ }
  finally { launcherChecked = true; showNewVersion(); showMenuUpdate(); }
}

function wire() {
  const win = T.window.getCurrentWindow();
  $('#btn-min').onclick = () => win.minimize();
  $('#btn-max').onclick = () => win.toggleMaximize();
  $('#btn-close').onclick = () => win.close();
  $$('.nav[data-view]').forEach((b) => { b.onclick = () => show(b.dataset.view); });
  $('#btn-discord').onclick = () => invoke('open_link', { which: 'discord' });
  $('#btn-web').onclick = () => invoke('open_link', { which: 'web' });
  $$('[data-link]').forEach((b) => { b.onclick = () => invoke('open_link', { which: b.dataset.link }); });
  wireGameSettings();
  $('#m-add').onclick = addToSunshine;
  $('#m-refresh').onclick = loadMobile;
  $$('.lang button').forEach((b) => { b.onclick = () => { lang = b.dataset.lang; try { localStorage.setItem('lang', lang); } catch {} applyLang(); }; });
  $$('.tab').forEach((b) => { b.onclick = () => { filter = b.dataset.filter; $$('.tab').forEach((x) => x.classList.toggle('active', x === b)); renderReleases(); }; });
  $('#btn-refresh').onclick = () => loadReleases(true);
  $('#play-picture').onchange = async (e) => {
    if (!state?.self_contained) return saveSettings({ VICTORY_MENU_PICTURE: e.target.value });
    try { state = await invoke('set_own_picture', { picture: e.target.value }); renderSettings(); renderChecks(); }
    catch (err) { toast(String(err), 'err'); }
  };
  $$('select[data-key], input[type=checkbox][data-key]').forEach((el) => { el.onchange = () => saveSettings({ [el.dataset.key]: valueOf(el) }); });
  $('#play-version').onchange = async (e) => { await saveConfig({ selected: e.target.value }); loadExperiments(); loadCache(); loadPreplay(); };
  window.addEventListener('focus', refreshState);
  document.addEventListener('visibilitychange', () => { if (!document.hidden) refreshState(); });
  // The window's own animations rest while it is hidden or out of focus (the game is in front): html.still.
  const ambient = () => document.documentElement.classList.toggle('still', document.hidden || !document.hasFocus());
  ['focus', 'blur'].forEach((ev) => window.addEventListener(ev, ambient));
  document.addEventListener('visibilitychange', ambient);
  ambient();
  $('#experiment').onchange = (e) => saveConfig({ experiment: e.target.value });
  $('#cpu-build').onchange = async (e) => { await saveConfig({ cpu_build: e.target.value }); toast(t('build.again'), 'ok'); loadReleases(); };
  $('#skip-prep').onchange = (e) => saveConfig({ skip_preparation: e.target.checked });
  $('#skip-intro').onchange = (e) => saveConfig({ skip_intro: e.target.checked });
  $('#auto-update').onchange = (e) => saveConfig({ auto_update_off: !e.target.checked });
  $('#close-on-play').onchange = (e) => saveConfig({ close_on_play: e.target.checked });
  $('#fx-motion').onchange = (e) => { fxSet('fx.motion', e.target.checked ? 'on' : 'off'); applyFx(); };
  $('#fx-xmas').onchange = (e) => { fxSet('fx.xmas', e.target.checked ? 'on' : 'off'); applyFx(); };
  $('#clean-local-shadows').onchange = (e) => saveConfig({ clean_local_shadows_off: !e.target.checked });
  // V3.0: with a settings schema the switch is a shortcut of the ray_tracing row (full / off); else the old choice.
  const rtSwitch = (e) => (gs && gsRow('ray_tracing') ? gsSet({ ray_tracing: e.target.checked ? 'full' : 'off' }) : saveConfig({ ray_tracing: e.target.checked, rt_chosen: true }));
  $('#ray-tracing').onchange = rtSwitch;
  $('#play-rt').onchange = rtSwitch;
  $('#play-fg').onchange = (e) => saveConfig({ frame_generator: e.target.value });
  $('#play-hdr').onchange = (e) => saveConfig({ hdr_off: e.target.value === 'off', hdr_on: e.target.value === 'on' });
  $('#f10-reset').onclick = () => saveConfig({ f10: {} });
  $('#play-quality').onchange = (e) => saveConfig({ quality: e.target.value });
  $('#play-vehicle-camera').onchange = (e) => saveConfig({ vehicle_auto_center: e.target.value });
  $('#play-ultrawide').onchange = (e) => saveConfig({ ultrawide: e.target.value });
  $('#texture-room').oninput = (e) => { $('#texture-room-v').textContent = `${e.target.value} %`; };
  $('#texture-room').onchange = (e) => saveConfig({ texture_room: Number(e.target.value) });
  // Manual starts from the recommendation for this card; Auto sends nothing (the game's own budget).
  $('#mem-vram-auto').onchange = (e) => saveConfig(e.target.checked ? { vram_manual: false } : { vram_manual: true, texture_room: memAdvice?.auto_pct ?? state.config.texture_room });
  $('#mem-vram').oninput = (e) => { $('#mem-vram-v').textContent = `${e.target.value} %`; $('#mem-vram-warn').hidden = Number(e.target.value) <= (memAdvice?.safe_pct ?? 88); };
  $('#mem-vram').onchange = (e) => saveConfig({ texture_room: Number(e.target.value), vram_manual: true });
  for (const [id, key, range] of [['#mem-kept', 'kept_mips_mb', 'kept_mips'], ['#mem-stream', 'stream_budget_mb', 'stream_budget'], ['#mem-inflate', 'inflate_cache_mb', 'inflate_cache']]) {
    $(id).onchange = (e) => {
      const v = Math.round(Number(e.target.value));
      const [min, max] = memAdvice?.[range] ?? [0, Infinity];
      if (!Number.isFinite(v) || (v !== 0 && (v < min || v > max))) {
        toast(t('mem.range').replace('{min}', min).replace('{max}', max), 'err'); e.target.value = state.config[key] ?? 0; return;
      }
      saveConfig({ [key]: v });
    };
  }
  $('#mem-reset').onclick = () => saveConfig({ vram_manual: false, texture_room: 80, kept_mips_mb: 0, stream_budget_mb: 0, inflate_cache_mb: 0 });
  // Launcher 2.2.0: the shared bindings.ini (F10 → Controls in game).
  $('#ctl-open').onclick = async () => { try { await invoke('open_bindings'); } catch (e) { toast(errText(e), 'err'); } };
  $('#ctl-reset').onclick = async () => {
    if (!await ask(t('ctl.ask'))) return;
    try { toast(t(await invoke('reset_bindings') ? 'ctl.done' : 'ctl.none'), 'ok'); } catch (e) { toast(errText(e), 'err'); }
  };
  $('#pick-game').onclick = async () => {
    const dir = await T.dialog.open({ directory: true, title: t('settings.game') });
    if (dir) { if (!await saveConfig({ game_dir: dir })) return; if (!state.game_ok) toast('game_scarlett_master.exe ✗', 'err'); else toast(t('saved'), 'ok'); }
  };
  $('#pick-install').onclick = async () => {
    const dir = await T.dialog.open({ directory: true, title: t('install.label') });
    if (!dir) return;
    try { state = await invoke('set_install_dir', { dir }); renderSettings(); toast(t('install.saved'), 'ok'); } catch (e) { toast(errText(e), 'err'); }
  };
  $('#reset-install').onclick = async () => {
    try { state = await invoke('set_install_dir', { dir: '' }); renderSettings(); toast(t('install.saved'), 'ok'); } catch (e) { toast(errText(e), 'err'); }
  };
  $('#pick-tables').onclick = async () => {
    const f = await T.dialog.open({ title: t('settings.tables'), filters: [{ name: 'BCPack', extensions: ['bin'] }] });
    // The launcher keeps only a real table file: anything else comes back empty.
    if (f) { if (!await saveConfig({ tables_path: f })) return; if (state.config.tables_path !== f) toast(t('tables.invalid'), 'err'); else await findTables(true); }
  };
  $('#find-tables').onclick = () => findTables(true);
  $$('[data-folder]').forEach((b) => { b.onclick = () => invoke('open_folder', { which: b.dataset.folder }).catch((e) => toast(String(e), 'err')); });
  $('#btn-reset').onclick = async () => {
    // As the F10 menu's "RESET ALL TO RECOMMENDED": every setting the version takes, asked first.
    if (!await ask(t('reset.ask'))) return;
    try {
      const all = Object.fromEntries(Object.entries(RECOMMENDED).filter(([k, v]) => allowedOf(k).includes(v)));
      state = await invoke('save_settings', { settings: all });
      await saveConfig({ texture_room: 80, skip_preparation: false, ray_tracing: false, rt_chosen: false, frame_generator: '', hdr_off: false, hdr_on: false, f10: {}, ultrawide: '', quality: '' });
      renderSettings(); toast(t('saved'), 'ok');
    } catch (e) { toast(String(e), 'err'); }
  };
  $('#btn-play').onclick = () => startGame($('#play-version').value);
  $('#profile-apply').onclick = async () => {
    try { state = await invoke('apply_profile', { id: $('#profile').value }); renderSettings(); renderChecks(); toast(t('profile.applied'), 'ok'); }
    catch (e) { toast(errText(e), 'err'); }
  };
  $('#profile-save').onclick = async () => {
    const name = (await askText(t('profile.ask')) || '').trim(); if (!name) return;
    try { state = await invoke('save_profile', { name }); renderProfiles(name); toast(t('saved'), 'ok'); } catch (e) { toast(String(e), 'err'); }
  };
  $('#profile-delete').onclick = async () => {
    const id = $('#profile').value;
    if (BUILTIN_PROFILES.includes(id)) { toast(t('profile.builtin'), 'err'); return; }
    try { state = await invoke('delete_profile', { name: id }); renderProfiles(); } catch (e) { toast(String(e), 'err'); }
  };
  $('#btn-analyse').onclick = analyse;
  $('#btn-apply-rec').onclick = applyRecommendation;
  $('#btn-report-view').onclick = async () => { await beforeReport(); const pre = $('#perf-report'); pre.textContent = await invoke('perf_report'); pre.hidden = false; };
  $('#btn-report-copy').onclick = copyReport;
  $('#btn-report-zip').onclick = () => openReport('bug');
  $('#btn-report-crash').onclick = () => openReport('crash');
  $('#prep-report').onclick = () => openReport('bug', repProblem);
  $('#rep-make').onclick = makeReport;
  $('#rep-issue').onclick = openIssueFor;
  $('#rep-folder').onclick = openReportFolder;
  $('#rep-copy').onclick = copyReportPath;
  $('#rep-close').onclick = () => $('#report-dialog').close();
  $('#btn-report-issue').onclick = async () => { try { const played = await beforeReport(); if (!played) return; await invoke('open_issue'); toast(t('perf.issueNote'), 'ok'); } catch (e) { toast(String(e), 'err'); } };
  $('#clean-scan').onclick = scanClean;
  $('#clean-delete').onclick = deleteClean;
  $('#fps-close').onclick = () => $('#fps-dialog').close();
  $('#btn-last-run').onclick = () => showLastRun();
  $('#btn-last-run2').onclick = () => showLastRun();
  $('#size-scan').onclick = scanSizes;
}

// ---- 0.1.5 ----
const BUILTIN_PROFILES = ['quality', 'performance', 'rt-pretty'];
let preparing = false;
let analysis = null;
let perfRows = [];
let lastSession = null;
const fill = (text, vars) => text.replace(/\{(\w+)\}/g, (m, k) => (vars[k] ?? m));
const el = (tag, cls, text) => { const e = document.createElement(tag); if (cls) e.className = cls; if (text !== undefined) e.textContent = text; return e; };
const fps = (v) => (v == null ? '–' : v.toFixed(1));

function renderProfiles(keep) {
  const sel = $('#profile'); if (!sel || !state) return;
  const was = keep || sel.value;
  sel.replaceChildren(...BUILTIN_PROFILES.filter((id) => id !== 'rt-pretty' || !noRtSwitch()).map((id) => new Option(t(`prof.${id}`), id)),
    ...Object.keys(state.config.profiles || {}).map((n) => new Option(n, n)));
  if ([...sel.options].some((o) => o.value === was)) sel.value = was;
}

// One click back to the installed version before the chosen one.
function renderRollback() {
  const b = $('#btn-rollback'); if (!b || !state) return;
  const tags = state.installed; const at = tags.indexOf($('#play-version').value);
  const kept = state.config.previous_engine;
  const prev = kept && kept !== $('#play-version').value && tags.includes(kept) ? kept : (at > 0 ? tags[at - 1] : null);
  b.hidden = !prev || preparing;
  if (prev) { b.textContent = t('rollback') + versionLabel(prev); b.onclick = async () => { try { state = await invoke('rollback_engine', { tag: prev }); } catch (e) { toast(errText(e), 'err'); return; } renderSettings(); renderChecks(); $('#play-version').value = prev; loadExperiments(); startGame(prev); }; }
}

function showPrep(text, pct, tag = '', problem = false) {
  const panel = $('#prep'), bar = $('#prep-bar');
  $('#prep-report').hidden = !problem;
  const pending = pct == null;
  const n = pending ? 0 : Math.max(0, Math.min(100, pct));
  const digits = n > 0 && n < 100 ? Math.min(99.9, Math.floor(n * 10) / 10) : n;
  panel.hidden = false;
  $('#prep-text').textContent = [versionLabel(tag), pending || !n ? '' : digits.toLocaleString(lang) + ' %', text].filter(Boolean).join(' · ');
  bar.classList.toggle('busy', pending);
  bar.style.width = (pending ? 30 : n) + '%';
  if (pending) bar.parentElement.removeAttribute('aria-valuenow');
  else bar.parentElement.setAttribute('aria-valuenow', String(digits));
}
function etaText(s) {
  if (s == null) return '';
  return t('prep.eta') + (s >= 90 ? `${Math.round(s / 60)} min` : `${s} s`);
}

function preparationProgress(p) {
  const label = (message, percent = null) => showPrep(message, percent, p.tag);
  if (p.stage === 'start') return label(t('prep.start'));
  if (p.stage === 'scanning') return label((lang === 'es' ? 'Buscando shaders · archivos revisados ' : lang === 'pt' ? 'Procurando shaders · arquivos verificados ' : 'Scanning shaders · files checked ') + p.done);
  if (p.stage === 'shaders') return label(t('prep.shaders') + p.done);
  if (p.stage === 'done') return label(lang === 'es' ? 'Preparación completada' : lang === 'pt' ? 'Preparação concluída' : 'Preparation complete', 100);
  if (!['compiling', 'pipelines', 'translating', 'making'].includes(p.stage)) return;
  if (!p.total) return label(t('prep.start'));
  const fraction = Math.min(1, p.done / p.total);
  const percent = p.stage === 'compiling' ? 10 + 80 * fraction : p.stage === 'pipelines' ? 90 + 10 * fraction : 100 * fraction;
  const count = p.done.toLocaleString(lang) + t('prep.of') + p.total.toLocaleString(lang);
  label(t('prep.' + p.stage) + count + (p.done < p.total ? etaText(p.eta_s) : ''), Math.min(99.9, percent));
}
T.event.listen('prepare-progress', ({ payload }) => preparationProgress(payload));

// A version's own preparation failed: the end of what it wrote, under the reason.
T.event.listen('prepare-failed', ({ payload: f }) => {
  const lines = [];
  for (const part of f.parts || []) lines.push(`— ${t(`fail.src.${part.source}`)} —`, ...part.lines);
  const pre = $('#prep-tail'); pre.textContent = lines.join('\n'); pre.hidden = !lines.length;
});

// Prepares the version for this mode the first time (with progress), then starts it.
// "Play without waiting" stops the preparation and starts without it.
// What the preflight found: the libraries that can be fetched are offered, the rest is asked about.
// "No" to those starts without them, as before; false stops the start.
async function settle(tag, why) {
  if (why === 'fsr' || why === 'd3d12') {
    if (!await ask(t(`pre.${why}`))) return why === 'fsr' || await ask(t('pre.d3d12.no'));
    toast(t('pre.fetching'), 'ok');
    try { await invoke('install_provider', { tag, which: why }); toast(t('pre.fetched'), 'ok'); return true; }
    catch (e) { return await ask(t('pre.fetchfail') + errText(e)); }
  }
  if (why === 'fgpic') {
    if (await ask(t('pre.fgpic'))) {
      await saveSettings({ VICTORY_MENU_PICTURE: 'series-s-fsr' });
      for (const next of await invoke('preflight', { tag })) if (next === 'fsr' && !(await settle(tag, next))) return false;
    }
    return true;
  }
  return await ask(t(`pre.${why}`));
}

async function ensureRuntime(tag) {
  for (;;) {
    const slow = setTimeout(() => toast(t('pre.fetching'), 'ok'), 1500);
    try {
      if (await invoke('repair_runtime', { tag })) toast(t('pre.fetched'), 'ok');
      return true;
    } catch (e) {
      clearTimeout(slow);
      if (!(await ask(t('pre.rtretry') + errText(e)))) { toast(t('pre.rtblock'), 'err'); return false; }
    } finally { clearTimeout(slow); }
  }
}

let skipPrep = false;
// The unsupported-GPU question is asked once per launcher session; the answer lets the player go on.
let gpuAccepted = false;
async function startGame(tag, skip = false) {
  if (!tag || preparing || starting) return;
  starting = true;
  if (isV22(tag)) skip = false;
  $('#prep-skip').hidden = isV22(tag);
  const btn = $('#btn-play'); btn.disabled = true;
  try {
    // A preparation the launcher started after a download never holds a start.
    await invoke('stop_background_prepare').catch(() => {});
    // The file as it is now (the F10 menu may have saved since this page was drawn): nothing is written here.
    await refreshState();
    if (!(await ensureShell())) return;
    // The checks before a start: all warnings (shown above the button), except a game already running.
    if ((await loadPreplay()).some((c) => c.level === 'block')) { toast(t('pp.running.block'), 'err'); return; }
    if (preplay.some((c) => c.code === 'gpu' && c.level === 'warn') && !gpuAccepted) {
      if (!(await ask(t('pp.gpu.ask')))) return;
      gpuAccepted = true;
    }
    let dlls = preplay.find((c) => c.code === 'dlls' && c.level === 'warn');
    if (isV22(tag)) {
      if (!(await ensureRuntime(tag))) return;
      await loadPreplay();
      dlls = preplay.find((c) => c.code === 'dlls' && c.level === 'warn');
    }
    if (dlls && tag === 'v2.0.0') {
      toast(t('pre.fetching'), 'ok');
      try { if (await invoke('repair_runtime', { tag })) toast(t('pre.fetched'), 'ok'); }
      catch (e) { toast(t('pre.rtfail') + errText(e), 'err'); }
      await loadPreplay();
      dlls = preplay.find((c) => c.code === 'dlls' && c.level === 'warn');
    }
    if (dlls && !(await ask(fill(t('pp.dlls.ask'), { files: dlls.files.join(', ') })))) return;
    for (const why of await invoke('preflight', { tag })) {
      if (dlls && why === 'fsr') continue; // already named and answered above
      if (!(await settle(tag, why))) return;
    }
    let prepared = skip;
    if (!skip && !(await invoke('prepare_status', { tag })).prepared) {
      preparing = true; skipPrep = false; renderRollback(); $('#prep-cancel').hidden = false; $('#prep-tail').hidden = true; showPrep(t('prep.start'), null, tag);
      try { await invoke('prepare_version', { tag }); prepared = true; }
      catch (e) {
        if (!skipPrep) {
          const stopped = String(e) === 'cancelled';
          // The panel stays, with the reason and the way to play anyway.
          $('#prep-cancel').hidden = true;
          showPrep(`${stopped ? t('prep.cancelled') : t('prep.fail') + errText(e)} ${isV22(tag) ? '' : t('prep.anyway')}`, 0, '', !stopped);
          if (!stopped) repProblem = String(e);
          return;
        }
        prepared = true;
      }
      finally { preparing = false; }
    }
    $('#prep').hidden = true; $('#prep-tail').hidden = true;
    // The last run crashed: offer gentler settings for this run only. Asked once per crash.
    let safe = false;
    const crashed = await invoke('crash_offer', { tag }).catch(() => null);
    let declined = null; try { declined = localStorage.getItem('safeDeclined'); } catch {}
    if (crashed && crashed !== declined) {
      safe = await ask(t('safe.ask'));
      if (!safe) { try { localStorage.setItem('safeDeclined', crashed); } catch {} }
    }
    const rtPrep = await invoke('play', { tag, prepared, safe });
    toast(rtPrep ? t('rtPreparing') : t('started'), 'ok');
  } catch (e) {
    toast(errText(e), 'err');
    if (String(e) !== 'cancelled') { repProblem = String(e); showPrep(errText(e), 0, '', true); }
  }
  finally { renderRollback(); setTimeout(() => { starting = false; renderChecks(); }, 4000); }
}

$('#prep-cancel').onclick = () => invoke('cancel_prepare');
$('#prep-skip').onclick = () => {
  if (preparing) { skipPrep = true; invoke('cancel_prepare'); } else startGame($('#play-version').value, true);
};

let saves = null;
const when = (s) => new Date(s * 1000).toLocaleString(lang);

async function loadSaves() {
  try { saves = await invoke('list_saves'); renderSaves(); } catch (e) { toast(errText(e), 'err'); }
}

async function changeSaves(action, id, question) {
  if (question && !await ask(t(question))) return;
  try { saves = await invoke('change_saves', { action, id }); toast(t('saves.done'), 'ok'); } catch (e) { toast(errText(e), 'err'); }
  renderSaves();
}

function saveRow(title, facts, buttons) {
  const row = el('div', 'saverow'); const left = el('div');
  left.append(el('div', '', title), el('div', 'muted small', facts));
  const actions = el('div', 'row-buttons');
  for (const [key, run] of buttons) { const b = el('button', 'ghost', t(key)); b.onclick = run; actions.append(b); }
  row.append(left, actions);
  return row;
}

function renderSaves() {
  if (!saves) return;
  $('#saves-name').placeholder = t('saves.name');
  const slots = $('#saves-slots'); slots.replaceChildren();
  if (!saves.slots.length) slots.append(el('div', 'muted', t('saves.none')));
  for (const s of saves.slots) slots.append(saveRow(`${t('saves.slot')}${Number(s.name.slice(4))} (${s.name})`, `${when(s.modified)} · ${Math.ceil(s.bytes / 1024)} KB`, [['saves.delete', () => changeSaves('delete-slot', s.id, 'saves.askSlot')]]));
  const copies = $('#saves-copies'); copies.replaceChildren();
  if (!saves.copies.length) copies.append(el('div', 'muted', t('saves.nocopies')));
  for (const c of saves.copies) {
    copies.append(saveRow(c.automatic ? t('saves.auto') : c.name.replace(/^Imported: /, t('saves.importedName')), `${when(c.created)} · ${c.slots}${t('saves.slots')}`,
      [['saves.play', () => playCopy(c.id, 'saves.askPlay')], ['saves.use', () => changeSaves('restore', c.id, 'saves.askUse')], ['saves.delete', () => changeSaves('delete-copy', c.id, 'saves.askCopy')]]));
  }
}

// Puts a copy in the game and starts the chosen version with it.
async function playCopy(id, question) {
  if (!await ask(t(question))) return;
  try { saves = await invoke('change_saves', { action: 'restore', id }); renderSaves(); }
  catch (e) { toast(errText(e), 'err'); return; }
  const tag = $('#play-version').value;
  show('play');
  startGame(tag);
}

async function importSaves(directory) {
  const path = await T.dialog.open(directory ? { directory: true, title: t('saves.importDir') }
    : { title: t('saves.importZip'), filters: [{ name: 'ZIP', extensions: ['zip'] }] });
  if (!path) return;
  try {
    const [list, id] = await invoke('import_saves', { path });
    saves = list; renderSaves(); toast(t('saves.imported'), 'ok');
    await playCopy(id, 'saves.askImportPlay');
  } catch (e) { toast(errText(e), 'err'); }
}
$('#saves-import-dir').onclick = () => importSaves(true);
$('#saves-import-zip').onclick = () => importSaves(false);
$('#saves-over').onclick = () => changeSaves('start-over', '', 'saves.askOver');
$('#saves-keep').onclick = () => { changeSaves('keep', $('#saves-name').value.trim() || t('saves.name')); $('#saves-name').value = ''; };

T.event.listen('game-closed', ({ payload }) => {
  lastSession = payload;
  // The last run's screen, read from the runtime's own log (and the run before it, to compare).
  showLastRun(payload);
  loadPerf();
  // What the F10 menu saved in that game, and the pipelines it recorded.
  refreshState();
});

// A start that ended with an error before the game was played: its console closed with it, so
// the reason and the end of what it wrote are shown here.
T.event.listen('game-failed', ({ payload }) => {
  const f = payload;
  const body = $('#fps-body'); body.replaceChildren();
  const code = f.code == null ? '?' : `${f.code} (0x${(f.code >>> 0).toString(16).toUpperCase().padStart(8, '0')})`;
  const head = el('div', 'item warn');
  head.append(el('b', '', `⚠ ${fill(t('fail.title'), { tag: f.tag })}`), el('p', '', `${tp(`fail.${f.why}`)} ${fill(t('fail.code'), { code })}`));
  body.append(head);
  if (!f.parts.length) body.append(el('p', 'muted small', t('fail.nothing')));
  for (const part of f.parts) {
    body.append(el('b', 'small', t(`fail.src.${part.source}`)));
    const pre = el('pre', 'fail-tail', part.lines.join('\n'));
    body.append(pre);
  }
  body.append(el('p', 'muted small', t('fail.help')));
  const report = el('button', 'ghost', t('rep.problem')); report.onclick = () => { try { $('#fps-dialog').close(); } catch { /* closed */ } openReport('crash', ''); }; body.append(report);
  try { $('#fps-dialog').showModal(); } catch { /* already open */ }
  refreshState();
});

// Guided report (launcher 1.8.0): 1. one ZIP on this PC (logs, settings, PC facts; personal data
// removed), 2. the project web's new-issue page with the summary written in. Nothing is sent by the launcher:
// the player drags the ZIP onto the issue with his own free account on the project web.
let repState = { name: '' };
let repProblem = '';
// A ZIP above this is warned about: the project web's attachment limit (its settings/attachment API says 100 MB, 2026-12-16).
const ATTACH_WARN_MB = 100;

async function openReport(kind = 'crash', note = '') {
  repState = { name: '' };
  $('#rep-kind').value = kind;
  $('#rep-note').value = String(note).slice(0, 300);
  $('#rep-made').textContent = '';
  $('#rep-dump').checked = false;
  let pv = null;
  try { pv = await invoke('report_preview'); } catch { /* the dialog still works */ }
  $('#rep-last').textContent = pv && pv.has_log ? fill(t('rep.last'), { reason: pv.reason || '?' }) : t('rep.nolog');
  $('#rep-dump').disabled = !(pv && pv.has_dump);
  $('#rep-dump-note').textContent = pv && pv.has_dump
    ? fill(t('rep.dump.size'), { mb: (pv.dump_bytes / 1048576).toFixed(1), limit: Math.round(pv.dump_limit / 1048576), warn: ATTACH_WARN_MB })
    : t('rep.dump.none');
  try { $('#report-dialog').showModal(); } catch { /* already open */ }
}

async function makeReport() {
  const make = $('#rep-make'); make.disabled = true;
  $('#rep-made').textContent = t('report.making');
  try {
    const r = await invoke('report_make', { includeDump: $('#rep-dump').checked });
    repState = { name: r.name };
    const mb = r.bytes / 1048576;
    const parts = [fill(t('rep.made'), { name: r.name, size: `${mb.toFixed(1)} MB` })];
    if (r.dump !== 'not_asked') parts.push(t(`rep.dump.${r.dump}`));
    if (mb > ATTACH_WARN_MB) parts.push(fill(t('rep.big'), { mb: mb.toFixed(1), warn: ATTACH_WARN_MB }));
    $('#rep-made').textContent = parts.join(' · ');
    if (await ask(t('rep.offer'))) await openIssueFor();
  } catch (e) { $('#rep-made').textContent = ''; toast(errText(e), 'err'); }
  finally { make.disabled = false; }
}

async function openIssueFor() {
  try {
    try { await invoke('analyse_pc'); } catch { /* the summary says it is missing */ }
    await invoke('open_issue_kind', { kind: $('#rep-kind').value, note: $('#rep-note').value, zip: repState.name || null });
    toast(t('rep.opened'), 'ok');
  } catch (e) { toast(errText(e), 'err'); }
}

async function openReportFolder() {
  try { await invoke('open_report_folder', { name: repState.name || null }); }
  catch (e) { toast(errText(e), 'err'); }
}

async function copyReportPath() {
  if (!repState.name) { toast(t('rep.nozip'), 'err'); return; }
  try {
    const text = await invoke('report_path', { name: repState.name });
    try { await navigator.clipboard.writeText(text); }
    catch {
      const area = el('textarea'); area.value = text; document.body.append(area); area.select();
      document.execCommand('copy'); area.remove();
    }
    toast(t('rep.copied'), 'ok');
  } catch (e) { toast(errText(e), 'err'); }
}

async function analyse() {
  $('#pc-rec').replaceChildren(el('div', 'muted', t('pc.analysing')));
  try { analysis = await invoke('analyse_pc'); renderAnalysis(); }
  catch (e) { toast(String(e), 'err'); }
}

function pcVars() {
  const p = analysis.pc;
  return { vram: Math.round(p.vram_mb / 1024), cores: p.cores, ram: Math.round(p.ram_mb / 1024) };
}

function pickValue(item, v) {
  const pics = { 'series-s-fsr': 'pic.fsr', '1080p-fsr': 'pic.1080fsr' };
  if (item === 'picture') return t(pics[v] || v);
  if (item === 'fsr') return t(`q.${v}`);
  if (item === 'framegen') return v === '2' ? '2X' : t('off');
  if (item === 'rt') return t('rt.off');
  return `${v} %`;
}

function renderAnalysis() {
  if (!analysis) return;
  const p = analysis.pc; const vars = pcVars();
  const yn = (b) => (b == null ? t('unknown') : b ? t('yes') : t('no'));
  const facts = $('#pc-facts'); facts.replaceChildren();
  for (const [k, v] of [['f.cpu', `${p.cpu || t('unknown')} (${p.cores}/${p.threads})`], ['f.gpu', `${p.gpu || t('unknown')} · ${vars.vram} GB VRAM`],
    ['f.driver', p.driver || t('unknown')], ['f.ram', `${vars.ram} GB`], ['f.screen', p.width ? `${p.width}×${p.height} @ ${p.refresh} Hz` : t('unknown')],
    ['f.rebar', yn(p.rebar)], ['f.hags', yn(p.hags)], ['f.gamemode', yn(p.game_mode)], ['f.disk', p.free_disk_gb == null ? t('unknown') : `${p.free_disk_gb} GB`],
    ['f.win', p.windows_build || t('unknown')]]) facts.append(el('dt', '', t(k)), el('dd', '', v));
  const rec = $('#pc-rec'); rec.replaceChildren();
  // V2.4 on: Low / Medium / High, put only when pressed.
  const levels = !!state?.f10?.length;
  $('#btn-apply-rec').hidden = levels; $('#pc-unmeasured').textContent = t(levels ? 'lvl.note' : 'pc.unmeasured');
  if (levels) { $('#pc-tier').hidden = true; renderLevels(rec); }
  else
  // V1.7/V1.8 take none of the preset (F10 keys or texture room): the F10 menu note instead of picks.
  if (state && state.settings_in_game) {
    $('#pc-tier').hidden = true; $('#btn-apply-rec').disabled = true;
    rec.append(el('div', 'muted', t(state.launcher_switches ? 'f1.own.switches' : 'f1.own')));
  } else {
  const tier = $('#pc-tier'); tier.hidden = false; tier.textContent = fill(t(`tier.${analysis.recommendation.tier}`), vars);
  for (const pick of analysis.recommendation.picks.filter((p) => p.item !== 'rt' || !noRtSwitch())) {
    const d = el('div', 'item'); d.append(el('b', '', `${t(`item.${pick.item}`)}: ${pickValue(pick.item, pick.value)}`), el('p', '', fill(t(pick.why), vars)));
    rec.append(d);
  }
  for (const n of analysis.recommendation.notes) { const d = el('div', 'item warn'); d.append(el('b', '', '⚠'), el('p', '', fill(t(n), vars))); rec.append(d); }
  $('#btn-apply-rec').disabled = false;
  }
  const checks = $('#pc-checks'); checks.replaceChildren();
  for (const c of analysis.checks) {
    const d = el('div', `item ${c.ok ? 'ok' : 'warn'}`);
    d.append(el('b', '', `${c.ok ? (c.known ? '✓' : '?') : '⚠'} ${t(`chk2.${c.code}`)}`));
    if (!c.ok) d.append(el('p', '', t(c.fix))); else if (!c.known) d.append(el('p', '', t('unknown')));
    checks.append(d);
  }
  // Launcher 2.2.0: driver-side features that double what the game already does (Adrenalin: Windows only).
  if (state?.platform !== 'linux') { const tip = el('div', 'item'); tip.append(el('b', '', 'ℹ'), el('p', '', t('tip.adrenalin'))); checks.append(tip); }
  // V3.0: dependencies panel (deps.js).
  if (typeof renderDeps === 'function') renderDeps();
}

async function renderLevels(box) {
  let list = [];
  try { list = await invoke('preset_levels'); } catch (e) { toast(errText(e), 'err'); }
  box.replaceChildren();
  for (const l of list) {
    const d = el('div', 'item');
    const changes = [`${t('play.picture')}: ${t(PICTURE_KEYS[l.picture])}`, `${t('s.rt')}: ${t(`f10.v.${l.ray_tracing ? 'on' : 'off'}`)}`,
      ...l.options.map(([k, v]) => `${t(`f10.k.${k}`)}: ${f10Value(k, v)}`)].join(' · ');
    const button = el('button', l.recommended ? 'primary-lvl ghost' : 'ghost', t(`lvl.${l.level}`));
    button.onclick = async () => {
      if (!await ask(fill(t('lvl.ask'), { level: t(`lvl.${l.level}`), changes }))) return;
      try { state = await invoke('apply_level', { level: l.level }); renderSettings(); renderChecks(); toast(t('saved'), 'ok'); }
      catch (e) { toast(errText(e), 'err'); }
    };
    d.append(button);
    if (l.recommended) d.append(el('b', 'small', ` ${t('lvl.recommended')}`));
    d.append(el('p', '', changes));
    box.append(d);
  }
  if (list.length) box.append(ps5Item());
}

// Launcher 2.2.0: "PS5 preset (quality)", engine V2.8 on. Never the default; the engine only raises settings.
function ps5Item() {
  const p = { ...(state?.preset_ps5 || {}) };
  // V3.0: with a settings schema the preset is the file's bogdy_preset row (off / ps5), written explicitly.
  const single = !!(gs && gsRow('bogdy_preset'));
  if (single) { p.chosen = gsShown('bogdy_preset') === 'ps5'; p.available = true; }
  const d = el('div', 'item ps5-item');
  d.title = t('ps5.tip');
  const button = el('button', p.chosen && p.available ? 'primary-lvl ghost' : 'ghost', t('ps5.name'));
  button.disabled = !p.available;
  button.setAttribute('aria-pressed', String(!!p.chosen));
  button.onclick = async () => {
    const on = !p.chosen;
    if (on && p.low_vram && !await ask(fill(t('ps5.asklow'), { gb: Math.round((p.vram_mb || 0) / 1024) }))) return;
    // Every copy (Settings and Analyze my PC) shows the new choice.
    const done = single ? await gsSet({ bogdy_preset: on ? 'ps5' : 'off' }) : await saveConfig({ preset_ps5: on });
    if (done) { $$('.ps5-item').forEach((n) => n.replaceWith(ps5Item())); if (!single) toast(t('saved'), 'ok'); }
  };
  d.append(button, el('b', 'small', ` ${t(p.chosen ? 'ps5.on' : 'ps5.off')}`), el('p', '', t('ps5.tip')));
  if (!p.available) d.append(el('p', 'muted small', t('ps5.needs')));
  else if (p.low_vram) { d.classList.add('warn'); d.append(el('p', 'small', `⚠ ${fill(t('ps5.lowvram'), { gb: Math.round((p.vram_mb || 0) / 1024) })}`)); }
  return d;
}

const PICTURE_KEYS = { 'series-s-fsr': 'pic.fsr', '1080p-to-1440p': 'pic.1440', 'native-1440p': 'pic.native', '1080p-fsr': 'pic.1080fsr', 'series-s': 'pic.s', 'series-x': 'pic.x' };

async function applyRecommendation() {
  if (!analysis) return;
  try {
    // One click: the preset's F10 menu keys the chosen version takes, and the texture room; nothing else.
    state = await invoke('apply_recommendation');
    renderSettings(); renderChecks(); toast(t('pc.applied'), 'ok');
  } catch (e) { toast(errText(e), 'err'); }
}

async function loadPerf() {
  try {
    perfRows = await invoke('compare_versions');
    const h = await invoke('history'); lastSession = h.length ? h[h.length - 1] : lastSession;
  } catch { perfRows = []; }
  renderPerf();
}

function renderPerf() {
  const last = $('#perf-last'); if (!last) return; last.replaceChildren(el('h3', '', t('perf.last')));
  if (lastSession && lastSession.summary.windows) {
    const s = lastSession.summary; const dl = el('dl', 'facts');
    for (const [k, v] of [['col.version', `${versionLabel(lastSession.tag)} · ${lastSession.mode}`], ['fps.light', fps(s.light_fps)], ['fps.world', fps(s.world_fps)],
      ['fps.all', fps(s.all_fps)], ['fps.long', s.long_frames], ['fps.errors', s.errors], ['fps.minutes', s.minutes]]) dl.append(el('dt', '', t(k)), el('dd', '', String(v)));
    last.append(dl);
  } else last.append(el('div', 'muted', t('perf.none')));
  const table = $('#perf-table'); table.replaceChildren();
  if (!perfRows.length) return;
  const head = el('tr');
  for (const k of ['col.version', 'col.mode', 'col.sessions', 'col.light', 'col.world', 'col.all', 'col.long', 'col.errors', '']) head.append(el('th', '', k ? t(k) : ''));
  table.append(head);
  for (const r of perfRows) {
    const tr = el('tr');
    for (const v of [versionLabel(r.tag), r.mode, r.sessions, fps(r.light_fps), fps(r.world_fps), fps(r.all_fps), r.long_frames, r.errors]) tr.append(el('td', '', String(v)));
    const td = el('td');
    if (state?.installed.includes(r.tag)) {
      const b = el('button', 'ghost', t('play.button'));
      b.onclick = async () => { await saveConfig({ selected: r.tag }); show('play'); loadExperiments(); startGame(r.tag); };
      td.append(b);
    }
    tr.append(td); table.append(tr);
  }
}

// The PC's facts go into every report; a report without a played session says little: the first
// try says so, a second one goes on (a game that does not start has no session).
let toldNoSession = false;
async function beforeReport() {
  try { await invoke('analyse_pc'); } catch { /* the report says it is missing */ }
  const played = (await invoke('history')).length > 0;
  if (played || toldNoSession) return true;
  toldNoSession = true; toast(t('perf.noSession'), 'err');
  return false;
}

async function copyReport() {
  await beforeReport();
  const text = await invoke('perf_report');
  try { await navigator.clipboard.writeText(text); }
  catch {
    const area = el('textarea'); area.value = text; document.body.append(area); area.select();
    document.execCommand('copy'); area.remove();
  }
  toast(t('copied'), 'ok');
}

const mb = (b) => (b >= 1073741824 ? `${(b / 1073741824).toFixed(1)} GB` : `${(b / 1048576).toFixed(0)} MB`);

async function scanClean() {
  const list = $('#clean-list'); list.replaceChildren();
  let items = [];
  try { items = await invoke('cleanup_scan'); } catch (e) { toast(String(e), 'err'); }
  if (!items.length) list.append(el('div', 'muted', t('clean.empty')));
  for (const it of items) {
    const row = el('label', 'pickrow'); const box = el('input'); box.type = 'checkbox'; box.value = it.id;
    // Unfinished downloads and old logs ticked; versions only when the player ticks them.
    box.checked = it.kind !== 'version';
    const name = it.kind === 'logs' || it.kind === 'marks' ? `${it.label} ${t(`kind.${it.kind}`)}` : `${t(`kind.${it.kind}`)}: ${it.label}`;
    row.append(box, document.createTextNode(it.kind === 'marks' ? name : `${name} · ${mb(it.bytes)}`)); list.append(row);
  }
  $('#clean-delete').disabled = !items.length;
}

async function deleteClean() {
  const ids = $$('#clean-list input:checked').map((b) => b.value);
  if (!ids.length || !await ask(t('clean.ask'))) return;
  try { const freed = await invoke('cleanup_delete', { ids }); toast(t('clean.freed') + mb(freed), 'ok'); state = await invoke('get_state'); renderChecks(); }
  catch (e) { toast(errText(e), 'err'); }
  scanClean();
}

// Puts the player's own BCPack tables in place if they are anywhere usual; `loud`: say so even when all is fine.
async function findTables(loud) {
  try {
    const r = await invoke('detect_tables');
    state = r.state; renderSettings(); renderChecks();
    if (r.status === 'copied') toast(t('tables.copied') + r.path, 'ok');
    else if (r.status === 'invalid') toast(t('tables.invalid'), 'err');
    else if (r.status === 'missing') toast(t('tables.missing'), 'err');
    else if (loud) toast(t('tables.ok'), 'ok');
  } catch (e) { toast(String(e), 'err'); }
}

(async () => {
  const gave = await invoke('give_default_picture').catch(() => false);
  wire();
  state = await invoke('get_state');
  if (state.tables_needed && !state.tables_ok) await findTables(false);
  renderSettings(); applyLang();
  if (gave) toast(t('defaults.given'), 'ok'); else sayWebMoved();
  ensureShell();
  checkUpdate();
  setInterval(checkUpdate, 4 * 60 * 60 * 1000); // a launcher published while this one stays open
  loadExperiments();
  loadReleases();
  loadCache();
  loadPreplay();
})();

// Launcher 0.2.0: play from the phone (Sunshine + Moonlight).
Object.assign(STRINGS.es, {
  "nav.mobile": "Móvil",
  "m.title": "Jugar en el móvil",
  "m.check": "Comprobar",
  "m.intro": "El juego sigue funcionando en este PC y tú lo ves y lo controlas desde el móvil. Se prepara una sola vez, siguiendo estos pasos. Los que ya están hechos se marcan en verde.",
  "m.sun.h": "Instala Sunshine en este PC",
  "m.sun.p": "Es gratis y envía la imagen al móvil. Al abrirlo la primera vez te pide crear un usuario y una contraseña: apúntalos, los usarás en el paso 3.",
  "m.sun.b": "Descargar Sunshine",
  "m.pad.h": "Activa el mando virtual",
  "m.pad.p": "Para que los botones del móvil lleguen al juego, Sunshine necesita un driver de mando: ViGEmBus (gratis) o el de Sunshine. Es un driver de Windows: lo instalas tú si quieres. Sin él se ve la imagen, pero el juego no recibe el mando.",
  "m.pad.b": "Cómo instalarlo",
  "m.add.h": "Añade el juego a Sunshine",
  "m.add.p": "Escribe el usuario y la contraseña de Sunshine y pulsa «Añadir». No se guardan en ningún sitio.",
  "m.add.b": "Añadir",
  "m.user": "Usuario de Sunshine",
  "m.pass": "Contraseña de Sunshine",
  "m.moon.h": "Instala Moonlight en el móvil",
  "m.moon.p": "En Android o iPhone, busca «Moonlight Game Streaming» en la tienda. Es gratis.",
  "m.moon.b": "Ver Moonlight",
  "m.pin.h": "Empareja el móvil",
  "m.pin.p": "Con el móvil en la misma wifi, abre Moonlight y toca tu PC: te dará un PIN de 4 cifras. Pulsa «Poner el PIN» y escríbelo en la pestaña «PIN» de la página de Sunshine (si el navegador avisa del certificado, es normal: es tu propio PC).",
  "m.pin.b": "Poner el PIN",
  "m.go.h": "¡A jugar!",
  "m.go.p": "En Moonlight toca «BY BOGDY AMD PORT PC EDITION». El juego se abre solo en el PC, con la versión y los ajustes de «Jugar». Al cerrar el juego, la conexión se corta. Antes, juega una vez en el PC con esa versión para que prepare sus shaders.",
  "m.fps.h": "¿Quita FPS?",
  "m.fps.p": "Solo mientras juegas en el móvil: enviar el vídeo cuesta algo. Si no lo usas, el juego va exactamente igual.",
  "m.touch.h": "Pantalla táctil",
  "m.touch.p": "Moonlight puede mostrar botones en la pantalla. Sirven para pasear y para los menús; para conducir o apuntar, mejor un mando Bluetooth.",
  "m.away.h": "Fuera de casa",
  "m.away.p": "Empieza probando en tu wifi. Para jugar desde fuera hace falta una VPN como Tailscale; no abras puertos del router.",
  "m.added": "Listo: «BY BOGDY AMD PORT PC EDITION» ya está en Sunshine.",
  "mobile.badLogin": "Usuario o contraseña de Sunshine incorrectos.",
  "mobile.noLogin": "Escribe el usuario y la contraseña de Sunshine.",
  "mobile.notRunning": "Sunshine no está abierto en este PC (paso 1).",
});
Object.assign(STRINGS.en, {
  "nav.mobile": "Phone",
  "m.title": "Play on your phone",
  "m.check": "Check",
  "m.intro": "The game keeps running on this PC while you see and control it from your phone. Set it up once with these steps; the ones already done turn green.",
  "m.sun.h": "Install Sunshine on this PC",
  "m.sun.p": "It is free and sends the picture to the phone. The first time you open it, it asks you to create a user name and password: note them down, step 3 needs them.",
  "m.sun.b": "Download Sunshine",
  "m.pad.h": "Turn on the virtual gamepad",
  "m.pad.p": "For the phone’s buttons to reach the game, Sunshine needs a gamepad driver: ViGEmBus (free) or Sunshine’s own. It is a Windows driver, so installing it is your choice. Without it you see the picture, but the game gets no gamepad.",
  "m.pad.b": "How to install it",
  "m.add.h": "Add the game to Sunshine",
  "m.add.p": "Type your Sunshine user name and password and press “Add”. They are not saved anywhere.",
  "m.add.b": "Add",
  "m.user": "Sunshine user name",
  "m.pass": "Sunshine password",
  "m.moon.h": "Install Moonlight on the phone",
  "m.moon.p": "On Android or iPhone, search the store for “Moonlight Game Streaming”. It is free.",
  "m.moon.b": "See Moonlight",
  "m.pin.h": "Pair the phone",
  "m.pin.p": "With the phone on the same Wi-Fi, open Moonlight and tap your PC: it shows a 4-digit PIN. Press “Enter the PIN” and type it in the “PIN” tab of Sunshine’s page (a certificate warning in the browser is normal: it is your own PC).",
  "m.pin.b": "Enter the PIN",
  "m.go.h": "Play!",
  "m.go.p": "In Moonlight, tap “BY BOGDY AMD PORT PC EDITION”. The game opens on the PC by itself, with the version and settings of “Play”. Closing the game ends the connection. Play that version once on the PC first, so it prepares its shaders.",
  "m.fps.h": "Does it cost FPS?",
  "m.fps.p": "Only while you play on the phone: sending the video costs something. When you do not use it, the game runs exactly the same.",
  "m.touch.h": "Touch screen",
  "m.touch.p": "Moonlight can show buttons on the screen. They work for walking around and menus; for driving or aiming, a Bluetooth gamepad is better.",
  "m.away.h": "Away from home",
  "m.away.p": "Start on your own Wi-Fi. Playing from elsewhere needs a VPN such as Tailscale; do not open router ports.",
  "m.added": "Done: “BY BOGDY AMD PORT PC EDITION” is now in Sunshine.",
  "mobile.badLogin": "Wrong Sunshine user name or password.",
  "mobile.noLogin": "Type your Sunshine user name and password.",
  "mobile.notRunning": "Sunshine is not open on this PC (step 1).",
});
let mobileAdded = false;
async function loadMobile() {
  let s;
  try { s = await invoke('mobile_state'); } catch (e) { toast(String(e), 'err'); return; }
  const done = { 1: s.installed && s.running, 2: s.vigem, 3: mobileAdded };
  for (const [n, ok] of Object.entries(done)) $(`#mstep-${n}`).classList.toggle('done', !!ok);
}
async function addToSunshine() {
  const user = $('#m-user').value, pass = $('#m-pass');
  try {
    await invoke('mobile_add', { user, pass: pass.value });
    mobileAdded = true; toast(t('m.added'), 'ok');
  } catch (e) { toast(t(String(e)), 'err'); }
  pass.value = '';
  loadMobile();
}

// Launcher 0.2.1: the F10 menu's settings, all of them and the same file; what is kept of the preparation.
const RECOMMENDED = {
  VICTORY_MENU_PICTURE: 'series-s-fsr', VICTORY_MENU_FSR_QUALITY: 'quality', VICTORY_FSR_VERSION: '',VICTORY_MENU_FRAMEGEN: '2', VICTORY_ANISOTROPY: '16',
  VICTORY_FPS_LINE: '1', VICTORY_PANEL: '0', VICTORY_AMBIENT_FLOOR: '0',VICTORY_FULLSCREEN: '', VICTORY_MOUSE_CAPTURE: '', VICTORY_IME_ENGLISH: '',
  VICTORY_MOUSE_SENSITIVITY: '1', VICTORY_MOUSE_INVERT_Y: '0', VICTORY_FPS_CAP: '', VICTORY_DISCORD_PRESENCE: '',
  VICTORY_KEY_A: '', VICTORY_KEY_B: '', VICTORY_KEY_X: '', VICTORY_KEY_Y: '', VICTORY_PAD_A: '', VICTORY_PAD_B: '', VICTORY_PAD_X: '', VICTORY_PAD_Y: '',
};
Object.assign(STRINGS.es, {
  'g.picture': 'Imagen', 'g.perf': 'Rendimiento', 'g.input': 'Ratón, teclado y mando', 'g.other': 'Otros',
  's.cap': 'Límite de FPS (fotogramas reales; la generación de fotogramas muestra el doble)', 'cap.none': 'Sin límite',
  's.interior': 'Luz en interiores sin luz (la mínima de una habitación sin lámpara ni sol; fuera no cambia nada)',
  'interior.game': 'La del juego', 'interior.low': 'Baja', 'interior.medium': 'Media', 'interior.high': 'Alta',
  's.fsrver': 'Versión de AMD FSR. Automática usa la más nueva que admite tu tarjeta: FSR 4 (ML) en RX 6000, 7000 y 9000; FSR 3.1 en las demás. En RX 6000/7000, FSR 4 se ve más nítido pero cuesta unos FPS; elige 3.1 si necesitas rendimiento.',
  'fsrver.auto': 'Automática', 'fsrver.31': '3.1 (más rápida, más suave)', 'fsrver.4': '4 (más nítida; RX 6000 o más nueva)',
  's.sens': 'Velocidad de la cámara con el ratón', 'sens.05': 'Baja', 'sens.1': 'Normal', 'sens.15': 'Alta', 'sens.2': 'Muy alta', 'sens.3': 'La más rápida',
  's.invert': 'Invertir el eje Y de la cámara con el ratón',
  'key.a': 'Teclado: A / confirmar', 'key.b': 'Teclado: B / atrás', 'key.x': 'Teclado: X', 'key.y': 'Teclado: Y',
  'key.enter': 'Intro (por defecto)', 'key.space': 'Espacio', 'key.back': 'Retroceso (por defecto)', 'key.xdef': 'X (por defecto)', 'key.ydef': 'Y (por defecto)',
  'pad.a': 'Mando: botón A', 'pad.b': 'Mando: botón B', 'pad.x': 'Mando: botón X', 'pad.y': 'Mando: botón Y',
  'pad.adef': 'A (por defecto)', 'pad.bdef': 'B (por defecto)', 'pad.xdef': 'X (por defecto)', 'pad.ydef': 'Y (por defecto)',
  's.skipnote': 'Sin marcar, cada arranque repasa la preparación antes de abrir el juego: con todo ya guardado son unos segundos.',
  'settings.note': 'Son los mismos ajustes que el menú F10 del juego y el mismo archivo: lo que cambies aquí aparece en F10 y lo que cambies en F10 aparece aquí. Casi todos se aplican en el siguiente arranque.',
  'settings.version': 'Se muestran los ajustes que acepta la versión elegida: ',
  'reset.ask': '¿Poner TODOS los ajustes en lo recomendado? También los del ratón, las teclas y el mando elegidos en el menú F10.',
  'cache.title': 'Shaders y pipelines guardados',
  'cache.shaders': 'Shaders: {n} guardados', 'cache.pipes': 'Pipelines: {ready} de {known} hechos', 'cache.lib': '{n} en la biblioteca',
  'cache.last': 'última preparación: {when}', 'cache.rt': ' (ray tracing)',
  'cache.kept': 'Se guardan en tu PC y se reutilizan en cada arranque y entre versiones; el launcher nunca los borra.',
  'cache.first': 'Todavía no hay una preparación terminada. La primera prepara todos los shaders del juego y tarda varios minutos: se hace una sola vez y se guarda. Los pipelines se van apuntando mientras juegas y se preparan en el arranque siguiente.',
  'cache.nopipes': 'Aún no hay pipelines apuntados: se apuntan mientras juegas, y el siguiente arranque los prepara (ese arranque tarda más).',
  'cache.new': 'Esta versión aún no se ha preparado en este modo: su primer arranque repasa los pipelines ya apuntados. Los shaders traducidos se reutilizan si el traductor de la versión no ha cambiado.',
});
Object.assign(STRINGS.en, {
  'g.picture': 'Picture', 'g.perf': 'Performance', 'g.input': 'Mouse, keyboard and gamepad', 'g.other': 'Other',
  's.cap': 'FPS limit (real frames; frame generation shows twice as many)', 'cap.none': 'No limit',
  's.interior': 'Interior light (the least light of a room no lamp or sun lights; nothing changes out of doors)',
  'interior.game': "The game's", 'interior.low': 'Low', 'interior.medium': 'Medium', 'interior.high': 'High',
  's.fsrver': 'AMD FSR version. Automatic uses the newest your card supports: FSR 4 (ML) on RX 6000, 7000 and 9000; FSR 3.1 on others. On RX 6000/7000 FSR 4 looks sharper but costs some FPS; pick 3.1 if you need performance.',
  'fsrver.auto': 'Automatic', 'fsrver.31': '3.1 (faster, softer)', 'fsrver.4': '4 (sharper; RX 6000 or newer)',
  's.sens': 'Mouse camera speed', 'sens.05': 'Low', 'sens.1': 'Normal', 'sens.15': 'High', 'sens.2': 'Very high', 'sens.3': 'Fastest',
  's.invert': 'Invert mouse camera Y',
  'key.a': 'Keyboard: A / confirm', 'key.b': 'Keyboard: B / back', 'key.x': 'Keyboard: X', 'key.y': 'Keyboard: Y',
  'key.enter': 'Enter (default)', 'key.space': 'Space', 'key.back': 'Backspace (default)', 'key.xdef': 'X (default)', 'key.ydef': 'Y (default)',
  'pad.a': 'Gamepad: A button', 'pad.b': 'Gamepad: B button', 'pad.x': 'Gamepad: X button', 'pad.y': 'Gamepad: Y button',
  'pad.adef': 'A (default)', 'pad.bdef': 'B (default)', 'pad.xdef': 'X (default)', 'pad.ydef': 'Y (default)',
  's.skipnote': 'Unticked, every start goes over the preparation before the game opens: with everything already kept it takes seconds.',
  'settings.note': "These are the game's F10 menu settings and the same file: what you change here shows in F10 and what you change in F10 shows here. Most apply at the next start.",
  'settings.version': 'Showing the settings the chosen version takes: ',
  'reset.ask': 'Set ALL settings to the recommended ones? Also the mouse, key and gamepad choices made in the F10 menu.',
  'cache.title': 'Kept shaders and pipelines',
  'cache.shaders': 'Shaders: {n} kept', 'cache.pipes': 'Pipelines: {ready} of {known} made', 'cache.lib': '{n} in the library',
  'cache.last': 'last preparation: {when}', 'cache.rt': ' (ray tracing)',
  'cache.kept': 'They are kept on your PC and used again at every start and between versions; the launcher never deletes them.',
  'cache.first': "No preparation has finished yet. The first one prepares all the game's shaders and takes several minutes: it is done once and kept. Pipelines are noted while you play and prepared at the next start.",
  'cache.nopipes': 'No pipelines noted yet: they are noted while you play, and the next start prepares them (that start takes longer).',
  'cache.new': "This version has not been prepared in this mode yet: its first start goes over the pipelines already noted. Translated shaders are used again if the version's translator has not changed.",
});

// What is kept of the shaders and pipelines (read from the newest finished preparation; nothing is written).
let cacheState = null;
async function loadCache() {
  try { cacheState = await invoke('cache_state', { tag: $('#play-version').value || '' }); } catch { cacheState = null; }
  renderCache();
}

function renderCache() {
  const box = $('#cache-state'); if (!box) return;
  box.hidden = !cacheState; if (!cacheState) return;
  const n = (v) => Number(v).toLocaleString(lang);
  const c = cacheState; const p = c.last;
  box.replaceChildren(el('b', '', t('cache.title')));
  // Versions that make their pipelines in the game: that cache's file, or what the first start does.
  if (c.in_game) {
    if (c.library_bytes) box.append(el('p', 'small', fill(t('cache.ingame'), { mb: mb(c.library_bytes), when: when(c.library_when) })));
    box.append(el('p', 'muted small', `${c.library_bytes ? '' : `${t('cache.ingame.first')} `}${t('cache.kept')}`));
    return;
  }
  if (!p) { box.append(el('p', 'muted small', t('cache.first'))); return; }
  const parts = [fill(t('cache.shaders'), { n: n(p.shaders) })];
  if (p.pipelines_known) parts.push(`${fill(t('cache.pipes'), { ready: n(p.pipelines_ready), known: n(p.pipelines_known) })}${p.library ? ` (${fill(t('cache.lib'), { n: n(p.library) })})` : ''}`);
  parts.push(fill(t('cache.last'), { when: when(c.last_when) }) + (p.kind === 'rt' ? t('cache.rt') : ''));
  box.append(el('p', 'small', parts.join(' · ')));
  const notes = [t('cache.kept')];
  if (!p.pipelines_known) notes.unshift(t('cache.nopipes'));
  else if (c.mode && !c.prepared) notes.unshift(t('cache.new'));
  box.append(el('p', 'muted small', notes.join(' ')));
}
// Launcher 0.3.0: the checks before PLAY, the last run's FPS screen, the preset by VRAM and RAM, sizes of the caches.
Object.assign(STRINGS.es, {
  'pp.title': 'Antes de jugar', 'pp.allok': 'Todo listo para jugar.',
  'pp.running': 'El juego no está abierto', 'pp.running.block': 'El juego (o una preparación) ya está abierto: ciérralo antes de arrancarlo otra vez.',
  'pp.folder': 'Carpeta del juego', 'pp.folder.warn': 'La carpeta del juego ya no tiene game_scarlett_master.exe: elígela otra vez en Ajustes.',
  'pp.ttpf': 'Tabla gráfica del juego (ttdb_graphics.ttpf)', 'pp.ttpf.warn': 'data\\ttdb\\graphics\\ttdb_graphics.ttpf falta o no mide 34.411.776 bytes (bytes: {n}): no es la versión 1.0.2.1 del juego o está incompleta; el juego puede cerrarse o verse mal.',
  'pp.appdata0': 'appdata0.rpf junto al juego', 'pp.appdata0.warn': 'Falta appdata0.rpf junto a game_scarlett_master.exe: la carpeta del juego está incompleta y el juego puede cerrarse al arrancar.',
  'pp.disk': 'Espacio libre en el disco de las cachés: {n} GB', 'pp.disk.warn': 'Quedan {n} GB libres en el disco de las cachés (menos de 10): la preparación de shaders y la memoria virtual de Windows necesitan sitio. Libera espacio.',
  'pp.ram': 'Memoria RAM libre: {n} GB', 'pp.ram.warn': 'Solo hay {n} GB de RAM libres (menos de 6): el juego reserva entre 9 y 12 GB. Cierra el navegador y otros programas antes de jugar.',
  'pp.commit': 'Memoria que Windows aún puede reservar: {n} GB', 'pp.commit.warn': 'Windows solo puede reservar {n} GB más (menos de 8) y el juego reserva entre 9 y 12 GB: puede cerrarse por falta de memoria. Cierra programas o deja que Windows gestione el archivo de paginación.',
  'pp.prepared': 'Versión preparada', 'pp.prepared.info': 'Esta versión aún no está preparada en este modo: el arranque prepara primero los shaders y tarda unos minutos (se hace una vez y se guarda).',
  'pp.driver': 'Driver de la gráfica', 'pp.driver.warn': 'Windows no encuentra una gráfica con su driver (solo el adaptador básico): instala el driver de tu gráfica AMD (AMD Software: Adrenalin Edition).',
  'pp.unknown': 'no se pudo comprobar',
  'last.button': 'Última partida: FPS', 'last.title': 'Última partida', 'last.loading': 'Leyendo el registro de la partida…',
  'last.none': 'Todavía no hay ningún registro de partida: juega y, al cerrar el juego, aparece aquí.',
  'last.when': 'Terminó', 'last.length': 'Duración', 'last.min': ' min', 'last.setup': 'Imagen y modo',
  'last.all': 'FPS reales (mediana de todo lo jugado)', 'last.world': 'En el mundo abierto', 'last.light': 'En escenas ligeras (cinemáticas, interiores)',
  'last.low': 'Momentos lentos (9 de cada 10 ventanas van por encima)', 'last.long': 'Fotogramas de más de 100 ms (tirones)', 'last.errors': 'Líneas de ERROR en el registro', 'last.warnings': 'Avisos (WARN)',
  'last.share': '{n} % del tiempo', 'last.breakdown': 'Desglose', 'last.compare': 'Comparada con la partida anterior ({when})',
  'last.better': 'Mejor que la anterior', 'last.worse': 'Peor que la anterior', 'last.same': 'Igual que la anterior (menos de un 3 % de diferencia)',
  'last.noprev': 'No hay una partida anterior jugada con la que comparar.',
  'last.differs': 'Ojo: la partida anterior usó otra imagen u otro modo ({what}), así que la comparación no es justa.',
  'last.live': 'El juego está abierto: estas cifras son de la partida en curso y pueden estar incompletas.',
  'last.real': 'FPS reales: los que dibuja el juego. La generación de fotogramas muestra el doble en pantalla.',
  'last.before': 'antes {v}',
  'tier.16': 'Perfil recomendado: gráfica de 16 GB o más ({vram} GB). Es la clase del PC de pruebas: los ajustes por defecto.',
  'tier.12': 'Perfil recomendado: gráfica de 12 GB ({vram} GB). La misma imagen que por defecto.',
  'tier.8': 'Perfil recomendado: gráfica de 8 GB ({vram} GB). La misma imagen, con más VRAM libre para que no haya tirones.',
  'tier.low': 'Perfil recomendado: gráfica de menos de 8 GB ({vram} GB). FSR más ligero y menos espacio para texturas; no es el tamaño para el que está hecho el port.',
  'pc.apply': 'Aplicar este perfil',
  'pc.unmeasured': 'Es una recomendación, no una medida: el port solo se ha probado en un Ryzen 5 3600X con RX 9060 XT de 16 GB y 48 GB de RAM. En otras gráficas no hay cifras todavía; si algo va peor, vuelve a «Recomendado» en Ajustes. Solo cambia la imagen, FSR, generación de fotogramas, filtrado y el espacio para texturas.',
  'note.ram.16': 'Tienes {ram} GB de RAM: el juego reserva entre 9 y 12 GB. Con 16 GB o menos cierra el navegador y otros programas antes de jugar, y deja que Windows gestione el archivo de paginación; puede haber tirones y cierres.',
  'note.ram.32': 'Tienes {ram} GB de RAM: suficiente, pero el juego reserva entre 9 y 12 GB. Si tienes el navegador con muchas pestañas u otros programas grandes, ciérralos. (El PC de pruebas tiene 48 GB.)',
  'note.try.x': 'Tienes {cores} núcleos y {vram} GB de VRAM, más que el PC de pruebas: puedes probar la imagen «1440p (escena 1080p) + AMD FSR» en Jugar. No está medido en tu PC; si va peor, vuelve a Series S + FSR.',
  'why.room.full': '80 % de la VRAM para texturas, el valor por defecto (medido con 16 GB).',
  'clean.note': 'Solo lo que se puede borrar con seguridad: versiones no elegidas, descargas a medias, registros de más de 30 días y marcas de preparación de versiones que ya no están. Nunca las partidas guardadas, los ajustes ni las cachés de shaders. No se puede borrar con el juego abierto.',
  'kind.marks': 'marcas de preparación de versiones que ya no están instaladas',
  'size.title': 'Cuánto ocupa cada cosa', 'size.scan': 'Medir', 'size.measuring': 'Midiendo… (con muchos shaders tarda un poco)',
  'size.note': 'Las cachés de shaders y pipelines son comunes a todas las versiones y no llevan el nombre de la versión: el launcher no puede saber con certeza cuáles son de una versión que ya no tienes, así que las muestra y no las borra.',
  'size.shaders': 'Shaders traducidos', 'size.pipelines': 'Pipelines', 'size.images': 'Programa del juego preparado', 'size.logs': 'Registros', 'size.versions': 'Versiones instaladas',
  'size.saves': 'Partidas guardadas', 'size.copies': 'Copias de partidas',
  'size.shared': 'se conserva', 'size.list': 'ver la lista de arriba', 'size.never': 'nunca se borra', 'size.files': '{n} archivos', 'size.total': 'Total',
});
Object.assign(STRINGS.en, {
  'pp.title': 'Before you play', 'pp.allok': 'Everything is ready to play.',
  'pp.running': 'The game is not open', 'pp.running.block': 'The game (or a preparation) is already running: close it before starting it again.',
  'pp.folder': 'Game folder', 'pp.folder.warn': 'The game folder no longer has game_scarlett_master.exe: choose it again in Settings.',
  'pp.ttpf': 'Game graphics table (ttdb_graphics.ttpf)', 'pp.ttpf.warn': 'data\\ttdb\\graphics\\ttdb_graphics.ttpf is missing or is not 34,411,776 bytes (bytes: {n}): not version 1.0.2.1 of the game, or incomplete; the game may close or look wrong.',
  'pp.appdata0': 'appdata0.rpf beside the game', 'pp.appdata0.warn': 'appdata0.rpf is missing beside game_scarlett_master.exe: the game folder is incomplete and the game may close at its start.',
  'pp.disk': "Free space on the caches' drive: {n} GB", 'pp.disk.warn': "{n} GB are free on the caches' drive (under 10): the shader preparation and Windows' virtual memory need room. Free some space.",
  'pp.ram': 'Free RAM: {n} GB', 'pp.ram.warn': 'Only {n} GB of RAM are free (under 6): the game commits 9 to 12 GB. Close the browser and other programs before playing.',
  'pp.commit': 'Memory Windows can still commit: {n} GB', 'pp.commit.warn': 'Windows can commit only {n} GB more (under 8) and the game commits 9 to 12 GB: it may close for lack of memory. Close programs or let Windows manage the page file.',
  'pp.prepared': 'Version prepared', 'pp.prepared.info': 'This version is not prepared in this mode yet: the start prepares the shaders first and takes a few minutes (done once and kept).',
  'pp.driver': 'Graphics driver', 'pp.driver.warn': "Windows finds no graphics card with a driver of its own (only the basic adapter): install your AMD card's driver (AMD Software: Adrenalin Edition).",
  'pp.unknown': 'could not be checked',
  'last.button': 'Last session: FPS', 'last.title': 'Last session', 'last.loading': "Reading the session's log…",
  'last.none': 'There is no session log yet: play and, when the game closes, it shows here.',
  'last.when': 'Ended', 'last.length': 'Length', 'last.min': ' min', 'last.setup': 'Picture and mode',
  'last.all': 'Real FPS (median of all that was played)', 'last.world': 'In the open world', 'last.light': 'In light scenes (cutscenes, interiors)',
  'last.low': 'Slow moments (9 windows of 10 are above)', 'last.long': 'Frames over 100 ms (stutters)', 'last.errors': 'ERROR lines in the log', 'last.warnings': 'Warnings (WARN)',
  'last.share': '{n} % of the time', 'last.breakdown': 'Breakdown', 'last.compare': 'Compared with the session before ({when})',
  'last.better': 'Better than the one before', 'last.worse': 'Worse than the one before', 'last.same': 'The same as the one before (under 3 % apart)',
  'last.noprev': 'There is no earlier played session to compare with.',
  'last.differs': 'Mind: the session before used another picture or mode ({what}), so the comparison is not a fair one.',
  'last.live': 'The game is open: these numbers are of the session in progress and may be incomplete.',
  'last.real': 'Real FPS: the frames the game draws. Frame generation shows twice as many on screen.',
  'last.before': 'before {v}',
  'tier.16': "Recommended profile: a card of 16 GB or more ({vram} GB). The test PC's class: the default settings.",
  'tier.12': 'Recommended profile: a 12 GB card ({vram} GB). The same picture as the defaults.',
  'tier.8': 'Recommended profile: an 8 GB card ({vram} GB). The same picture, with more VRAM left free against stutters.',
  'tier.low': 'Recommended profile: a card under 8 GB ({vram} GB). A lighter FSR and less room for textures; the port is not made for this size.',
  'pc.apply': 'Apply this profile',
  'pc.unmeasured': 'A recommendation, not a measurement: the port has only been tested on a Ryzen 5 3600X with an RX 9060 XT 16 GB and 48 GB of RAM. There are no numbers for other cards yet; if something runs worse, go back to "Recommended" in Settings. It changes only the picture, FSR, frame generation, filtering and the room for textures.',
  'note.ram.16': 'You have {ram} GB of RAM: the game commits 9 to 12 GB. With 16 GB or less close the browser and other programs before playing, and let Windows manage the page file; there can be stutters and crashes.',
  'note.ram.32': 'You have {ram} GB of RAM: enough, but the game commits 9 to 12 GB. Close a browser with many tabs or other big programs. (The test PC has 48 GB.)',
  'note.try.x': 'You have {cores} cores and {vram} GB of VRAM, more than the test PC: you can try the picture "1440p (1080p scene) + AMD FSR" in Play. It is not measured on your PC; if it runs worse, go back to Series S + FSR.',
  'why.room.full': '80 % of the VRAM for textures, the default (measured with 16 GB).',
  'clean.note': 'Only what is safe to delete: versions not chosen, unfinished downloads, logs older than 30 days and preparation marks of versions that are gone. Never the saved games, the settings or the shader caches. Nothing can be deleted while the game is open.',
  'kind.marks': 'preparation marks of versions no longer installed',
  'size.title': 'What takes how much', 'size.scan': 'Measure', 'size.measuring': 'Measuring… (with many shaders it takes a while)',
  'size.note': "The shader and pipeline caches are shared by every version and do not carry a version's name: the launcher cannot tell for certain which belong to a version you no longer have, so it shows them and does not delete them.",
  'size.shaders': 'Translated shaders', 'size.pipelines': 'Pipelines', 'size.images': "The game's program, prepared", 'size.logs': 'Logs', 'size.versions': 'Installed versions',
  'size.saves': 'Saved games', 'size.copies': 'Copies of saved games',
  'size.shared': 'kept', 'size.list': 'see the list above', 'size.never': 'never deleted', 'size.files': '{n} files', 'size.total': 'Total',
});

// The checks before PLAY (read on this PC; only "block" stops a start).
let preplay = [];
async function loadPreplay() {
  try { preplay = await invoke('preplay_checks', { tag: $('#play-version').value || '' }); } catch { preplay = []; }
  renderPreplay();
  return preplay;
}

function renderPreplay() {
  const box = $('#preplay'); if (!box) return;
  box.hidden = !preplay.length; if (!preplay.length) return;
  box.replaceChildren(el('b', '', t('pp.title')));
  const bad = preplay.filter((c) => c.level !== 'ok');
  const list = el('div', 'rec');
  for (const c of bad) {
    const vars = { n: c.value ?? '?', files: (c.files || []).join(', ') };
    const d = el('div', `item ${c.level === 'warn' || c.level === 'block' ? 'warn' : ''}`);
    if (c.level === 'unknown') d.append(el('b', '', `? ${fill(t(`pp.${c.code}`), vars)}`), el('p', '', t('pp.unknown')));
    else d.append(el('b', '', `${c.level === 'info' ? 'ℹ' : '⚠'} ${fill(tp(`pp.${c.code}.${c.level}`), vars)}`));
    list.append(d);
  }
  const fine = preplay.filter((c) => c.level === 'ok').map((c) => `✓ ${fill(t(`pp.${c.code}`), { n: c.value ?? '?' })}`);
  if (!bad.length) { const d = el('div', 'item ok'); d.append(el('b', '', `✓ ${t('pp.allok')}`)); list.append(d); }
  box.append(list, el('p', 'muted small', fine.join(' · ')));
}

// The last run's FPS screen. `session`: the start that just ended (its version, when the launcher started it).
let lastRunBusy = false;
async function showLastRun(session) {
  if (lastRunBusy) return;
  lastRunBusy = true;
  const body = $('#fps-body'); body.replaceChildren(el('div', 'muted', t('last.loading')));
  try { $('#fps-dialog').showModal(); } catch { /* already open */ }
  let run = null; let live = false;
  try { run = await invoke('last_run'); live = (await loadPreplay()).some((c) => c.code === 'running' && c.level === 'block'); } catch (e) { toast(String(e), 'err'); }
  finally { lastRunBusy = false; }
  renderLastRun(run, session, live);
}

function renderLastRun(run, session, live) {
  const body = $('#fps-body'); body.replaceChildren();
  const last = run && run.last;
  if (!last) { body.append(el('div', 'muted', t('last.none'))); return; }
  const s = last.summary; const p = run.previous; const d = run.delta;
  const setup = (r) => [r.picture, r.mode].filter(Boolean).join(' · ') || '–';
  // A number with what it was the run before, when there is one.
  const withBefore = (now, before) => (p && before != null ? `${now}  (${fill(t('last.before'), { v: before })})` : String(now));
  const share = (n) => (s.windows ? ` · ${fill(t('last.share'), { n: Math.round((100 * n) / s.windows) })}` : '');
  if (live) body.append(el('div', 'item warn', t('last.live')));
  if (session && session.tag) body.append(el('div', '', session.tag));
  const head = el('dl', 'facts');
  for (const [k, v] of [['last.when', when(last.when)], ['last.length', `${s.minutes}${t('last.min')}`], ['last.setup', setup(last)]]) head.append(el('dt', '', t(k)), el('dd', '', v));
  body.append(head);
  if (!s.windows) { body.append(el('div', 'muted', t('fps.nodata'))); }
  else {
    const dl = el('dl', 'facts');
    const ps = p ? p.summary : {};
    for (const [k, v] of [
      ['last.all', withBefore(fps(s.all_fps), p && fps(ps.all_fps))],
      ['last.world', withBefore(fps(s.world_fps), p && fps(ps.world_fps)) + share(s.world_windows)],
      ['last.light', withBefore(fps(s.light_fps), p && fps(ps.light_fps)) + share(s.light_windows)],
      ['last.low', withBefore(fps(s.low_fps), p && fps(ps.low_fps))],
      ['last.long', withBefore(s.long_frames, p && ps.long_frames)],
    ]) dl.append(el('dt', '', t(k)), el('dd', '', v));
    body.append(el('b', '', t('last.breakdown')), dl, el('p', 'muted small', t('last.real')));
  }
  const errs = el('dl', 'facts');
  for (const [k, v] of [['last.errors', withBefore(s.errors, p && p.summary.errors)], ['last.warnings', withBefore(s.warnings, p && p.summary.warnings)]]) errs.append(el('dt', '', t(k)), el('dd', '', v));
  body.append(errs);
  if (!p) { body.append(el('p', 'muted small', t('last.noprev'))); return; }
  const cmp = el('div', 'rec');
  cmp.append(el('b', '', fill(t('last.compare'), { when: when(p.when) })));
  if (d && d.verdict) {
    const sign = (v) => (v == null ? '–' : `${v > 0 ? '+' : ''}${v.toFixed(1)}`);
    const line = el('div', `item ${d.verdict === 'better' ? 'ok' : d.verdict === 'worse' ? 'warn' : ''}`);
    line.append(el('b', '', `${t(`last.${d.verdict}`)}: ${sign(d.all_fps)} FPS`));
    cmp.append(line);
  }
  if (!run.same_settings) cmp.append(el('p', 'muted small', fill(t('last.differs'), { what: setup(p) })));
  body.append(cmp);
}

// How much each folder takes (measured only when asked: hundreds of thousands of shader files).
let sizes = null; let measuring = false;
async function scanSizes() {
  if (measuring) return;
  measuring = true; renderSizes();
  try { sizes = await invoke('cache_sizes'); } catch (e) { toast(String(e), 'err'); }
  finally { measuring = false; }
  renderSizes();
}

function renderSizes() {
  const list = $('#size-list'); if (!list) return; list.replaceChildren();
  if (measuring) { list.append(el('dd', 'muted', t('size.measuring'))); return; }
  if (!sizes) return;
  for (const p of sizes) {
    list.append(el('dt', '', t(`size.${p.id}`)),
      el('dd', '', `${mb(p.bytes)} · ${fill(t('size.files'), { n: Number(p.files).toLocaleString(lang) })} · ${t(`size.${p.rule}`)}`));
  }
  list.append(el('dt', '', t('size.total')), el('dd', '', mb(sizes.reduce((a, p) => a + p.bytes, 0))));
}
// Launcher 0.4.0: versions from beta.23 (their program carries the BCPack tables and makes its
// pipelines in the game at the first start) and the screen of a start that failed early.
Object.assign(STRINGS.es, {
  'own.note': 'Esta versión lleva las tablas de texturas dentro y crea sus pipelines en el juego. Las opciones de imagen (FSR, generación de fotogramas, límite de FPS) están en el menú del propio juego y se guardan junto a tus partidas; aquí cuenta la consola (Series S o X) de la imagen elegida.',
  'cache.ingame': 'Pipelines creados y guardados por el juego: {mb} (última vez: {when})',
  'cache.ingame.first': 'Todavía no hay pipelines guardados: la primera partida los crea todos antes de que el juego responda (espera a que termine la cuenta de arriba; tarda unos minutos y se hace una sola vez).',
  'size.engine': 'Shaders y pipelines (beta23 en adelante)',
  'pp.firststart': 'Pipelines creados', 'pp.firststart.info': 'La primera partida con esta versión crea todos los pipelines antes de que el juego responda: espera a que termine la cuenta de arriba (unos minutos, una sola vez).',
  'pp.dlls': 'DLL de la versión completas', 'pp.dlls.warn': 'Faltan DLL de esta versión: {files}. El juego puede no arrancar: desinstálala e instálala de nuevo (y revisa si el antivirus las ha apartado).',
  'pp.dlls.ask': 'Faltan DLL: {files}. Lo normal es que el juego no arranque; reinstala la versión. ¿Intentar jugar igualmente?',
  'fail.title': 'La partida con {tag} se cerró con un error antes de empezar',
  'fail.code': '(código {code})',
  'fail.dll': 'Falta una DLL: instala Microsoft Visual C++ 2015-2022 x64 y vuelve a probar.',
  'fail.olddll': 'Una DLL del sistema es demasiado antigua: actualiza Windows y el driver de la gráfica.',
  'fail.cpu': 'Este procesador no tiene AVX2/FMA (x86-64-v3), que esta versión necesita.',
  'fail.crash': 'El programa se cerró de golpe (a menudo el driver de la gráfica): actualiza el driver y vuelve a probar.',
  'fail.memory': 'Windows se quedó sin memoria: cierra programas o agranda el archivo de paginación.',
  'fail.internal': 'El programa se detuvo tras un error interno.',
  'fail.error': 'El arranque informó de un error: las líneas de abajo dicen cuál.',
  'fail.other': 'El arranque terminó con un error: las líneas de abajo dicen cuál.',
  'fail.nothing': 'El arranque no dejó nada escrito.',
  'fail.src.script': 'Arranque', 'fail.src.log': 'Registro del juego (final)', 'fail.src.console': 'Consola del juego (final)',
  'fail.help': 'Si no sabes qué hacer, copia estas líneas y pásalas en Discord.',
  'cap.own': 'Límite de FPS: en esta versión se elige en el menú del propio juego (F10).',
  's.intro': 'Saltar intro', 's.intronote': 'Desde la beta23: el juego empieza sin la intro. Apagado por defecto.',
  // Launcher 1.3.0: versions (V1.7, V1.8) whose start never reads the settings file.
  'f1.own': 'En esta versión la imagen, AMD FSR, la generación de fotogramas, el filtrado, el ratón, el teclado, el mando y Discord se eligen en el menú del propio juego (F10) y se guardan junto a tus partidas.',
  // V1.8 on: the Play page's switches go over the F10 menu.
  'f1.own.switches': 'En esta versión la imagen, AMD FSR, el filtrado, el ratón, el teclado, el mando y Discord se eligen en el menú del propio juego (F10) y se guardan junto a tus partidas, salvo la generación de fotogramas, el HDR y la calidad de imagen de la página Jugar, que mandan sobre el F10.',
  'profile.own': 'En esta versión los perfiles no cambian nada: todo se elige en el menú del propio juego (F10).',
});
Object.assign(STRINGS.en, {
  'own.note': "This version carries the texture tables inside it and makes its pipelines in the game. The picture options (FSR, frame generation, FPS cap) are in the game's own menu and are kept beside your saved games; here the console (Series S or X) of the chosen picture is what counts.",
  'cache.ingame': 'Pipelines made and kept by the game: {mb} (last time: {when})',
  'cache.ingame.first': 'No pipelines kept yet: the first session makes them all before the game takes input (wait for the count at the top to finish; it takes a few minutes and is done once).',
  'size.engine': 'Shaders and pipelines (beta23 on)',
  'pp.firststart': 'Pipelines made', 'pp.firststart.info': 'The first session with this version makes every pipeline before the game takes input: wait for the count at the top to finish (a few minutes, once).',
  'pp.dlls': "The version's DLLs are all there", 'pp.dlls.warn': 'DLLs of this version are missing: {files}. The game may not start: uninstall it and install it again (and check whether the antivirus took them).',
  'pp.dlls.ask': 'Missing DLLs: {files}. The game will most likely not start; install the version again. Try to play anyway?',
  'fail.title': 'The session with {tag} closed with an error before it began',
  'fail.code': '(code {code})',
  'fail.dll': 'A DLL is missing: install Microsoft Visual C++ 2015-2022 x64 and try again.',
  'fail.olddll': 'A system DLL is too old: update Windows and the graphics driver.',
  'fail.cpu': 'This processor lacks AVX2/FMA (x86-64-v3), which this version needs.',
  'fail.crash': 'The program closed suddenly (often the graphics driver): update the driver and try again.',
  'fail.memory': 'Windows ran out of memory: close programs or enlarge the page file.',
  'fail.internal': 'The program stopped itself after an internal error.',
  'fail.error': 'The start reported an error: the lines below say which.',
  'fail.other': 'The start ended with an error: the lines below say which.',
  'fail.nothing': 'The start left nothing written.',
  'fail.src.script': 'Start', 'fail.src.log': "Game log (end)", 'fail.src.console': "Game console (end)",
  'fail.help': 'If you do not know what to do, copy these lines and share them on Discord.',
  'cap.own': "FPS cap: in this version it is set in the game's own menu (F10).",
  's.intro': 'Skip intro', 's.intronote': 'From beta23: the game starts without the intro. Off by default.',
  'f1.own': "In this version the picture, AMD FSR, frame generation, texture filtering, mouse, keyboard, gamepad and Discord are chosen in the game's own menu (F10) and kept beside your saved games.",
  'f1.own.switches': "In this version the picture, AMD FSR, texture filtering, mouse, keyboard, gamepad and Discord are chosen in the game's own menu (F10) and kept beside your saved games, except the Play page's frame generation, HDR and image quality, which override the F10 menu.",
  'profile.own': "In this version profiles change nothing: everything is chosen in the game's own menu (F10).",
});

Object.assign(STRINGS.es, {
  'pp.gpu': 'Tarjeta gráfica compatible (shaders de malla)',
  'pp.gpu.warn': 'Tu GPU no es compatible: mínimo RX 6000 (RDNA2). Las RX 5000 (RDNA1) y las tarjetas sin mesh shaders no pueden mover este motor; el juego puede no arrancar o cerrarse.',
  'pp.gpu.ask': 'Tu GPU no es compatible: mínimo RX 6000 (RDNA2). El juego puede no arrancar o cerrarse. ¿Jugar de todos modos?',
});
Object.assign(STRINGS.en, {
  'pp.gpu': 'Supported graphics card (mesh shaders)',
  'pp.gpu.warn': 'Your GPU is not supported: RX 6000 (RDNA2) minimum. RX 5000 (RDNA1) and cards without mesh shaders cannot run this engine; the game may not start or may close.',
  'pp.gpu.ask': 'Your GPU is not supported: RX 6000 (RDNA2) minimum. The game may not start or may close. Play anyway?',
});
Object.assign(STRINGS.es, {
  'nav.mods': 'Mods', 'mods.title': 'Mods', 'mods.menu': 'Menú de mods (modo historia)',
  'mods.intro': 'Opcional y apagado por defecto. Bogdy Menu (con estilo VIctory Bogdy, español/inglés y teclas que no chocan con el motor). El launcher usa el menú incluido en V2.4, comprueba su SHA-256 y pone en el juego solo el elegido al pulsar Jugar. Se abre con F2.',
  'mods.warn': 'Aviso: solo modo historia, bajo tu responsabilidad, nunca online. Un trainer puede afectar a tus partidas guardadas: haz una copia (página Partidas) antes de usarlo.',
  'mods.choice': 'Menú en el juego', 'mods.off.name': 'Apagado',
  'mods.install': 'Instalar / actualizar', 'mods.uninstall': 'Desinstalar',
  'mods.none': 'No instalado.', 'mods.state': '{tag} instalado (SHA-256 {sha}…).',
  'mods.on': 'En el juego: {name}, se abre con {key}.', 'mods.offnow': 'Apagado: el juego empieza sin menú de mods.',
  'mods.local': 'Prueba local: Bogdy Menu se instala desde el zip de VICTORY_BOGDY_MENU_ZIP.',
  'mods.ready': 'Listo para instalar: {ver} viene con tu versión del juego (sin internet).',
  'mods.working': 'Descargando y comprobando…', 'mods.done': '{name} instalado, comprobado y elegido.',
  'mods.needinstall': 'Instala {name} primero.',
  'mods.bogdy.by': 'de VIctory Bogdy (MIT)',
  'mods.credits': 'Créditos y licencias',
  'mods.credits.p': 'Los créditos y las licencias de terceros están en el archivo NOTICE.md junto al launcher y en «Ver licencias».',
  'mods.lic.bogdy': 'Ver licencias (Bogdy Menu)',
});
Object.assign(STRINGS.en, {
  'nav.mods': 'Mods', 'mods.title': 'Mods', 'mods.menu': 'Mod menu (story mode)',
  'mods.intro': "Optional and off by default. Bogdy Menu (with the VIctory Bogdy look, Spanish/English and keys that don't clash with the engine). The launcher uses the menu included in V2.4, checks its SHA-256 and puts only the chosen one in the game when you press Play. Opens with F2.",
  'mods.warn': 'Warning: story mode only, at your own risk, never online. A trainer can affect your saved games: back them up (Saves page) before using it.',
  'mods.choice': 'Menu in the game', 'mods.off.name': 'Off',
  'mods.install': 'Install / update', 'mods.uninstall': 'Uninstall',
  'mods.none': 'Not installed.', 'mods.state': '{tag} installed (SHA-256 {sha}…).',
  'mods.on': 'In the game: {name}, opens with {key}.', 'mods.offnow': 'Off: the game starts without a mod menu.',
  'mods.local': 'Local test: Bogdy Menu installs from the zip in VICTORY_BOGDY_MENU_ZIP.',
  'mods.ready': 'Ready to install: {ver} came with your game version (works offline).',
  'mods.working': 'Downloading and checking…', 'mods.done': '{name} installed, checked and chosen.',
  'mods.needinstall': 'Install {name} first.',
  'mods.bogdy.by': 'by VIctory Bogdy (MIT)',
  'mods.credits': 'Credits and licences',
  'mods.credits.p': 'Third-party credits and licences are in the NOTICE.md file beside the launcher and in \u201cView licences\u201d.',
  'mods.lic.bogdy': 'View licences (Bogdy Menu)',
});
let modsState = null;
function renderMods(s) {
  modsState = s;
  const byId = Object.fromEntries((s.menus || []).map((m) => [m.id, m]));
  for (const r of document.querySelectorAll('input[name="mods-choice"]')) {
    r.checked = r.value === s.choice;
    r.disabled = r.value !== 'off' && !(byId[r.value] && byId[r.value].installed);
  }
  for (const id of ['bogdy']) {
    const m = byId[id] || {};
    $(`#mods-${id}`).textContent = m.installed ? t('mods.state').replace('{tag}', m.tag).replace('{sha}', (m.sha256 || '').slice(0, 12)) : (m.bundled ? t('mods.ready').replace('{ver}', m.bundled) : t('mods.none'));
    $(`#mods-uninstall-${id}`).disabled = !m.installed;
    $(`#mods-lic-${id}`).disabled = !m.installed;
  }
  const on = byId[s.choice];
  let status = on ? t('mods.on').replace('{name}', on.name).replace('{key}', on.menu_key) : t('mods.offnow');
  if (s.local_test) status += ' ' + t('mods.local');
  $('#mods-status').textContent = status;
}
async function loadMods() {
  try { renderMods(await invoke('mods_state')); } catch (e) { toast(String(e), 'err'); }
  loadWebMods();
}
// Local entries from the retired community catalog.
Object.assign(STRINGS.es, { 'wm.title': 'Mods de la comunidad', 'wm.intro': 'El catálogo de la comunidad ya no está disponible.', 'wm.warn': 'Son programas de terceros, no míos: mira su código antes de usarlos. No están probados en VIctory-AMD salvo que lo ponga.', 'wm.refresh': 'Actualizar lista', 'wm.site': 'Abrir la web', 'wm.download': 'Descargar', 'wm.update': 'Actualizar', 'wm.open': 'Abrir carpeta', 'wm.remove': 'Quitar', 'wm.source': 'Código', 'wm.installed': 'Descargado: {tag}', 'wm.works': 'Funciona en: {list}', 'wm.offline': 'sin conexión: copia guardada', 'wm.updated': 'actualizada {when}', 'wm.empty': 'No hay mods en la lista.', 'wm.done': '{name} descargado.' });
Object.assign(STRINGS.en, { 'wm.title': 'Community mods', 'wm.intro': "The community catalog is no longer available.", 'wm.warn': 'These are third-party programs, not mine: read their code before using them. Not tested on VIctory-AMD unless it says so.', 'wm.refresh': 'Refresh list', 'wm.site': 'Open the site', 'wm.download': 'Download', 'wm.update': 'Update', 'wm.open': 'Open folder', 'wm.remove': 'Remove', 'wm.source': 'Source', 'wm.installed': 'Downloaded: {tag}', 'wm.works': 'Works on: {list}', 'wm.offline': 'offline: saved copy', 'wm.updated': 'updated {when}', 'wm.empty': 'No mods in the list.', 'wm.done': '{name} downloaded.' });
async function loadWebMods() {
  const box = $('#wm-list'); if (!box) return;
  let list, have;
  try { [list, have] = await Promise.all([invoke('webmods_list'), invoke('webmods_installed')]); }
  catch (err) { box.textContent = String(err); return; }
  const tags = Object.fromEntries(have.map((h) => [h.id, h.tag]));
  $('#wm-updated').textContent = [list.offline ? t('wm.offline') : '', list.updated ? t('wm.updated').replace('{when}', new Date(list.updated).toLocaleString()) : ''].filter(Boolean).join(' · ');
  box.replaceChildren();
  if (!list.mods.length) { box.textContent = t('wm.empty'); return; }
  for (const m of [...list.mods].sort((a, b) => b.likes - a.likes)) {
    const row = document.createElement('div'); row.className = 'item';
    const title = document.createElement('b'); title.textContent = m.name;
    const meta = document.createElement('span'); meta.className = 'muted small'; meta.textContent = ` ${m.category} · ♥ ${m.likes} · ${m.repo}`;
    const desc = document.createElement('p'); desc.className = 'small'; desc.textContent = m.description;
    const works = document.createElement('p'); works.className = 'muted small'; works.textContent = (m.works.length ? t('wm.works').replace('{list}', m.works.join(', ')) : '') + (tags[m.id] ? ' · ' + t('wm.installed').replace('{tag}', tags[m.id]) : '');
    const btns = document.createElement('div'); btns.className = 'row-buttons';
    const mk = (label, fn, cls = 'ghost') => { const b = document.createElement('button'); b.className = cls; b.textContent = label; b.onclick = fn; btns.append(b); return b; };
    mk(tags[m.id] ? t('wm.update') : t('wm.download'), async (ev) => {
      const b = ev.currentTarget; b.disabled = true;
      try { await invoke('webmods_install', { id: m.id }); toast(t('wm.done').replace('{name}', m.name), 'ok'); } catch (err) { toast(String(err), 'err'); }
      loadWebMods();
    });
    if (tags[m.id]) { mk(t('wm.open'), () => invoke('webmods_open', { id: m.id }).catch((err) => toast(String(err), 'err'))); mk(t('wm.remove'), async () => { try { await invoke('webmods_remove', { id: m.id }); } catch (err) { toast(String(err), 'err'); } loadWebMods(); }); }
    mk(t('wm.source'), () => invoke('open_link', { which: 'repo:' + m.repo }).catch(() => {}));
    row.append(title, meta, desc, works, btns); box.append(row);
  }
}
$('#wm-refresh') && ($('#wm-refresh').onclick = loadWebMods);
for (const id of ['bogdy']) {
  $(`#mods-install-${id}`).onclick = async () => {
    const b = $(`#mods-install-${id}`); b.disabled = true; $(`#mods-${id}`).textContent = t('mods.working');
    try {
      const s = await invoke('mods_install', { id }); renderMods(s);
      toast(t('mods.done').replace('{name}', (s.menus.find((m) => m.id === id) || {}).name || id), 'ok');
    } catch (e) { toast(String(e), 'err'); loadMods(); }
    b.disabled = false;
  };
  $(`#mods-uninstall-${id}`).onclick = async () => {
    try { renderMods(await invoke('mods_uninstall', { id })); } catch (e) { toast(String(e), 'err'); }
  };
  $(`#mods-lic-${id}`).onclick = async () => {
    try { await invoke('mods_licences', { id }); } catch (e) { toast(String(e), 'err'); }
  };
}
for (const r of document.querySelectorAll('input[name="mods-choice"]')) {
  r.onchange = async () => {
    try { renderMods(await invoke('mods_choose', { choice: r.value })); }
    catch (e) { toast(String(e), 'err'); loadMods(); }
  };
}
// After a download: the new version's pipelines made in the background (Play stops it).
Object.assign(STRINGS.es, { 'bg.translating': 'Shaders de {tag} en segundo plano: {done} de {total}', 'bg.making': 'Pipelines de {tag} en segundo plano: {done} de {total}', 'bg.done': 'Pipelines de la nueva versión preparados.' });
Object.assign(STRINGS.en, { 'bg.translating': 'Shaders for {tag} in the background: {done} of {total}', 'bg.making': 'Pipelines for {tag} in the background: {done} of {total}', 'bg.done': "The new version's pipelines are ready." });
let backgroundPrep = false;
T.event.listen('bg-prepare-progress', ({ payload }) => {
  if (preparing) return;
  backgroundPrep = true;
  $('#prep-tail').hidden = true;
  $('#prep-cancel').hidden = false;
  $('#prep-skip').hidden = true;
  preparationProgress(payload);
});
T.event.listen('bg-prepare-end', ({ payload: why }) => {
  if (!backgroundPrep) return;
  backgroundPrep = false;
  if (preparing) return;
  $('#prep').hidden = true;
  if (why !== 'cancelled') toast(why || t('bg.done'), why ? 'err' : 'ok');
});

// Launcher 1.1.0: Storage. Where the game keeps its caches, saved games and F10 settings, how much
// each takes (measured in the background) and the safe things to do with them.
Object.assign(STRINGS.es, {
  'nav.storage': 'Almacenamiento', 'st.title': 'Almacenamiento', 'st.measure': 'Medir otra vez',
  'st.note': 'Todo está en tu PC, en %LOCALAPPDATA%\\VIctoryBogdy. Los tamaños se miden en segundo plano.',
  'st.move': 'Cambiar carpeta de caché…',
  'st.usual': 'Usar la carpeta de siempre',
  'st.purge': 'Borrar todos los shaders y pipelines',
  'st.driver': 'Borrar también la caché de la gráfica (AMD / DirectX): la usan todos tus juegos',
  'st.moved': 'Carpeta de caché guardada. La anterior se queda donde estaba; el siguiente arranque vuelve a preparar (cerca de una hora o más).',
  'st.askpurge': '¿Borrar TODOS los shaders y pipelines? El siguiente arranque tiene que prepararlos otra vez (cerca de una hora o más). Partidas y ajustes no se tocan.',
  'st.purged': 'Borrado: {size} liberados',
  'st.caches': 'Caché del juego',
  'st.cachenote': 'Shaders traducidos, pipelines y texturas descomprimidas. Borrarla libera espacio o arregla una caché dañada; tus partidas y ajustes no se tocan. El siguiente arranque vuelve a preparar los shaders y tarda bastante más (una sola vez).',
  'st.c.engine': 'Shaders, pipelines y texturas (V1 y beta23 en adelante)', 'st.c.preload': 'Shaders y pipelines de las betas anteriores a la beta23', 'st.c.old': 'Caché de las primeras betas',
  'st.saves': 'Partidas guardadas',
  'st.savesnote': 'Las partidas (saves) y el almacenamiento local del juego (storage). El launcher nunca las borra: al restaurar, primero hace una copia de las actuales y las aparta.',
  'st.settings': 'Archivo de ajustes (menú F10)',
  'st.backupdir': 'Carpeta de copias de seguridad', 'st.default': 'Predeterminada',
  'st.open': 'Abrir carpeta', 'st.delete': 'Borrar', 'st.backup': 'Hacer copia ahora', 'st.restore': 'Restaurar copia…', 'st.openbackups': 'Abrir copias',
  'st.measuring': 'midiendo…', 'st.missing': 'no existe (todavía)', 'st.files': '{n} archivos', 'st.modified': 'última modificación: {when}',
  'st.askDelete': '¿Borrar «{what}» ({size})?\n\nEl juego tiene que estar cerrado. Tus partidas y ajustes no se tocan. El siguiente arranque volverá a preparar los shaders y tardará bastante más (una sola vez).',
  'st.deleted': 'Caché borrada: {size} liberados. El siguiente arranque prepara los shaders otra vez.',
  'st.backedup': 'Copia guardada: {path}',
  'st.askRestore': '¿Restaurar las partidas de «{file}»?\n\nEl juego tiene que estar cerrado. Antes se hace una copia de tus partidas actuales en la carpeta de copias, y se apartan (no se borran).',
  'st.restored': 'Partidas restauradas. Copia de las anteriores: {path}', 'st.restoredNone': 'Partidas restauradas.',
  'st.pickzip': 'Elige una copia de partidas (.zip)',
  'pre.cpu3': 'Esta versión está compilada para x86-64-v3 (AVX2, BMI2, FMA: Ryzen e Intel desde Haswell) y tu procesador no tiene todas esas instrucciones: lo normal es que se cierre al arrancar. ¿Continuar de todos modos?',
});
Object.assign(STRINGS.en, {
  'nav.storage': 'Storage', 'st.title': 'Storage', 'st.measure': 'Measure again',
  'st.note': 'Everything is on your PC, in %LOCALAPPDATA%\\VIctoryBogdy. Sizes are measured in the background.',
  'st.move': 'Change cache folder…',
  'st.usual': 'Use the usual folder',
  'st.purge': 'Delete all shaders and pipelines',
  'st.driver': 'Also delete the graphics driver cache (AMD / DirectX): every game uses it',
  'st.moved': 'Cache folder saved. The old one stays where it was; the next start prepares again (about an hour or more).',
  'st.askpurge': 'Delete ALL shaders and pipelines? The next start has to prepare them again (about an hour or more). Saves and settings are not touched.',
  'st.purged': 'Deleted: {size} freed',
  'st.caches': 'Game cache',
  'st.cachenote': 'Translated shaders, pipelines and decoded textures. Deleting it frees space or fixes a damaged cache; your saved games and settings are not touched. The next start prepares the shaders again and takes much longer (once).',
  'st.c.engine': 'Shaders, pipelines and textures (V1 and beta23 on)', 'st.c.preload': 'Shaders and pipelines of the betas before beta23', 'st.c.old': 'Cache of the first betas',
  'st.saves': 'Saved games',
  'st.savesnote': "The saves and the game's local storage. The launcher never deletes them: a restore first backs up the current ones and moves them aside.",
  'st.settings': 'Settings file (F10 menu)',
  'st.backupdir': 'Backup folder', 'st.default': 'Default',
  'st.open': 'Open folder', 'st.delete': 'Delete', 'st.backup': 'Back up now', 'st.restore': 'Restore from backup…', 'st.openbackups': 'Open backups',
  'st.measuring': 'measuring…', 'st.missing': 'not there (yet)', 'st.files': '{n} files', 'st.modified': 'last modified: {when}',
  'st.askDelete': 'Delete "{what}" ({size})?\n\nThe game must be closed. Your saved games and settings are not touched. The next start prepares the shaders again and takes much longer (once).',
  'st.deleted': 'Cache deleted: {size} freed. The next start prepares the shaders again.',
  'st.backedup': 'Backup saved: {path}',
  'st.askRestore': 'Restore the saved games from "{file}"?\n\nThe game must be closed. Your current saved games are backed up to the backup folder first and moved aside (not deleted).',
  'st.restored': 'Saved games restored. Backup of the previous ones: {path}', 'st.restoredNone': 'Saved games restored.',
  'st.pickzip': 'Choose a saved games backup (.zip)',
  'pre.cpu3': 'This version is built for x86-64-v3 (AVX2, BMI2, FMA: Ryzen and Intel from Haswell on) and your processor lacks some of those instructions: it will most likely close at start. Continue anyway?',
});
ERRORS_ES.push(
  ['a shader preparation is running: wait for it or cancel it first', 'hay una preparación de shaders en marcha: espera a que acabe o cancélala'],
  ['that cache is a link to another folder: delete it by hand', 'esa caché es un enlace a otra carpeta: bórrala a mano'],
  ['could not delete everything (a file may be in use)', 'no se pudo borrar todo (algún archivo está en uso)'],
  ['that file is not a backup of saved games made by the launcher (no saves folder inside)', 'ese archivo no es una copia de partidas del launcher (no tiene carpeta saves)'],
  ['that backup holds no saved game of this game', 'esa copia no tiene partidas de este juego'],
  ['the backup could not be written', 'no se pudo escribir la copia'],
  ['cannot make the backup folder', 'no se puede crear la carpeta de copias'],
  ['could not move the current saves aside', 'no se pudieron apartar las partidas actuales'],
  ['could not put the backup\'s saves in place', 'no se pudo poner en su sitio la copia'],
);
var storageState = null; var storageMeasuring = false;
const backupDir = () => { try { return localStorage.getItem('backupDir') || ''; } catch { return ''; } };
const size = (b) => (b == null ? '' : b >= 1073741824 ? `${(b / 1073741824).toFixed(2)} GB` : b >= 1048576 ? `${(b / 1048576).toFixed(1)} MB` : `${Math.ceil(b / 1024)} KB`);

async function loadStorage() {
  try { storageState = await invoke('storage_state', { measure: false, backups: backupDir() || null }); } catch (e) { toast(errText(e), 'err'); }
  storageMeasuring = true; renderStorage();
  try { storageState = await invoke('storage_state', { measure: true, backups: backupDir() || null }); } catch (e) { toast(errText(e), 'err'); }
  finally { storageMeasuring = false; }
  renderStorage();
}

function storageFacts(p, extra) {
  if (!p.exists) return t('st.missing');
  if (p.bytes == null) return storageMeasuring ? t('st.measuring') : '';
  const bits = [size(p.bytes)];
  if (p.files != null && p.files !== 1) bits.push(fill(t('st.files'), { n: Number(p.files).toLocaleString(lang) }));
  if (p.modified) bits.push(fill(t('st.modified'), { when: when(p.modified) }));
  if (extra) bits.push(extra);
  return bits.join(' · ');
}

function storageRow(title, p, buttons, extra) {
  const row = el('div', 'saverow st-row'); const left = el('div', 'st-left');
  left.append(el('div', '', title), el('div', 'st-path', p.path), el('div', 'muted small', storageFacts(p, extra)));
  const actions = el('div', 'row-buttons');
  for (const [key, run, off] of buttons) { const b = el('button', 'ghost', t(key)); b.onclick = run; b.disabled = !!off; actions.append(b); }
  row.append(left, actions);
  return row;
}

function renderStorage() {
  const box = $('#st-caches'); if (!box || !storageState) return;
  box.replaceChildren();
  for (const c of storageState.caches) {
    const parts = (c.parts || []).filter(([, b]) => b > 0).slice(0, 5).map(([n, b]) => `${n} ${size(b)}`).join(', ');
    // The older caches are shown only when they are there.
    if (!c.exists && c.id !== 'engine') continue;
    box.append(storageRow(t(`st.c.${c.id}`), c, [['st.open', () => openFolder(`cache-${c.id}`)], ['st.delete', () => deleteCache(c), !c.exists]], parts));
  }
  box.append(cacheTools());
  const s = $('#st-saves'); s.replaceChildren();
  s.append(storageRow(t('st.saves'), storageState.saves, [['st.open', () => openFolder('saves')], ['st.backup', backupNow, !storageState.saves.exists], ['st.restore', restoreBackup], ['st.openbackups', openBackups]]));
  $('#st-backup-dir').value = backupDir() || storageState.backups;
  const f = $('#st-settings'); f.replaceChildren();
  f.append(storageRow('settings.ini', storageState.settings, [['st.open', () => openFolder('settings')]]));
}

// Move the engine's cache, or delete every shader and pipeline cache.
function cacheTools() {
  const box = el('div', 'st-left');
  const buttons = el('div', 'row-buttons');
  const driver = el('input'); driver.type = 'checkbox';
  const label = el('label', 'muted small'); label.append(driver, ' ' + t('st.driver'));
  for (const [key, run] of [['st.move', moveCache], ['st.usual', () => setCacheDir(null)], ['st.purge', () => purgeCaches(driver.checked)]]) {
    const b = el('button', 'ghost', t(key)); b.onclick = run; buttons.append(b);
  }
  box.append(buttons, label);
  return box;
}

async function moveCache() {
  const dir = await T.dialog.open({ directory: true, title: t('st.move') });
  if (dir) await setCacheDir(dir);
}

async function setCacheDir(folder) {
  try { await invoke('storage_set_cache_dir', { folder }); toast(t('st.moved')); } catch (e) { toast(errText(e), 'err'); }
  loadStorage(); loadCache(); loadPreplay();
}

async function purgeCaches(driver) {
  if (!(await ask(t('st.askpurge')))) return;
  try { const freed = await invoke('storage_purge', { driver }); toast(fill(t('st.purged'), { size: size(freed) })); } catch (e) { toast(errText(e), 'err'); }
  loadStorage(); loadCache(); loadPreplay();
}

async function openFolder(which) {
  try { await invoke('open_folder', { which }); } catch (e) { toast(errText(e), 'err'); }
}
async function openBackups() {
  try { await invoke('open_folder', { which: 'backups', path: backupDir() || null }); } catch (e) { toast(errText(e), 'err'); }
}

async function deleteCache(c) {
  if (!await ask(fill(t('st.askDelete'), { what: t(`st.c.${c.id}`), size: c.bytes == null ? '?' : size(c.bytes) }))) return;
  try {
    const freed = await invoke('storage_delete_cache', { id: c.id });
    toast(fill(t('st.deleted'), { size: size(freed) }), 'ok');
    refreshState();
  } catch (e) { toast(errText(e), 'err'); }
  loadStorage();
}

async function backupNow() {
  try { const path = await invoke('storage_backup', { folder: backupDir() || null }); toast(fill(t('st.backedup'), { path }), 'ok'); }
  catch (e) { toast(errText(e), 'err'); }
}

async function restoreBackup() {
  const path = await T.dialog.open({ title: t('st.pickzip'), defaultPath: backupDir() || storageState?.backups || undefined, filters: [{ name: 'ZIP', extensions: ['zip'] }] });
  if (!path) return;
  if (!await ask(fill(t('st.askRestore'), { file: String(path).split(/[\\/]/).pop() }))) return;
  try {
    const auto = await invoke('storage_restore', { path, folder: backupDir() || null });
    toast(auto ? fill(t('st.restored'), { path: auto }) : t('st.restoredNone'), 'ok');
    saves = null;
  } catch (e) { toast(errText(e), 'err'); }
  loadStorage();
}

$('#st-measure').onclick = loadStorage;
$('#st-backup-pick').onclick = async () => {
  const dir = await T.dialog.open({ directory: true, title: t('st.backupdir') });
  if (!dir) return;
  try { localStorage.setItem('backupDir', String(dir)); } catch {}
  renderStorage();
};
$('#st-backup-default').onclick = () => { try { localStorage.removeItem('backupDir'); } catch {} renderStorage(); };

// Launcher 2.1.0: AMD only. A card that is not AMD gets a warning and nothing else: no other path, no other panel.
Object.assign(STRINGS.es, {
  'gpu.warn': 'VIctory Bogdy solo es compatible con tarjetas gráficas AMD.',
  'dc.sub': 'Únete a la comunidad',
});
Object.assign(STRINGS.en, {
  'gpu.warn': 'VIctory Bogdy is only compatible with AMD graphics cards.',
  'dc.sub': 'Join the community',
});

function renderGpu() {
  if (!state) return;
  const g = state.gpu || {};
  // The core says what it found: "AMD" or nothing. No AMD card: the AMD-only notice.
  $('#gpu-warn-wrap').hidden = !(g.supported && !g.detected);
  $('#gpu-warn').textContent = t('gpu.warn');
}


// V2.2 on: the card memory (VRAM) and RAM choices; the facts of the chosen card come from the launcher.
let memAdvice = null;
let memAsked = false;
let memTag = null;
async function loadMemoryAdvice() {
  memAsked = true;
  try { memAdvice = await invoke('memory_advice'); } catch { memAdvice = null; }
  if (memAdvice) renderMemory();
}
function isV22(tag) {
  const m = /^v?(\d+)\.(\d+)\.(\d+)/.exec(tag || '');
  if (!m) return false;
  const [maj, min] = [Number(m[1]), Number(m[2])];
  return maj > 2 || (maj === 2 && min >= 2);
}
// V2.2 on: the engine ignores the start picture (V2.3 takes it again), and the VICTORY_MENU_* picture
// settings (its own F10 menu decides), so they are hidden instead of looking like they work.
function hideDeadV22Settings() {
  const v22 = isV22(state?.config?.selected);
  const picture = $('#play-picture')?.closest('.field');
  if (picture) picture.hidden = v22 && !state?.picture_modes;
  // Only the VICTORY_MENU_* picture fields are dead: the rest of the 'Imagen' panel (FSR version, filtering,
  // interior light, full screen, room for textures, memory and ray tracing) still reaches the engine.
  for (const key of ['VICTORY_MENU_FSR_QUALITY', 'VICTORY_MENU_FRAMEGEN']) {
    const field = document.querySelector(`select[data-key="${key}"]`)?.closest('.field');
    if (field) field.hidden = v22;
  }
  // V2.2 sends the 1/1.5 render scale for quality, not native: the option says so.
  const q = document.querySelector('#play-quality option[value="quality"]');
  if (q) { q.dataset.i18n = v22 ? 'q.native22' : 'q.native'; q.textContent = t(q.dataset.i18n); }
}
// Which stretch of card memory the start script's plan used (information only: the script decides).
async function showVramTier() {
  const el = $('#mem-tier'); if (!el) return;
  let v = null;
  try { v = await invoke('vram_tier_info'); } catch { /* nothing to say */ }
  if (!v || v.tier === 'na') { el.hidden = true; return; }
  const gib = (v.vram_mb / 1024).toFixed(1);
  const text = v.saving_off ? t('mem.tier.off') : !v.plan_in_script ? t('mem.tier.noplan') : t('mem.tier.' + v.tier).replace('{gib}', gib);
  el.textContent = `${text} ${t('mem.tier.info')}`; el.hidden = false;
}
function renderMemory() {
  hideDeadV22Settings();
  const panel = $('#mem-panel'); if (!panel) return;
  panel.hidden = !isV22(state?.config?.selected);
  if (panel.hidden) return;
  if (memTag !== state.config.selected) { memTag = state.config.selected; memAdvice = null; memAsked = false; }
  if (!memAdvice) { if (!memAsked) loadMemoryAdvice(); return; }
  // Only what this version's start hands on to the engine is shown.
  const r = memAdvice.reach || {};
  for (const [id, on] of [['#mem-vram', r.card_budget && memAdvice.vram_mb > 0], ['#mem-kept', r.kept_mips], ['#mem-stream', r.stream_budget], ['#mem-inflate', r.inflate_cache]]) $(id).closest('.field').hidden = !on;
  $('#mem-vram-auto').closest('.switch').hidden = !(r.card_budget && memAdvice.vram_mb > 0);
  const c = state.config, auto = !c.vram_manual;
  const pct = auto ? memAdvice.auto_pct : Math.min(Math.max(c.texture_room, memAdvice.min_pct), memAdvice.max_pct);
  $('#mem-card').textContent = (memAdvice.vram_mb ? t('mem.card').replace('{mb}', memAdvice.vram_mb) : t('mem.cardunknown')).replace('{pct}', memAdvice.auto_pct);
  showVramTier();
  $('#mem-vram-auto').checked = auto;
  $('#mem-vram').disabled = auto; $('#mem-vram').value = pct; $('#mem-vram-v').textContent = `${pct} %`;
  $('#mem-vram-warn').hidden = pct <= memAdvice.safe_pct;
  $('#mem-kept').value = c.kept_mips_mb ?? 0; $('#mem-stream').value = c.stream_budget_mb ?? 0; $('#mem-inflate').value = c.inflate_cache_mb ?? 0;
}
// Launcher 1.8.0: engine updates from the catalog, install folder, memory stretch, menu updates.
Object.assign(STRINGS.es, {
  engUpd: 'Hay un motor nuevo: ', 'engUpd.btn': 'Actualizar', 'engUpd.keep': 'Tus ajustes de F10 y la caché de shaders se conservan, y la versión actual queda instalada para volver atrás (botón «Jugar la anterior»).',
  'engUpd.reprep': 'Esta versión cambia el traductor de shaders: su primer arranque los vuelve a preparar (unos minutos, solo la primera vez; después arranca como siempre).', 'engUpd.launcher': 'Esta versión necesita un launcher más nuevo: actualiza el launcher primero.',
  'ch.beta': 'beta', 'ch.test': 'prueba', 'ch.candidate': 'candidata',
  'install.label': 'Carpeta de instalación de las versiones (puede ser otro disco)', 'install.default': 'Por defecto',
  'install.note': 'Solo para versiones nuevas: las ya instaladas siguen donde están. La caché de shaders y tus partidas no se mueven.', 'install.saved': 'Carpeta de instalación guardada',
  'mem.tier.low': 'Modo VRAM baja: tu tarjeta tiene {gib} GiB (8 GiB o menos). El script no retiene variantes ni pipelines opcionales y deja al motor los niveles de textura.',
  'mem.tier.mid': 'Tramo medio de VRAM: {gib} GiB (entre 8 y 15). Textura retenida de 1024 MB; las variantes quad solo con 32 GB de RAM y 12 GiB o más.',
  'mem.tier.high': 'Tramo de VRAM alta: {gib} GiB (15 GiB o más). Valores de V2.4.', 'mem.tier.unknown': 'No se pudo leer la VRAM de la tarjeta: el script usa los valores de V2.4.',
  'mem.tier.off': 'VICTORY_VRAM_SAVING=0: el ahorro por VRAM está apagado (valores de V2.4).', 'mem.tier.noplan': 'La versión elegida no tiene tramos de VRAM.', 'mem.tier.info': 'Solo informativo: lo decide el script del motor.',
  'web.moved': 'Desde el launcher 2.0.0, las versiones, los componentes y las actualizaciones del launcher se descargan de git.victorybogdy.com, la web del proyecto. Tus versiones instaladas y tus ajustes no cambian.',
  menuUpd: 'Hay un Bogdy Menu nuevo: ', 'menuUpd.btn': 'Actualizar menú', 'menuUpd.done': 'Bogdy Menu actualizado',
});
Object.assign(STRINGS.en, {
  engUpd: 'A new engine is available: ', 'engUpd.btn': 'Update', 'engUpd.keep': 'Your F10 settings and the shader cache are kept, and the current version stays installed to go back ("Play the previous one" button).',
  'engUpd.reprep': 'This version changes the shader translator: its first start prepares the shaders again (a few minutes, first time only; after that it starts as usual).', 'engUpd.launcher': 'This version needs a newer launcher: update the launcher first.',
  'ch.beta': 'beta', 'ch.test': 'test', 'ch.candidate': 'candidate',
  'install.label': 'Folder the versions are installed in (can be another disk)', 'install.default': 'Default',
  'install.note': 'New versions only: the ones already installed stay where they are. The shader cache and your saves do not move.', 'install.saved': 'Install folder saved',
  'mem.tier.low': 'Low VRAM mode: your card has {gib} GiB (8 GiB or less). The script keeps no optional variants or pipelines and leaves the texture levels to the engine.',
  'mem.tier.mid': 'Middle VRAM stretch: {gib} GiB (between 8 and 15). 1024 MB of kept textures; quad variants only with 32 GB of RAM and 12 GiB or more.',
  'mem.tier.high': 'High VRAM stretch: {gib} GiB (15 GiB or more). V2.4 values.', 'mem.tier.unknown': 'The card memory could not be read: the script uses the V2.4 values.',
  'mem.tier.off': 'VICTORY_VRAM_SAVING=0: the VRAM saving is off (V2.4 values).', 'mem.tier.noplan': 'The chosen version has no VRAM stretches.', 'mem.tier.info': 'Information only: the engine script decides.',
  'web.moved': 'Since launcher 2.0.0, versions, components and launcher updates are downloaded from git.victorybogdy.com, the project web. Your installed versions and settings are unchanged.',
  menuUpd: 'A newer Bogdy Menu is available: ', 'menuUpd.btn': 'Update menu', 'menuUpd.done': 'Bogdy Menu updated',
});

// Launcher 2.1.0: new look. Strings, "Animaciones y efectos", the Christmas dress, and the summary of a game
// that ran while the launcher was closed (it closes itself when the game opens).
Object.assign(STRINGS.es, {
  'hero.tagline': 'Port experimental para PC, optimizado para GPUs AMD.',
  'xmas.ribbon': '¡Feliz Navidad y próspero Año Nuevo!', 'xmas.splash': '¡Feliz Navidad!',
  'kofi.title': 'Invítame a un café', 'kofi.sub': 'Apoya el proyecto en Ko-fi', 'nav.donate': 'Donaciones',
  'g.look': 'Apariencia y arranque',
  's.closeplay': 'Cerrar el launcher al entrar al juego',
  's.closeplaynote': 'Así no gasta nada mientras juegas. Al volver a abrirlo verás el resumen de FPS de la partida. Si el juego falla al arrancar, el launcher se queda abierto y te dice por qué.',
  's.fx': 'Animaciones y efectos',
  's.fxnote': 'Brillos, luces y nieve. Se detienen solos cuando la ventana está oculta o sin foco; apágalos si quieres el mínimo consumo.',
  's.xmas': 'Decoración navideña', 's.xmasnote': 'Se activa sola del 1 de diciembre al 6 de enero.',
});
Object.assign(STRINGS.en, {
  'hero.tagline': 'Experimental PC port, optimised for AMD GPUs.',
  'xmas.ribbon': 'Merry Christmas and a Happy New Year!', 'xmas.splash': 'Merry Christmas!',
  'kofi.title': 'Buy me a coffee', 'kofi.sub': 'Support the project on Ko-fi', 'nav.donate': 'Donations',
  'g.look': 'Look and start',
  's.closeplay': 'Close the launcher when the game opens',
  's.closeplaynote': 'So it uses nothing while you play. When you open it again you will see the game\'s FPS summary. If the game fails to start, the launcher stays open and says why.',
  's.fx': 'Animations and effects',
  's.fxnote': 'Glows, lights and snow. They stop by themselves when the window is hidden or unfocused; turn them off for the lowest use.',
  's.xmas': 'Christmas dress', 's.xmasnote': 'Turns on by itself from 1 December to 6 January.',
});

const fxGet = (k) => { try { return localStorage.getItem(k); } catch { return null; } };
const fxSet = (k, v) => { try { localStorage.setItem(k, v); } catch { /* private mode: it just does not stick */ } };
const xmasSeason = () => { const d = new Date(); return d.getMonth() === 11 || (d.getMonth() === 0 && d.getDate() <= 6); };
function applyFx() {
  const root = document.documentElement;
  const motion = fxGet('fx.motion') !== 'off';
  const pref = fxGet('fx.xmas');
  const xmas = pref ? pref === 'on' : xmasSeason();
  root.classList.toggle('calm', !motion); root.classList.toggle('xmas', xmas);
  $('#fx-motion').checked = motion; $('#fx-xmas').checked = xmas;
}
applyFx();

// The launcher closes when the game opens (Settings, on by default). The summary of that game is waiting on disk.
invoke('pending_session').then((session) => {
  if (!session) return;
  lastSession = session; showLastRun(session); loadPerf(); refreshState();
}).catch(() => { /* an older launcher core has no such command: nothing was pending */ });
