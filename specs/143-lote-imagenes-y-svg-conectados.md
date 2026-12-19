# 143 — Creación en lote: imágenes y SVG conectados a columnas

> **Estado:** in-progress — 2026-12-19 — implementada, falta la aceptación del titular en la app: fuentes de archivos por columna, reglas del nombre, marcos y formas conectados, resolución por fila, panel «Conectar», «Revisar», menú contextual e indicadores en lienzo y Capas; pruebas `s143_*` y gates del workspace en verde; exportación de prueba de tres filas revisada.

## Objetivo

En «Crear en lote» (spec 104), una columna de la tabla elige, fila a fila, la foto de un marco o el SVG que reemplaza una forma, igual que hoy una columna rellena un texto. El nombre del archivo sale de la celda con reglas que el usuario define (carpeta, extensión, espacios, mayúsculas y caracteres especiales), y el marco o la forma muestran que están conectados.

Ejemplos del titular: la celda «ana.jpg» ya trae su extensión; la celda «12b25» recibe «.png»; la celda «Ana María» se convierte en «ana_maria.png».

## Alcance / no alcance

Alcance:

- **Fuente de archivos por columna.** Una columna se marca como «columna de imágenes» o «columna de SVG» con: carpeta, extensión, espacios, mayúsculas/minúsculas y caracteres especiales.
- **Marcos conectados.** Un marco se conecta a una columna de imágenes; cada página resuelta lleva en ese marco la imagen de su fila, con el encaje del marco (`Fit`) y su desplazamiento y escala.
- **Formas conectadas.** Una forma se conecta a una columna de SVG; cada página resuelta reemplaza la forma por el SVG de su fila, en la misma caja (posición, tamaño, giro, volteo), con el mismo orden de capas y, según una opción, con el estilo de la forma o con los colores del SVG.
- **Indicador de conexión** en el lienzo, en Capas y en el panel del lote.
- **Revisar** cuenta y lista los archivos que no existen, y no exporta una página con la foto de otra fila.

No alcance (sigue en la 107 o más adelante): URL HTTPS, imágenes embebidas de Excel, reglas «Mostrar cuando…», imágenes sueltas (nodo `Image`) conectadas, punto focal por fila, SVG con texto o imágenes incrustadas (se descartan como hoy).

## Dependencias

- Spec 104 (hecha): `DataSet`, `{{clave}}`, `gafira_bulk::resolve_with`, panel `bulk.rs`, `bulk_run.rs`.
- Marcos: `FrameNode`, `FrameContent`, `Fit` (D-107, spec 066); `Editor::pick_frame_photo` como referencia.
- Imágenes: formatos de `files::IMAGES` (png, jpg, jpeg, webp, avif) y `AssetService::import_bytes`, que deduplica por contenido.
- SVG: `gafira_io_vector::svg_drawing`, `svg_drawing_outlined` y `as_one_shape`; `frames::drawing_parts`.

Supuestos:

- La conexión es una propiedad del elemento, no un texto `{{clave}}`. Guarda la clave de la columna, así que renombrar la columna no la rompe (como en la 104).
- La carpeta se guarda en el `.gaf`. Un lote abierto en otro equipo pide elegirla de nuevo si no existe.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S143-01 | `DataSet` guarda, por columna, una fuente de archivos: tipo (imagen o SVG), carpeta, extensión, espacios, mayúsculas y caracteres especiales. Se guarda y se carga en `connected_data`. | Ida y vuelta JSON igual; un `.gaf` de la 104 sin fuentes carga igual. |
| S143-02 | Extensión: «La celda ya la trae» o «Añadir» una de la lista (imagen: `.png .jpg .jpeg .webp .avif`; SVG: `.svg`), o «Cualquiera compatible», que prueba la lista en ese orden. | «ana.jpg» con «la celda ya la trae» da `ana.jpg`; «12b25» con «Añadir .png» da `12b25.png`. |
| S143-03 | Espacios: «Dejar», «Guion bajo», «Guion medio» o «Quitar». Varios espacios seguidos cuentan como uno; los de los bordes se quitan. | «Ana  María » con guion bajo da `Ana_María`. |
| S143-04 | Mayúsculas: «Como está», «minúsculas» o «MAYÚSCULAS». Solo el nombre: la extensión de la lista queda en minúsculas. | «Ana María» en minúsculas da `ana maría`. |
| S143-05 | Caracteres especiales: «Dejar» o «Quitar tildes y símbolos». Lo segundo pasa letras con tilde a su base (á→a, ñ→n, ü→u, ç→c, ß→ss) y quita lo que no sea letra, número, `-`, `_` o `.`. | «Ana María Peña» con guion bajo, minúsculas y quitar da `ana_maria_pena`. |
| S143-06 | El nombre resuelto nunca sale de la carpeta: rechaza `/`, `\`, `..` y rutas absolutas. Una celda vacía no busca archivo. | «../x» y «/etc/a» dan error de fila, no una ruta. |
| S143-07 | Búsqueda en la carpeta: primero el nombre exacto; si no está, sin distinguir mayúsculas. Dos archivos que solo difieren en mayúsculas cuentan como duplicado y se reportan. | `Ana_Maria.PNG` encuentra `ana_maria.png`; dos candidatos se marcan duplicados. |
| S143-08 | Un marco se conecta a una columna de imágenes (menú contextual del marco y arrastrar una columna sobre él). La conexión se guarda en el marco y se deshace como un paso. | Conectar y deshacer devuelve el documento igual (ley de comandos V14). |
| S143-09 | Al resolver, cada marco conectado lleva la imagen de su fila con el `Fit`, desplazamiento, escala y giro del marco. Un archivo que falta deja el marco vacío o con la foto de la plantilla, según la opción «Si falta», y se cuenta en «Revisar». Nunca la foto de otra fila. | Tres filas, una sin archivo: dos marcos con su foto, uno marcado como faltante. |
| S143-10 | Una forma se conecta a una columna de SVG del mismo modo que un marco. | Igual que S143-08. |
| S143-11 | Al resolver, la forma se reemplaza por el SVG de su fila, encajado sin deformar dentro de la caja de la forma (`Placement` x, y, w, h, giro, volteo), en la misma posición de capas y con su opacidad, mezcla y acabado. | La caja del SVG queda dentro de la caja original y centrada; el orden de capas se mantiene. |
| S143-12 | Estilo del SVG: «Estilo de la forma» (por defecto) une el SVG en una sola forma y le aplica relleno, contorno y degradado de la forma; «Colores del SVG» lo deja como grupo con sus colores. | Con «estilo de la forma» el resultado es un `Shape` con el relleno original; con «colores del SVG», un `Group` con los colores del archivo. |
| S143-13 | Indicador: un marco o forma conectado muestra en el lienzo una etiqueta pequeña con el nombre de la columna (como el chip de campo de la 104) y un icono de enlace en Capas; «Plantilla / Vista previa» muestra la imagen de la fila. | Captura de pantalla del lienzo y de Capas con un marco y una forma conectados. |
| S143-14 | El panel «Conectar» lista las columnas de imágenes y SVG con su uso, una vista previa del nombre resuelto de la fila actual y el número de archivos encontrados, faltantes y duplicados. | Con 3 filas y 1 faltante muestra «2 encontrados, 1 falta». |
| S143-15 | La exportación en lote y el `.gaf` editable incluyen las imágenes y SVG resueltos; cada archivo se importa una sola vez aunque se repita en varias filas. | El `.gaf` exportado tiene un asset por archivo distinto. |

## TDD

Casos que deben fallar primero (lógica crítica: modelo, JSON, comandos, resolución, nombres de archivo):

1. `s143_02`–`s143_05`: tabla de casos del nombre resuelto: «ana.jpg», «12b25»+png, «Ana María», «Ana  María », «Peña Ñandú», «Ünïcödé», MAYÚSCULAS y minúsculas, «Cualquiera compatible».
2. `s143_06`: rutas que intentan salir de la carpeta y celdas vacías.
3. `s143_07`: búsqueda exacta, sin distinguir mayúsculas y duplicados (sobre una carpeta temporal).
4. `s143_01`: ida y vuelta JSON de las fuentes y carga de un `.gaf` de la 104.
5. `s143_08`/`s143_10`: comandos de conectar y desconectar con su deshacer; prueba de propiedades V14 para el nuevo comando.
6. `s143_09`: resolución de marcos: foto por fila, faltante, «Si falta», sin foto de otra fila.
7. `s143_11`/`s143_12`: reemplazo de forma por SVG: caja, orden de capas, estilo de la forma frente a colores del SVG.
8. `s143_15`: deduplicación de assets en la exportación.

Integración (sin TDD estricto): panel «Conectar», indicador en lienzo y Capas, vista previa y exportación, con capturas.

## Evidencia esperada

- `cargo test` de `gafira-doc`, `gafira-edit`, `gafira-bulk` y `gafira-ui` con las pruebas `s143_*` en verde; gates de `AGENTS.md` sobre el workspace.
- Capturas: marco y forma conectados en lienzo y Capas; panel «Conectar» con encontrados y faltantes; vista previa de dos filas.
- Una exportación en lote de prueba (3–5 filas, una sin archivo) revisada a mano.

## Riesgos y decisiones abiertas

- **Dónde vive la regla del nombre.** Propuesta: en la columna (una sola regla por columna, compartida por todos los marcos que la usan). Alternativa: en cada marco, más flexible y más confusa.
- **SVG multicolor con «estilo de la forma»** pierde sus colores; por eso existe «colores del SVG». Hay que decidir el valor por defecto (propuesta: estilo de la forma, como pidió el titular).
- **Carpeta en otro equipo:** se guarda la ruta absoluta; si no existe, «Revisar» pide elegirla. Una ruta relativa al `.gaf` sería más portable cuando el documento está guardado.
- **Transliteración:** una tabla propia pequeña (latín con diacríticos) o una dependencia (`deunicode`, licencia a revisar con `cargo deny`). Escrituras no latinas sin tabla se quitan con «Quitar tildes y símbolos».
- **Formas de un trazo abierto** (líneas) no tienen relleno: el SVG hereda solo el contorno.

## Evidencia

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` y `cargo test --workspace --locked --no-fail-fast`: en verde el 2026-12-19.
- Pruebas: `gafira-doc` (`s143_01`, `s143_08`), `gafira-edit` (`s143_08` y la prueba de propiedades V14 de `Property::DataLink`), `gafira-bulk` (`tests/files.rs` `s143_02`–`07`, `tests/media.rs` `s143_09`, `s143_12`, `s143_15`) y `gafira-ui` (`s143_07`, `s143_14`).
- Exportación de prueba (PNG, tres filas, celdas «Ana Pérez», «Luis Gómez», «Marta Ruiz» con reglas «Añadir .png», guion bajo, minúsculas, sin tildes): las dos primeras toman `ana_perez.png` y `luis_gomez.png`; la tercera conserva el marco de la plantilla y el estado avisa «Falta el archivo de la columna «Foto» en 1 fila: 3». La forma conectada a SVG con «colores del SVG» muestra estrella, corazón y anillo en su caja.
- Capturas en la app (Xephyr): etiquetas «Foto» e «Icono» sobre el marco y la forma, Capas con `{{foto}}` y `{{icono}}`, tarjetas de columna en «Conectar» (archivo de la fila, encontrados/faltan/duplicados, elementos conectados), «Revisar» con la vista previa y el conteo, y el menú contextual con «Desconectar de los datos».
- La prueba encontró dos fallos que se corrigieron: el aviso nombraba la clave de la columna en vez de su nombre, y «Revisar» no contaba los archivos.

## Limitaciones y seguimiento

- Copiar o duplicar un marco conectado da una copia sin conexión.
- Arrastrar una columna sobre un marco del lienzo no está hecho (opcional en el alcance).
- La carpeta se guarda como ruta absoluta; en otro equipo hay que elegirla de nuevo en «Conectar».
