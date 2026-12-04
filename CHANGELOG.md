# Cambios

Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/).

## [0.6.4] - 2026-12-04

### Corregido
- **La temperatura del disco no aparecía en NVMe sin gestión de energía.** Se omitían los dispositivos cuyo `runtime_status` no fuera `active`, pero `unsupported` (sin suspensión) es seguro de leer. Ahora solo se omite lo que está `suspended` o `suspending`, para no despertar una GPU dormida.

### Añadido
- `rsi --report` incluye, por cada sensor de `hwmon`, su estado de energía y su temperatura, y por cada pantalla conectada si la consulta DRM funcionó y qué modo devolvió, frente al primer modo de sysfs.

## [0.6.3] - 2026-12-04

### Añadido
- La fila de la GPU muestra también la **frecuencia del núcleo** (`freq1_input` de `hwmon`, p. ej. `400MHz`) y el **consumo** (`power1_average`/`power1_input`) cuando el driver los expone. Sirve para ver la carga de vídeo, que `gpu_busy_percent` no refleja: ese porcentaje mide solo el motor gráfico y el decodificador de vídeo va aparte.

## [0.6.2] - 2026-12-04

### Añadido
- **Temperaturas en vivo** en el panel (se actualizan dos veces por segundo, con color según el calor): CPU junto a su medidor, y filas de GPU y disco cuando hay sensor. Se leen de `hwmon` buscando por nombre de chip, no por modelo: `k10temp`, `coretemp`, `zenpower` (CPU); `amdgpu`, `radeon`, `nouveau`, `xe`, `i915` (GPU); `nvme` y `drivetemp` (disco).
- **Uso de la GPU en vivo** para AMD (`gpu_busy_percent`).
- La fila `Temp` muestra ahora CPU, GPU y disco: `CPU 55 °C · GPU 48 °C · Disco 42 °C`.
- Una GPU dormida (portátiles híbridos) no se lee, para no despertarla y gastar batería.

### Limitaciones conocidas
- El driver propietario de NVIDIA no expone `hwmon`: su temperatura aún no se muestra (llegará consultando `nvidia-smi` cada pocos segundos).
- Los discos SATA y HDD solo tienen lectura si el kernel tiene cargado el módulo `drivetemp` (`sudo modprobe drivetemp`).
- Probado con AMD y NVMe; Intel y `nouveau` están implementados pero sin probar en hardware real.

## [0.6.1] - 2026-11-19

### Añadido
- **Frecuencia y resolución reales de la pantalla**, preguntando al kernel por DRM (conector → encoder → CRTC, solo lectura y sin sondear el conector). Antes salía la frecuencia preferida del monitor según el EDID, que no siempre es la que se está usando (un monitor a 75 Hz aparecía a 60 Hz). Si no se puede consultar (SSH, sin permisos), se usa el EDID como antes.
- **Nombre del monitor y tamaño en pulgadas** desde el EDID: `HDMI-A-1 (BPC-20WR): 1600x900 @ 75 Hz, 19"`.
- **Driver de la GPU** (`amdgpu`, `i915`, `nouveau`, `nvidia` con su versión) cuando hay una sola GPU, y forma parte de la huella de la caché (cambiar de driver ya la invalida).

## [0.6.0] - 2026-11-19

### Añadido
- **Versiones desde la base de paquetes**, sin ejecutar nada extra: dpkg y pacman se leen de disco y rpm se consulta solo por los nombres necesarios. COSMIC muestra su versión (`COSMIC 1.11.0 (Wayland)`) y el terminal también (`cosmic-term 1.11.0`). Se muestra la versión «upstream», sin epoch, revisión ni sufijos de compilación.
- **Terminal por procesos padre** cuando no hay variables de entorno reconocibles: COSMIC Terminal, Ptyxis, GNOME Terminal, GNOME Console, foot, Ghostty, Xfce, MATE, LXTerminal, Tilix, Terminator y más. Se ignoran las sesiones remotas (`sshd`) y se evitan los nombres truncados de `comm`.
- **`rsi --report`**: informe de detección para adjuntar a un issue (entorno, procesos padre, GPU, hwmon, versiones). No incluye usuario, nombre del equipo, IP ni números de serie.
- Pruebas nuevas para el análisis de dpkg, pacman y rpm, y para la búsqueda del terminal con un `/proc` simulado.

### Cambiado
- `rpm -qa` y `nix-store` tienen 8 s de plazo (antes 2 s) para no devolver un conteo vacío en discos lentos.
- Con `sudo` o como root no se usa la caché, para no dejar ficheros de root en el HOME del usuario.
- README más corto; el historial de versiones queda en este fichero.

## [0.5.4] - 2026-11-18

### Corregido
- **Procesos `rsi` que quedaban vivos al 100 % de un núcleo tras cerrar la terminal.** Con la terminal colgada (ventana cerrada, pestaña cerrada, sesión SSH caída), el bucle de lectura de teclado de crossterm (0.27 y también la última versión) lee 0 bytes una y otra vez sin volver nunca al código de `rsi`; por eso ni la señal SIGHUP ni las comprobaciones del bucle principal llegaban a ejecutarse. Al abrir y cerrar terminales varias veces se acumulaban procesos huérfanos.
  - El bucle principal ahora detecta la terminal colgada (`poll` sobre la terminal) y sale limpiamente.
  - Un hilo vigilante, independiente del bucle, termina el proceso en ~1 s si la terminal sigue colgada o si hay una señal sin atender, aunque el bucle esté atascado dentro de crossterm.
- Pruebas nuevas que abren un pty, lo cierran y comprueban que se detecta el cuelgue.

## [0.5.3] - 2026-11-17

### Añadido
- Paquete `.rpm` (`x86_64` y `aarch64`) en cada release, con su SHA256 y su attestation. Mismo contenido que el `.deb` y sin dependencias.
- `scripts/make-rpm.sh`, `scripts/test-rpm.sh` y `packaging/rustsysteminfo.spec`.
- `scripts/smoke-containers.sh`: instala los paquetes en contenedores (Ubuntu 22.04 y 24.04, Debian 12, Fedora y openSUSE Tumbleweed) y comprueba que `rsi` responde. El CI prueba el `.rpm` en cada push y todos los paquetes antes de publicar un release.

### Cambiado
- El instalador avisa también si hay un `.rpm` instalado (antes solo detectaba el `.deb`).

## [0.5.2] - 2026-11-17

### Añadido
- Paquete `.deb` (`amd64` y `arm64`) en cada release, con su SHA256 y su attestation de procedencia. Incluye el binario estático, la página de manual, el completado de bash, zsh y fish y la licencia, y no tiene dependencias.
- `scripts/make-deb.sh` y `scripts/test-deb.sh`; el CI y `check.sh` comprueban el paquete.
- El instalador avisa si ya hay un `.deb` de rsi instalado, y el `.deb` avisa si existe una copia en `/usr/local/bin`.
- README: instalación con `wget` y con `.deb`.

## [0.5.1] - 2026-11-17

### Añadido
- El instalador comprueba que `rsi` se ejecuta tras instalarlo (`rsi --version`), detecta si queda fuera del PATH o tapado por otro `rsi`, y da la línea exacta para bash, zsh o fish.
- El instalador usa `wget` cuando no hay `curl`, y explica qué paquete falta si no hay `tar` ni `sha256sum`.
- La desinstalación también borra la caché de `rsi`.

### Corregido
- `README.md` y `CHANGELOG.md` habían quedado truncados; se restauran.
- Ctrl+C durante la instalación interrumpe el instalador en lugar de continuar sin directorio temporal.
- Si `sudo` existe pero no se puede usar, el instalador cae a `~/.local/bin` en vez de fallar.
- Caché de paquetes obsoleta en NixOS y Gentoo.
- Si el modo interactivo no arranca, Ctrl+C conserva su comportamiento normal.

### Rendimiento
- La tabla de colores del logo se calcula una sola vez, y el monitor refresca solo el uso de CPU.

### Seguridad
- La caché usa un directorio `0700`, un fichero temporal único `0600` creado en exclusiva.

## [0.5.0] - 2026-11-17

### Añadido
- Caché en `~/.cache/rsi` para el conteo de paquetes y el nombre de la GPU,
  invalidada automáticamente al cambiar el sistema o al reiniciar.
- Opción `--no-cache` para recalcular todo ignorando la caché.
- Muestreo de CPU sin espera fija: reutiliza la muestra anterior si es reciente.

### Corregido
- **Procesos huérfanos que consumían un núcleo completo.** Si `rsi` perdía su
  terminal de forma brusca (cierre del emulador, caída de una sesión SSH, o un
  script que lo lanza y muere sin esperarlo), el proceso quedaba vivo sin
  terminal y entraba en un bucle que ocupaba entre el 60 % y el 90 % de un
  núcleo de forma permanente. Ahora detecta que la terminal desapareció, tanto
  por fallo del ioctl de tamaño como por fallo al escribir, y sale limpiando la
  pantalla. Además el bucle principal nunca espera menos de 1 ms por vuelta, de
  modo que ningún fallo puede degenerar en un giro a máxima velocidad.
- Los textos que no caben en el ancho de la terminal se recortan con `…` en
  lugar de cortarse a mitad de carácter.
- Ancho correcto en terminal para símbolos y emojis que se medían como una
  columna: `⌚ ⏰ ✅ ❌ 🟠 🩷 🀄`, banderas y caracteres invisibles.
- La paleta de colores ya no tiene un cuadro negro invisible sobre fondos
  oscuros: lleva un marco gris que delimita cada muestra.

### Rendimiento
- El arranque en caliente pasa de ~880 ms a ~30-50 ms gracias a la caché.
- El modo en vivo repinta solo las filas que cambian y emite menos códigos de
  color: de ~3,2 % de un núcleo y ~250 KiB/s a cerca del 1 % y menos de 80 KiB/s.

## [0.4.2]
### Corregido
- El instalador explica cómo ejecutar `rsi` cuando el destino no está en el PATH (caso típico de Ubuntu justo tras instalar).
### Cambiado
- La ola del logo es más lenta y suave.

## [0.4.1]
### Corregido
- Las líneas más anchas que la terminal ya no pierden los colores al recortarse.

## [0.4.0]
### Añadido
- Módulos nuevos: WM, resolución con frecuencia de refresco, versión del shell, temperatura de CPU y VRAM de la GPU. Núcleos/hilos siempre visibles.
- Fichero de configuración `~/.config/rsi/config` (`hide`, `logo`, `no_logo`, `animate`), con `--config`, `--no-config`, `--show` y `--gen-config`.
- Salida `--json`.
- Completado de comandos para bash, zsh y fish (`--completions`).
- Paleta de 256 colores y ancho real de caracteres (CJK, emojis y acentos combinados).
- Títulos de sección con línea decorativa.
- El instalador verifica la procedencia con `gh` cuando está instalado (`RSI_VERIFY_ATTESTATION`).

## [0.3.0]
### Añadido
- Opciones `-V/--version`, `--logo`, `--no-logo`, `--list-logos`, `--no-MÓDULO`, `--hide` y `--list-modules`.
- Módulo de IP local.
### Corregido
- El monitor ya no redibuja con cada evento del ratón, lo que disparaba el uso de CPU al girar la rueda.

## [0.2.5]
### Corregido
- Restos de líneas al cambiar entre layouts en el monitor en vivo.
- Bloque de código sin cerrar en el README.

[0.6.4]: https://github.com/Linuxero-dev/rustsysteminfo/compare/v0.6.3...v0.6.4
[0.6.3]: https://github.com/Linuxero-dev/rustsysteminfo/compare/v0.6.2...v0.6.3
[0.6.2]: https://github.com/Linuxero-dev/rustsysteminfo/compare/v0.6.1...v0.6.2
[0.6.1]: https://github.com/Linuxero-dev/rustsysteminfo/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/Linuxero-dev/rustsysteminfo/compare/v0.5.4...v0.6.0
[0.5.4]: https://github.com/Linuxero-dev/rustsysteminfo/compare/v0.5.3...v0.5.4
[0.5.3]: https://github.com/Linuxero-dev/rustsysteminfo/compare/v0.5.2...v0.5.3
[0.5.2]: https://github.com/Linuxero-dev/rustsysteminfo/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/Linuxero-dev/rustsysteminfo/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/Linuxero-dev/rustsysteminfo/compare/v0.4.2...v0.5.0
[0.4.2]: https://github.com/Linuxero-dev/rustsysteminfo/releases/tag/v0.4.2
