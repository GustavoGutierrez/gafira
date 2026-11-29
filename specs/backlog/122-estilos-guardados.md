# 122 — Estilos guardados: guarda y reutiliza acabados completos

> **Estado:** backlog — 2026-11-28 — pendiente de la orden de empezar.
> Sexta y última spec de la serie. Depende de las specs 118 a 121 para que un
> estilo pueda guardar relieve, textura, acabado artístico y sombra.

## Objetivo

Que una persona no diseñadora guarde el aspecto de un elemento —color,
degradado, contorno, relieve, textura, sombra y acabado artístico— y lo aplique
a otro con un clic, sin tocar su forma ni su contenido. **Mis estilos** y
**Favoritos** son dos formas de ver la misma biblioteca, no dos carpetas
duplicadas.

## Alcance / no alcance

Alcance:

- `SavedStyle`: estilo completo o por secciones.
- Guardar desde un elemento, con nombre y secciones.
- Aplicar a un elemento, a una selección y a una página.
- **Mis estilos** y **Favoritos** (filtro, no duplicado).
- Miniaturas, búsqueda por nombre y orden.
- Guardado en disco, importación y exportación `.gafstyle`.
- Assets de textura, pincel y papel embebidos en el estilo.
- Presets incorporados, originales de Gafira.
- Deshacer en un paso por aplicación.

No alcance:

- Guardar la geometría, el texto, la imagen ni la posición.
- Guardar el aspecto de imagen de la 085 (ajustes, filtros, zonas) en esta
  versión.
- Sincronización en la nube, cuentas o bibliotecas compartidas.
- Etiquetas, colecciones anidadas o reglas automáticas.
- Estilos que no sean originales de Gafira.

## Dependencias

- Specs 117 a 121: `FinishStack`, `ReliefFinish`, `TextureFinish`,
  `ArtisticFinish`, `ShadowFinish`.
- Spec 105: copiar y pegar estilo; esta spec amplía el destino.
- Spec 093/094: patrón de `BrandStore` y `.gafkit` para el almacén y la
  importación/exportación.
- `gafira-doc`: `Color`, `Gradient`, `ShapeStroke`, `SpanStyle`, `FinishStack`.
- `gafira-edit`: comando compuesto y transacciones.
- `gafira-platform`: rutas de datos y escritura atómica.
- `gafira-ui`: panel, miniatura y diálogo de guardar.

## Nombres de producto

| Concepto | Español | English |
| --- | --- | --- |
| Panel | Estilos guardados | Saved styles |
| Biblioteca completa | Mis estilos | My styles |
| Acceso rápido | Favoritos | Favorites |
| Guardar | Guardar estilo | Save style |
| Aplicar todo | Aplicar estilo | Apply style |
| Aplicar una parte | Aplicar solo… | Apply only… |
| Archivo | `.gafstyle` | `.gafstyle` |

La interfaz no usa nombres de bibliotecas internas. Dice «Mis estilos» y
«Favoritos».

## Modelo

```rust
pub struct StyleId(pub u64);

pub struct SavedStyle {
    pub version: u32,              // 1
    pub id: StyleId,
    pub name: String,
    /// Filtro de Favoritos; no duplica el estilo.
    pub favorite: bool,
    /// Fecha de creación en segundos desde la época.
    pub created: u64,
    /// Secciones incluidas; si está vacío, es un estilo completo.
    pub sections: BTreeSet<StyleSection>,
    pub payload: StylePayload,
}

pub enum StyleSection {
    Fill, Stroke, Relief, Texture, Shadow, Artistic, Text,
}

#[derive(Default)]
pub struct StylePayload {
    pub fill: Option<Color>,
    pub gradient: Option<Gradient>,
    pub stroke: Option<ShapeStroke>,
    pub finish: FinishStack,
    pub opacity: Option<f32>,
    pub blend: Option<BlendMode>,
    pub text: Option<TextStyle>,
}

pub struct TextStyle {
    pub color: Color,
    pub font_family: String,
    pub font_size: f64,
    pub bold: bool,
    pub italic: bool,
    pub align: TextAlign,
}
```

- Un estilo **completo** guarda todas las secciones compatibles con el
  elemento de origen; `sections` vacío significa «todo».
- Un estilo **parcial** guarda solo las secciones marcadas; al aplicarlo, solo
  cambia esas secciones y deja el resto intacto.
- `Fill` incluye color y degradado; si el elemento tiene degradado, se guarda
  el degradado y se ignora `fill`.
- `Text` solo se guarda desde un texto y solo se aplica a textos.
- `opacity` y `blend` son opcionales: un estilo de una sección no los toca.

### Qué no se guarda

Geometría, colocación, rotación, volteo, nombre, id, texto, imagen, recorte,
ajustes de imagen, luces de forma y efectos de letras. Un estilo es aspecto,
no contenido.

## Almacén en disco

- Directorio de datos del usuario: `styles/`.
- Un archivo por estilo: `styles/<id>.json` (UTF-8, sin miniatura) y
  `styles/<id>.png` (128 × 128, miniatura).
- No hay índice central: se descubre leyendo el directorio; un archivo
  corrupto se ignora con un aviso y no impide cargar los demás.
- Escritura atómica: archivo temporal + `rename`; si falla, no se deja un
  archivo a medias.
- El nombre del archivo es un id opaco, no el nombre visible; así un nombre con
  `/`, `:` o emoji no rompe el sistema.
- Límite: 500 estilos; al llegar, se avisa y se pide borrar uno.

### `.gafstyle`

Un solo archivo JSON, portable y sin dependencias nuevas:

```json
{
  "format": "gafira-style",
  "version": 1,
  "style": { "…": "SavedStyle" },
  "thumbnail_png_base64": "…",
  "assets": [
    { "hash": "…", "mime": "image/png", "data_base64": "…" }
  ]
}
```

- Los assets son las texturas, pinceles y papeles del usuario que el estilo
  necesita; se importan al documento por hash al aplicar.
- El JSON se valida como archivo hostil: tamaño máximo 64 MB, base64 válido,
  imágenes de hasta 8192 px, sin rutas ni scripts.
- Un `.gafstyle` de versión desconocida se rechaza con un mensaje claro; no se
  intenta adivinar.
- Exportar un estilo incorporado lo convierte en un `.gafstyle` normal.

## Captura y aplicación

### Guardar

1. Seleccionar un elemento (o varios).
2. **Guardar estilo** en el panel o clic derecho → «Guardar como estilo».
3. Diálogo: nombre, secciones (todas marcadas por defecto), «Guardar en
   Favoritos».
4. Se captura el estilo del **primer** elemento seleccionado; si los demás
   difieren, el diálogo lo dice.
5. Se genera la miniatura y se escribe el archivo. Un paso de deshacer no
   aplica: guardar no cambia el documento.

### Aplicar

- Clic: aplica el estilo completo (o sus secciones) al elemento.
- Clic derecho: **Aplicar**, **Aplicar solo…** (submenú con las secciones),
  **Aplicar a la selección**, **Renombrar**, **Duplicar**, **Favorito**,
  **Eliminar**.
- Arrastrar un estilo al lienzo: lo aplica al elemento bajo el puntero; si no
  hay ninguno, no hace nada.
- Selección múltiple: se aplica a todos los nodos compatibles en **un solo
  paso de deshacer**; los incompatibles se omiten y se muestra un resumen.
- Aplicar un estilo no mueve, no redimensiona, no cambia el texto ni la imagen.

### Compatibilidad

| Sección | Forma | Texto | Imagen | Línea |
| --- | --- | --- | --- | --- |
| Relleno | sí | sí (color del texto) | no | sí (color) |
| Contorno | sí | no | no | no |
| Relieve | sí | sí | sí | sí |
| Textura | sí | sí | sí | sí |
| Sombra | sí | sí | sí | sí |
| Acabado artístico | sí | sí | sí | sí |
| Texto | no | sí | no | no |
| Opacidad / mezcla | sí | sí | sí | sí |

- En un texto, `Fill` se aplica a todos los tramos que no tengan color propio;
  los tramos con color propio se conservan. `Text` aplica fuente, tamaño,
  negrita, cursiva, color y alineación al conjunto.
- En una imagen, `Fill` y `Stroke` se omiten; el resto se aplica.
- En una línea, `Fill` es el color de la línea; `Stroke` se omite.
- Las secciones incompatibles no son un error: se omiten y se informa.

## Miniaturas

- 128 × 128 PNG, generada con `plan_finish` sobre una muestra canónica:
  cuadrado redondeado de 96 × 96 con relleno, contorno y «Aa» de 48 px.
- La muestra usa el estilo completo, no el elemento de origen.
- Se cachea por hash del estilo; se regenera al guardar o si falta el PNG.
- La miniatura no se guarda en el `.gaf`; es del estilo, no del documento.
- Si el estilo solo tiene una sección (por ejemplo, Sombra), la muestra usa un
  relleno neutro para que la sección se vea.

## Presets incorporados

Ocho estilos originales, generados con los acabados de esta serie y guardados
como JSON en `assets/styles/`:

| Nombre | Qué muestra |
| --- | --- |
| Botón suave | relieve redondeado, sombra difusa, azul |
| Botón plano | biselado, contorno, sombra de contacto |
| Cristal | relieve de cristal, textura suave, resplandor |
| Papel viejo | textura de papel, sombra degradada, tono cálido |
| Tinta | acabado artístico de tinta, sombra recortada |
| Acuarela | acabado artístico de acuarela, papel |
| Sombra suave | solo sombra difusa |
| Título con relieve | relieve con brillo puntual, sombra direccional |

Los presets son originales: se construyen con nuestras fórmulas y se revisan
visualmente.

## Panel e interacción

- El panel **Estilos guardados** vive en el riel, junto a Biblioteca y Marca.
- Cabecera: búsqueda por nombre, orden (recientes, nombre), botón **Guardar
  estilo** y botón **Importar**.
- Dos pestañas: **Mis estilos** (todos) y **Favoritos** (los marcados).
- Cada estilo es una tarjeta con miniatura, nombre y un menú de tres puntos.
- La tarjeta muestra las secciones incluidas como chips pequeños («Relieve»,
  «Sombra»…), para que se sepa qué va a cambiar.
- Arrastrar una tarjeta al lienzo la aplica; arrastrar un elemento del lienzo a
  la tarjeta abre el diálogo de guardar.
- El panel es el mismo para cualquier tipo de elemento: las secciones
  incompatibles se ven desactivadas con una explicación.
- La aplicación muestra un aviso breve «Estilo aplicado a 3 elementos» con
  «Deshacer».

## Persistencia y assets

- Al guardar, las texturas, pinceles y papeles del usuario se copian al estilo
  por hash; el estilo no depende de que el `.gaf` original siga existiendo.
- Al aplicar, cada asset se importa al documento si no está ya; se deduplica
  por hash.
- Un asset ausente o corrupto se sustituye por la textura procedural más
  cercana y se avisa; el estilo no se corrompe.
- El estilo no guarda rutas absolutas ni nombres de archivo.
- Los archivos se escriben con la versión de la app para diagnóstico, pero la
  versión de formato es la que manda.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S122-01 | Modelo | `SavedStyle` guarda y carga todas las secciones; una sección ausente no cambia nada al aplicar |
| S122-02 | Captura | Guardar desde una forma, un texto, una imagen y una línea captura lo que corresponde y no guarda geometría ni contenido |
| S122-03 | Aplicación | Aplicar un estilo completo cambia solo el aspecto; la forma, el texto y la imagen quedan intactos |
| S122-04 | Parcial | «Aplicar solo…» cambia únicamente la sección elegida |
| S122-05 | Compatibilidad | Las secciones incompatibles se omiten con un resumen; no hay error |
| S122-06 | Selección | Aplicar a tres elementos es un solo paso de deshacer |
| S122-07 | Favoritos | Marcar un estilo lo muestra en Favoritos sin duplicarlo; desmarcarlo lo quita |
| S122-08 | Miniaturas | La miniatura es determinista y muestra el estilo; se regenera si falta |
| S122-09 | Almacén | Guardar es atómico; un archivo corrupto se ignora sin impedir los demás |
| S122-10 | Importar/exportar | `.gafstyle` ida y vuelta conserva estilo, miniatura y assets; una versión desconocida se rechaza |
| S122-11 | Assets | Un asset ausente se sustituye con aviso; el estilo sigue siendo aplicable |
| S122-12 | Presets | Los ocho presets incorporados cargan y se aplican; son originales de Gafira |

## TDD

Casos que deben fallar primero:

1. `s122_01_style_round_trip` en `gafira-doc/tests/style.rs`.
2. `s122_02_capture_does_not_store_geometry`.
3. `s122_03_apply_keeps_shape_text_and_image`.
4. `s122_04_apply_only_relief_changes_only_relief`.
5. `s122_05_shape_style_on_text_skips_text_sections`.
6. `s122_06_three_nodes_one_undo`.
7. `s122_07_favorite_is_a_filter_not_a_copy`.
8. `s122_08_thumbnail_is_deterministic`.
9. `s122_09_corrupt_file_is_ignored`.
10. `s122_10_unknown_version_is_rejected`.
11. `s122_11_missing_asset_falls_back`.
12. `s122_12_the_eight_presets_load`.

## Evidencia para cerrar

- Pruebas en verde y gates de `AGENTS.md`.
- Prueba del titular: guardar un botón, aplicarlo a un texto y a una foto,
  comprobar que no se mueve nada, marcar un favorito y exportar/importar.
- Revisión de la carpeta `styles/` y de un `.gafstyle` de ida y vuelta.

## Riesgos y decisiones abiertas

- **Una sola biblioteca**: Gafira usa una sola biblioteca con favoritos; es más fácil de entender y evita duplicar
  estilos. Si el titular quiere dos bibliotecas separadas, se añade un campo
  `library` y dos pestañas, sin cambiar el modelo de estilo.
- **Estilos completos**: un estilo completo puede incluir secciones que el
  destino no admite; se omiten. No se convierte un texto en una forma.
- **Aspecto de imagen**: la 085 queda fuera; un estilo no guarda ajustes,
  filtros ni recortes. Es una sección futura si se pide.
- **Assets**: embeber texturas puede hacer crecer el `.gafstyle`; el límite de
  64 MB y la deduplicación por hash lo acotan.
- **Nombres**: «Estilos guardados», «Mis estilos» y «Favoritos» son la
  propuesta; el titular puede cambiarlos antes de implementar.
