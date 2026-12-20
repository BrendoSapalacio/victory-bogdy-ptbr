<p align="center"><img src="docs/logo.png" alt="VIctory Bogdy" width="136" height="136"></p>

# VIctory Bogdy · V2.5.0

## [Descargar Launcher 1.8.0 para Windows x64](https://git.victorybogdy.com/victory-bogdy/victory-bogdy/releases/download/launcher-v1.8.0/VIctory-Bogdy-Launcher.exe)

El launcher descarga, une y verifica V2.5.0 automáticamente (catálogo de motores, actualizaciones con un clic y vuelta a la versión anterior). Solo necesitas el archivo `VIctory-Bogdy-Launcher.exe`.

**Dónde está cada cosa.** Esta web, [git.victorybogdy.com/victory-bogdy/victory-bogdy](https://git.victorybogdy.com/victory-bogdy/victory-bogdy), es la del proyecto: código fuente, incidencias, pull requests y releases. El launcher de arriba es una copia del release de [GTAHub](https://git.gtahub.st/ByBogdy/victory-bogdy), con los mismos bytes (SHA-256 `df0beb8cd16ccb727a5e789f616c8058776d386c54b7e1da0186a860d1f55269`). GTAHub es el repositorio histórico: el launcher 1.8.0 sigue descargando de allí el motor, PowerShell portátil y los archivos de NVIDIA, así que esas descargas siguen disponibles en GTAHub, y el informe guiado de problemas del launcher abre una incidencia en GTAHub (también puedes informar aquí).

[English](README.md) · [Discord](https://discord.gg/Q2qbVBvW9c) · [Ko-fi](https://ko-fi.com/bybogdy) · [Soporte](https://git.victorybogdy.com/victory-bogdy/victory-bogdy/issues) · [Notas de versión](docs/releases/v2.5.0.es.md)

### Cómo empezar

1. Guarda el launcher en una carpeta de tu usuario y ábrelo.
2. En **Versiones**, elige **V2.5.0** y pulsa **Instalar**. El launcher comprueba el SHA-256 antes de extraer los archivos.
3. Selecciona la carpeta de tu copia autorizada del juego, donde está `game_scarlett_master.exe`.
4. Pulsa **Jugar** y espera a que termine la primera preparación. Con V2.5.0 tarda unos minutos (en un PC nuevo puede superar la hora).

### Requisitos y compatibilidad

Windows x64 y una CPU con AVX2, BMI2 y FMA. Probado con AMD Radeon (V2.5 sin probar en tarjetas de 8 GB, NVIDIA ni Intel). No se incluyen archivos del juego. Haz una copia de tus partidas antes de actualizar.

[Guía rápida](docs/QUICK_START.es.md) · [Instalación manual](docs/INSTALLATION.es.md) · [Solución de problemas](docs/TROUBLESHOOTING.es.md)

### Comunidad

Únete a [Discord](https://discord.gg/Q2qbVBvW9c) para compartir resultados o [apoya el proyecto en Ko-fi](https://ko-fi.com/bybogdy). Si encuentras un error, [abre una incidencia](https://git.victorybogdy.com/victory-bogdy/victory-bogdy/issues/new) con la versión, GPU, controlador y mensaje de error. Omite datos personales, partidas y archivos del juego.

---

[Launcher](launcher/) · [V2.5.0](https://git.victorybogdy.com/victory-bogdy/victory-bogdy/src/tag/v2.5.0) · [GPL-3.0](LICENSE) · [Credits](docs/PROVENANCE.md)

El launcher descarga desde GTAHub PowerShell 7 portátil si falta. V2.5.0 ahorra VRAM automáticamente en tarjetas AMD de 8 GiB o menos (aún sin probar en una tarjeta de 8 GB real). Las mediciones son indicativas, no prueba: [notas de versión](docs/releases/v2.5.0.es.md). V2.5.0 incluye Intel XeSS, XeSS‑FG, XeLL, AMD FSR, SDL3 y Direct3D 12. Antes de preparar o jugar, comprueba las ocho DLL por SHA-256. Si falta alguna o está dañada, la recupera del ZIP verificado o vuelve a descargarlo si hace falta. Para Visual C++ x64 puede aparecer una solicitud de permisos de Windows.

**Launcher 2.1.0 (sin publicar, compilación sin firmar).** El launcher es solo para AMD: se elimina todo el código de NVIDIA (selector, panel, descarga de DLSS/Streamline, perfil del driver de NVIDIA, opciones de generación de fotogramas, desbloqueador y las filas de NVIDIA de la lista del menú F10). VIctory Bogdy solo es compatible con tarjetas gráficas AMD. Tiene además un aspecto nuevo de lujo oscuro con acento rojo AMD, decoración navideña (del 1 de diciembre al 6 de enero), un botón rojo **Invítame a un café** (Ko-fi), los interruptores **Animaciones y efectos** y **Decoración navideña** en Ajustes, y **Cerrar el launcher al entrar al juego** (activado por defecto; el resumen de FPS de esa partida se muestra la próxima vez que abras el launcher, y si el juego falla al arrancar el launcher se queda abierto). Las actualizaciones del launcher y de las versiones funcionan igual que antes. Consulta las [notas del launcher 2.1.0](docs/launcher-2.1.0.md).

El launcher 2.0.0 y los anteriores conservan la ruta experimental de NVIDIA: al seleccionar NVIDIA descargan los archivos oficiales de NVIDIA (DLSS y Streamline 2.14.16, unos 58 MB) y comprueban cada uno por SHA-256; sin conexión, el juego usa FSR.
