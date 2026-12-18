# 140 — Gafira Clip: guardar en Gafira desde el navegador

> **Estado:** in-progress — 2026-12-18 — Puente `gafira-bridge` (mensajería nativa, D-141) y extensión `apps/gafira-clip` implementados; pruebas `s140_*` en verde y prueba de ida y vuelta con el binario. Instaladores de Windows y macOS con el puente (S140-09) y ficha enviada a revisión en Chrome Web Store (ID `knaoofenkekcangpghiibihnadhbnhkp`). Pendiente: prueba en un navegador real, registro en Windows y macOS reales y aprobación de la tienda. Propuesta del titular.

## Objetivo

Que quien navega pueda guardar en Gafira, con un clic, las imágenes, SVG, PDF y modelos 3D que encuentra, y capturas de la pantalla, y verlos al momento en Biblioteca, sin descargar archivos a mano ni salir del navegador.

Nombre: **Gafira Clip**. ES: «Guarda en Gafira lo que encuentres online.» EN: «Save what you find online to Gafira.» Navegadores: Chrome, Edge y Brave (y Chromium).

## Alcance / no alcance

Alcance:

- **Puente** `apps/gafira-bridge`: host de mensajería nativa `com.gafira.clip` (D-141).
  - `ping` → `{ok, version, accepted, max_bytes}`.
  - `save` → valida, guarda en `<datos>/clips/<AAAA-MM>/`, escribe `<archivo>.clip.json` y lo anota en Biblioteca.
  - `--install [--extension-id <id>]...` y `--uninstall` para Chrome, Chromium, Edge y Brave del usuario.
- **Extensión** `apps/gafira-clip` (Manifest V3, JavaScript sin compilación, sin telemetría ni código remoto):
  - **Menú contextual:** «Guardar imagen en Gafira», «Guardar enlace en Gafira» (enlaces a archivos admitidos), «Capturar pantalla visible», «Capturar área seleccionada».
  - **Atajos:** Alt+Mayús+V (pantalla visible) y Alt+Mayús+A (área).
  - **Botón «Guardar» al pasar** sobre imágenes, SVG en línea, lienzos e imágenes de fondo, opcional: tamaño mínimo (120 px por defecto) y sitios bloqueados. El script solo se registra (`chrome.scripting.registerContentScripts`) cuando está activo.
  - **Qué guarda:** el candidato más grande de `srcset`/`<picture>`, imágenes de fondo CSS, `<svg>` en línea como `.svg`, `<canvas>`, URL `blob:` y `data:`.
  - **Conversión:** GIF (primer fotograma), BMP, ICO y otras imágenes que el navegador lee pasan a PNG con `OffscreenCanvas`; el vídeo recibe un aviso claro.
  - **Ventana emergente:** logotipo, estado de la conexión (con la instrucción `gafira-bridge --install` si falta), capturas, «Escanear imágenes de la página» con cuadrícula, selección múltiple y guardado en lote, lo guardado recientemente y Ajustes.
  - **Aviso en la página** (Shadow DOM): «Guardando…», «Guardado en Gafira» o el error con «Reintentar».
  - Teclado y ARIA, modo claro y oscuro (`prefers-color-scheme`), movimiento reducido; textos en español (predeterminado) e inglés con `chrome.i18n`.
  - `package.sh` → `apps/gafira-clip/dist/gafira-clip-v<versión>.zip` y publicación con etiquetas `extension-v*` (ver «Empaquetado»); README con instalación, puente, permisos, privacidad y publicación.
- **App:** Biblioteca se vuelve a leer cada 3 s mientras está abierta, también sin actividad, para que lo guardado aparezca solo.

No alcance (pendiente):

- Publicar la extensión en las tiendas de Chrome y Edge.
- Que el `.deb` y el AppImage registren el puente solos: hoy se ejecuta `--install` a mano (ver «Puente»).
- Firefox y Safari.
- Vídeo, GIF animado, TIFF y otros formatos que Gafira no abre.
- Abrir Gafira o insertar el archivo en el diseño abierto desde el navegador.

## Dependencias y supuestos

- D-141 (mensajería nativa, no red), ARQ-04, D-01, D-129.
- Biblioteca (spec 068): `crates/gafira-platform/src/library.rs`, `<datos>/library.json`, `MAX_IMPORTED = 200`. Guarda enlaces, no copias: el archivo vive en `<datos>/clips/`.
- Formatos que Gafira abre: PNG, JPEG, WebP, AVIF (`gafira-ui/src/files.rs`), SVG y PDF (diseños), GLB y OBJ (spec 100).
- `gafira-platform` gana la feature `updates` (predeterminada) con el actualizador de la spec 131; el puente la apaga y no enlaza cliente HTTP.
- `base64` 0.22 (MIT o Apache-2.0), ya en el árbol de dependencias.

## Requisitos

| ID | Requisito |
| --- | --- |
| S140-01 | El puente lee y escribe tramas de 4 bytes en little-endian más JSON UTF-8. Un mensaje de más de 64 MiB se lee y se descarta con `too_large`; una trama cortada es un error; una respuesta de más de 1 MiB no se escribe. |
| S140-02 | El formato lo deciden los bytes (número mágico de PNG, JPEG, WebP, AVIF, PDF y GLB); SVG y OBJ, que son texto, necesitan además el nombre o el tipo MIME. Vacío, más de 45 MiB o un formato que Gafira no abre se rechaza. |
| S140-03 | El nombre queda en su última parte, sin caracteres prohibidos ni nombres reservados de Windows, con 80 caracteres como mucho y la extensión real; va en la carpeta del mes (UTC) y un nombre ocupado recibe « (2)», « (3)»… sin sobrescribir nunca. |
| S140-04 | `save` escribe el archivo, su `.clip.json` y la entrada de Biblioteca (diseño para SVG y PDF) y responde `{ok, path, kind}`; toda entrada mala recibe `{ok:false, error, message}` sin pánico y sin escribir nada. |
| S140-05 | `library.json` se escribe bajo `library.json.lock` con un archivo temporal propio de cada escritura y un cambio de nombre atómico; dos procesos que anotan a la vez no pierden entradas; un bloqueo de más de 10 s se considera abandonado. |
| S140-06 | `--install` escribe el manifiesto `stdio` con `allowed_origins` de IDs válidos (32 letras `a`–`p`), por defecto el de Gafira Clip, derivado de la clave pública de su `manifest.json`; en un AppImage copia el puente a `<datos>/bridge/`; `--uninstall` lo quita todo. |
| S140-07 | La extensión no pide `<all_urls>`: lee las imágenes desde la propia página, con permisos de sitio opcionales pedidos en el momento, o con `activeTab`; el botón al pasar solo existe si el usuario lo activa y concede el permiso. |
| S140-08 | Al arrancar desde un AppImage (`$APPIMAGE`), la app pone al día la copia del puente en `<datos>/bridge/` si existe y difiere byte a byte de la que trae junto a `gafira`: archivo temporal en la misma carpeta, modo 0755 y cambio de nombre. Sin copia no instala nada; en otro hilo y sin bloquear el arranque. La ventana emergente avisa si el puente es más antiguo que la versión mínima que necesita la extensión. |
| S140-09 | En Windows y macOS la app trae `gafira-bridge` junto a su ejecutable y, al arrancar, lo ejecuta con `--install` sin ventana si no existe `<datos>/bridge/registered`, la nota que deja todo `--install`; así un `--uninstall` posterior se respeta. En macOS `--install` copia el puente a `<datos>/bridge/` (una app sin firmar puede ejecutarse desde una ruta temporal) y los arranques siguientes la ponen al día como en S140-08. En Windows el manifiesto apunta al ejecutable instalado, sin el prefijo `\\?\`. |

## Pruebas (TDD para la lógica crítica)

Escritas antes del código y vistas fallar (11 en rojo con funciones vacías, 2 de `library.json` en rojo por la carrera del archivo temporal y el bloqueo abandonado):

- `framing`: `s140_01_reads_frames_in_order_then_the_end`, `s140_01_a_cut_frame_is_an_error`, `s140_01_an_oversized_message_is_skipped`, `s140_01_writes_frames_and_refuses_big_replies`.
- `clip`: `s140_02_binary_formats_by_magic`, `s140_02_text_formats_need_name_and_content`, `s140_02_refusals`, `s140_02_mime_types`, `s140_03_safe_names`, `s140_03_month_folders`, `s140_03_numbered_candidates`.
- `library` (`gafira-platform`): `s140_05_concurrent_writers_keep_every_entry`, `s140_05_a_stale_lock_is_broken`.
- `clip_bridge` (`gafira-platform`): `s140_08_decision`, `s140_08_refresh_replaces_only_a_stale_copy` (en rojo con funciones vacías).

De integración: `protocol` (`s140_04_ping`, `s140_04_save_writes_file_sidecar_and_library`, `s140_04_bad_input_is_refused`), `install` (`s140_06_default_id_matches_the_manifest_key`, `s140_06_extension_ids`, `s140_06_manifest`, `s140_06_install_and_uninstall_per_browser`) y argumentos (`s140_06_arguments`).

## Empaquetado

### Extensión

- **Versión propia:** `version` de `apps/gafira-clip/manifest.json`, independiente de la de la app; empieza en 1.0.0.
- **`package.sh`** genera `apps/gafira-clip/dist/gafira-clip-v<versión>.zip` (ignorado por git):
  - Valida los JSON y ejecuta `node --check` en cada script.
  - Copia solo una lista explícita (`manifest.json`, `background.js`, `content/`, `popup/`, `icons/`, `fonts/`, `_locales/`) y el `LICENSE` del repositorio; nada de README ni documentación.
  - Quita `key` del manifiesto empaquetado, porque la tienda lo rechaza; el del código fuente lo conserva para el ID de la extensión desempaquetada que espera el puente.
  - Se detiene si encuentra algo con aspecto de secreto: `PRIVATE KEY`, `*.pem`, `*.key`, `.env*` o `*.crx`.
- **Publicar:**
  1. Subir `version` en `manifest.json` a `X.Y.Z` y confirmarlo.
  2. Empujar la etiqueta `extension-vX.Y.Z`.
  3. `.github/workflows/extension-release.yml` comprueba que la etiqueta coincide con el manifiesto, ejecuta `package.sh` y crea la versión de GitHub con el zip adjunto, sin marcarla como la última y con notas generadas.
  4. Descargar el zip de esa versión y subirlo a mano en el panel de la Chrome Web Store. El repositorio no guarda credenciales de la tienda.
- Las etiquetas de la app (`v*`, `release.yml`) nunca coinciden con `extension-v*`.

### Puente

En Linux, `gafira-bridge --install` se ejecuta a mano; en Windows y macOS lo registran el instalador o el primer arranque:

- **Linux `.deb`:** ya instala `/usr/bin/gafira-bridge`. El manifiesto es por usuario, así que el paquete no puede escribirlo; alternativa: un manifiesto de sistema en `/etc/opt/chrome/native-messaging-hosts/`, `/etc/chromium/native-messaging-hosts/` y equivalentes.
- **AppImage y `.deb` (hecho):** `packaging/linux/build-packages.sh` compila `gafira-bridge` en una compilación aparte (para que Cargo no le una la feature `updates` de la app) y lo instala en `usr/bin/` junto a `gafira`. Desde un AppImage, `--install` copia el puente a `<datos>/bridge/`, porque el montaje desaparece, y cada arranque de un AppImage nuevo pone esa copia al día (S140-08). Desde el AppImage, `Gafira-<versión>-x86_64.AppImage --install-clip-bridge [--extension-id <id>]` (y `--uninstall-clip-bridge`) ejecuta el puente desde AppRun.
- **Windows (hecho):** `packaging/windows/build.sh` compila el puente aparte y lo deja junto a `Gafira.exe` (también en el `.zip` portátil). `gafira.nsi` lo instala, ejecuta `--install` con `nsExec` (un fallo no detiene la instalación: el primer arranque lo vuelve a intentar) y `--uninstall` al desinstalar. `release.yml` comprueba la clave `HKCU` de Chrome, que el manifiesto apunte a `gafira-bridge.exe` y que desaparezca al desinstalar.
- **macOS (hecho):** `packaging/macos/build.sh` incluye `Contents/MacOS/gafira-bridge` antes de firmar; el primer arranque lo registra (S140-09).
- **ID de la tienda:** si la tienda asigna otro ID, `--install --extension-id <id>` acepta varios.

## Evidencia

- `cargo test -p gafira-bridge -p gafira-platform --locked`: 19 + 43 pruebas en verde.
- `cargo clippy -p gafira-bridge --all-targets -- -D warnings` limpio en Linux, `x86_64-pc-windows-msvc` y `aarch64-apple-darwin`.
- `cargo tree -p gafira-bridge`: sin `ureq`, `rustls`, `ring` ni otro cliente de red.
- Ida y vuelta con el binario y `XDG_DATA_HOME` temporal: `ping`, un PNG con nombre `../../evil name?.png` guardado como `clips/<mes>/evil name.png`, un SVG anotado como diseño, un GIF rechazado con `unsupported` y JSON roto con `bad_request`; `library.json` con las dos entradas.
- `--install`/`--uninstall` con `HOME` y `XDG_CONFIG_HOME` temporales: manifiestos de Chrome y Brave escritos y quitados; con `APPIMAGE` el puente se copia a `<datos>/bridge/`.
- Extensión: `manifest.json` y los dos catálogos se leen como JSON, `node --check` pasa en cada archivo JS, las 69 claves existen en `es` y `en` y todas se usan; `package.sh` genera el zip sin `key` en el manifiesto, sin README ni `.pem` y con `LICENSE` (26 entradas), y se detiene con un `.pem` de prueba en `icons/`.

Sin verificar todavía (manual): cargar la extensión en Chrome, Edge y Brave reales, menú contextual, atajos, captura de área, botón al pasar, escaneo y lote, conversión de GIF y avisos en páginas reales; el registro en Windows y macOS.

## Riesgos y decisiones abiertas

- **Tamaño:** un mensaje al host no puede pasar de 64 MiB; con Base64, el archivo queda en 45 MiB.
- **Imágenes de otros sitios** sin CORS ni permiso concedido: si se ven en pantalla, se guarda el recorte de la captura; si no, el aviso propone capturar el área.
- **Script al pasar en pestañas ya abiertas:** se aplica al recargarlas.
- **Clave de la extensión** fuera del repositorio (D-141).
