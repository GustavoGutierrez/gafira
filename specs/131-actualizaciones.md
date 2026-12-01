# 131 — Actualizaciones dentro de la app

> **Estado:** in-progress — 2026-12-01 — Comprobación al abrir, tarjeta de aviso, descarga verificada, instalación y reinicio implementados. Probados en la app con un AppImage: reemplazado por el de la 1.2.0 real y reiniciado en la versión nueva. Pendiente de probar el instalador de Windows, el `.deb` y macOS en equipos reales. Propuesta del titular.

## Objetivo

Que quien usa Gafira sepa nada más abrirla que hay una versión nueva, y pueda instalarla con un clic y reiniciar ya actualizado, sin desinstalar nada ni perder proyectos, ajustes o paquetes.

## Alcance / no alcance

Alcance:

- **Comprobación** al abrir Gafira (tras la pantalla de arranque), con un interruptor en Ajustes → Acerca de para desactivarla, y «Buscar actualizaciones» a mano.
- **Tarjeta** sobre la ventana, cuando no hay otro diálogo ni recuperación abiertos:
  - Antes de descargar: las dos versiones, «Actualizar ahora», «Novedades», «Ahora no» y «Omitir esta versión».
  - Durante la descarga: progreso en MB y «Cancelar». Al comprobar e instalar no se puede cancelar.
  - Al terminar: «Reiniciar ahora» y «Ahora no». Avisa si hay proyectos con cambios sin guardar.
  - Si falla: el motivo en palabras sencillas, «Reintentar» y «Descargar desde la web».
- **Instalación según cómo se instaló esta copia:**
  - **AppImage:** el nuevo se descarga junto al actual, toma sus permisos y lo reemplaza.
  - **`.deb`:** `pkexec dpkg -i`; el sistema pide la contraseña.
  - **Windows (instalador):** el instalador se descarga y, al cerrar Gafira, se ejecuta en silencio sobre la misma carpeta (Windows pide permiso) y abre la versión nueva.
  - **macOS (app en una carpeta propia):** se monta el `.dmg`, se copia la app con `ditto` y se intercambia por la actual; si falla, vuelve la anterior.
  - **Copia que no puede actualizarse sola** (zip portátil, compilación propia, app abierta desde el `.dmg`): «Descargar desde la web».
- **Reinicio:** «Reiniciar ahora» cierra la ventana y arranca la versión nueva.

No alcance (pendiente):

- Descargas diferenciales o en segundo plano sin preguntar.
- Canal de versiones previas (beta).
- Retirar una versión publicada desde la app (se hace publicando otro `latest.json`).
- Firmar con certificado el instalador de Windows o notarizar macOS.

## Modelo

- **Manifiesto firmado** en `https://gafira.com/latest.json`. Es un sobre con `format`, `version`, `algorithm`, `keyId`, `manifest` y `signature`.
  - `manifest` es el texto exacto firmado con Ed25519: versión, fecha, enlace a las novedades, página de descarga y, por clave, cada instalador con nombre, URL HTTPS, tamaño y SHA-256.
  - Claves: `appimage-x86_64`, `deb-amd64`, `windows-setup-x64`, `windows-zip-x64` y `macos-dmg-arm64`.
- **Clave de versiones** (`gafira-release-2026`): la pública va en `RELEASE_KEYS` de `crates/gafira-platform/src/update/mod.rs`. La privada se queda fuera del repositorio, con copia de seguridad.
- **Preferencias** en `<datos>/updates.json` (comprobar al abrir y versión omitida); las descargas esperan en `<datos>/updates/`.
- **Arquitectura:**
  - Puerto `UpdateService` y tipos en `gafira-ports::update`.
  - Adaptador `Updater` en `gafira-platform::update`.
  - Interfaz en `gafira-ui/src/updates.rs`.
  - La app compone el adaptador y, al cerrarse la ventana, llama a `relaunch_after_exit`.

## Publicar una versión

Tras publicar el release y regenerar `website/src/data/release-fallback.json`:

1. `gh release download vX.Y.Z -p SHA256SUMS -D <carpeta temporal>`
2. `python3 scripts/release_manifest.py build --release website/src/data/release-fallback.json --sums <carpeta>/SHA256SUMS --key <clave privada> --out website/public/latest.json`
3. `python3 scripts/release_manifest.py check website/public/latest.json --public <clave pública>`
4. Desplegar la web. `latest.json` se sirve con una caché de 5 minutos.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S131-01 | Versiones. | Se comparan como mayor.menor.parche numéricos (1.10.0 > 1.9.9). Una versión que no tenga esa forma nunca cuenta como nueva (`s131_01_*`). |
| S131-02 | Manifiesto firmado. | Se lee solo si lo firma una clave de `RELEASE_KEYS`. Se rechaza un manifiesto cambiado después de firmarlo, una clave desconocida, una URL que no sea HTTPS, un nombre con ruta, un SHA-256 mal formado, un tamaño 0 o una versión sin número. El `latest.json` publicado se verifica con la clave real (`s131_02_*`). |
| S131-03 | Preferencias. | Por defecto se comprueba al abrir. Una versión omitida no se ofrece al abrir, pero sí una posterior y sí al buscar a mano. Las preferencias se guardan en la carpeta de datos (`s131_03_*`). |
| S131-04 | Tipo de copia. | Se reconoce la app de macOS por `X.app/Contents/MacOS/<programa>`; una copia sin instalador en el manifiesto ofrece la web (`s131_04_*`). |
| S131-05 | Descarga e instalación. | Nada se reemplaza si el tamaño o el SHA-256 difieren. Una descarga ya completa y verificada se reutiliza. El AppImage se reemplaza en su sitio con sus permisos. El instalador de Windows espera a que Gafira cierre, pide permiso, instala en la misma carpeta y abre Gafira. Una comilla en una ruta no rompe el script (`s131_05_*`). |
| S131-06 | Interfaz. | Sin servicio de actualizaciones no se comprueba ni se muestra nada. Una comprobación al abrir que falla no dice nada; una a mano, sí (`s131_06_*`; el resto se probó a mano en la app). |

## TDD

Lógica crítica con pruebas primero:

- **Versiones, manifiesto, preferencias y tipo de copia:** `gafira-platform`, `update::tests`.
- **Descarga, reemplazo del AppImage y relanzamiento:** `gafira-platform`, `update::install::tests`.
- **Interfaz:** `gafira-ui`, `updates::tests`.

Probado a mano en la app (compilación de desarrollo con `GAFIRA_PRETEND_VERSION=1.1.0` y `APPIMAGE` apuntando a un archivo de prueba):

- La tarjeta aparece al abrir.
- La descarga real de 129 MB muestra su progreso.
- El archivo queda con el SHA-256 del release y permisos de ejecución.
- «Reiniciar ahora» cierra la app y arranca la 1.2.0.
- Ajustes → Acerca de muestra el interruptor y la búsqueda.

`GAFIRA_PRETEND_VERSION` solo se lee en compilaciones de desarrollo.
