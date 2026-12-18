# 141 — Una sola Gafira: los archivos se abren en pestañas de la que ya está abierta

> **Estado:** in-progress — 2026-12-18 — Implementado en Linux y Windows: una segunda apertura entrega sus archivos a la Gafira abierta y termina; pruebas `s141_*` en verde y prueba en la app real (Xephyr) con `.gaf`, `.gafpack`, un diseño ya abierto y un cierre forzado. Pendiente: probar en Windows y la apertura de archivos con Gafira abierta en macOS. Pedido por el titular.

## Objetivo

Que al abrir un `.gaf`, `.gafpack` o `.gafkit` con Gafira ya abierta (doble clic, «Abrir con», arrastrar al icono), el archivo se abra en la ventana que ya existe, en una pestaña nueva, en lugar de arrancar otra Gafira.

## Alcance / no alcance

Alcance:

- **Entrega:** un arranque con Gafira abierta le pasa sus archivos (rutas absolutas) y termina sin abrir ventana.
- **Dónde va cada archivo:** igual que al arrancar (spec 078):
  - un `.gaf`, en una pestaña nueva (spec 111), o en la suya si ya estaba abierto;
  - un `.gafpack`, en su diálogo «Instalar paquete» (spec 097);
  - un `.gafkit`, a Marca (spec 094).
- **Ventana al frente:** la ventana se restaura si estaba minimizada, pide el foco y, si el sistema no se lo da, pide atención.
- **Abrir Gafira sin archivo** con Gafira abierta trae la ventana abierta al frente.
- **Espera:** los archivos esperan a que no haya un diálogo, una salida pendiente ni la recuperación de trabajo sin guardar, y se abren uno por fotograma.
- `--new-instance` abre una Gafira aparte, que ni entrega ni recibe archivos.

No alcance (pendiente):

- **macOS:** con la app abierta, el sistema no arranca otro proceso sino que avisa a la app que ya corre; eframe no expone ese aviso, así que hoy no abre el archivo. Necesita otra vía.
- Varias ventanas de una misma Gafira.

## Dependencias y supuestos

- ARQ-04 y D-141: el canal no es de red. Es una carpeta, `<datos>/instance/`:
  - `primary`: la marca de la Gafira abierta, que la toca cada segundo.
  - `inbox/`: una petición JSON por arranque.
- Pestañas (spec 111) con `Go::OpenRecent`; paquetes (spec 097); kits (spec 094); apertura al arrancar (spec 078).
- Linux (`Exec=gafira %f`) y Windows (`"%1"`) arrancan un proceso por cada archivo abierto, que es lo que este canal atiende.

## Requisitos

| ID | Requisito |
| --- | --- |
| S141-01 | Sin una Gafira abierta, el arranque es la Gafira y no deja peticiones. Con una abierta, le entrega sus archivos, en orden, y termina; un arranque sin archivos solo la trae al frente. |
| S141-02 | Una marca más vieja de 4 s es de una Gafira que ya no está y se ignora. Si la marca está fresca pero nadie recoge la petición en 3 s, el arranque la retira y abre los archivos él mismo: un archivo nunca se pierde. |
| S141-03 | Una petición la recoge una sola Gafira, aunque haya dos abiertas (dos arranques a la vez): se toma renombrándola, y solo un renombrado tiene éxito. Al cerrarse, la Gafira quita su marca si sigue siendo suya. |
| S141-04 | Un archivo recibido va donde lo manda un doble clic al arrancar: un kit a Marca, un paquete a su diálogo y lo demás a una pestaña. |

## Pruebas (TDD para la lógica crítica)

Escritas antes del código (`gafira-platform/src/instance.rs`), con tres en rojo con funciones vacías:

- `s141_01_no_primary`, `s141_01_a_second_launch_hands_its_files_over`.
- `s141_02_a_stale_marker_is_no_primary`, `s141_02_an_unanswered_request_is_taken_back`.
- `s141_03_each_request_is_taken_once`.
- `gafira-ui`: `s141_04_handed_over_files_by_kind`.

## Evidencia

- `cargo test -p gafira-platform --locked`: 48 pruebas en verde; `cargo test -p gafira-ui --locked s141`: en verde.
- `cargo clippy -p gafira-platform -p gafira-ui -p gafira --all-targets -- -D warnings` limpio.
- Prueba en la app real, en Xephyr con `XDG_DATA_HOME` temporal y copias de un diseño:
  1. Gafira abierta con `primero.gaf`.
  2. `gafira segundo.gaf` terminó con código 0 en 0,1 s; «segundo» se abrió en una pestaña junto a «primero», con un solo proceso.
  3. `gafira paquete.gafpack` mostró «Instalar paquete» sobre la ventana abierta.
  4. Abrir de nuevo `primero.gaf` volvió a su pestaña sin duplicarla.
  5. Tras matar la primera Gafira (`kill -9`), un arranque nuevo esperó 3 s, abrió el archivo él mismo y pasó a ser la Gafira abierta; el buzón quedó vacío.

Sin verificar: Windows en un equipo real; que el gestor de ventanas dé el foco (en algunos escritorios solo marca la ventana como pendiente de atención).

## Riesgos y decisiones abiertas

- **Coste:** la Gafira abierta mira el buzón cada 200 ms y toca su marca cada segundo: una lectura de carpeta pequeña.
- **Suspensión:** al volver de una suspensión, la marca puede parecer vieja durante un segundo y un arranque en ese momento abriría otra Gafira.
- **Arranque sin archivo:** trae al frente la Gafira abierta en lugar de abrir otra ventana; `--new-instance` queda para quien quiera dos.
