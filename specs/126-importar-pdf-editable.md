# 126 — Importar un PDF como diseño editable

> **Estado:** in-progress — 2026-11-30 — implementada y probada (gates en verde); pendiente de la prueba del titular. Regla de entrada decidida por el titular (marco solo desde «Importar forma»).

## Objetivo

Que un PDF importado llegue como un diseño que se puede editar: cada página con sus cajas de texto (fuente, tamaño, color, negrita), sus formas y líneas, y sus fotos, como elementos separados. Que un PDF de varias páginas muestre en la Biblioteca cuántas tiene y sus páginas, y que se pueda añadir una página al lienzo o todas como páginas nuevas.

## Regla de entrada (decisión del titular, 2026-11-30)

- «Importar archivo…», soltar un PDF en el lienzo, pegarlo y añadirlo desde la Biblioteca lo traen **como diseño editable**.
- Solo «Importar forma (SVG o PDF)…» (Elementos → Marcos) sigue creando un marco con su contorno (spec 066 S66-10).

## Alcance / no alcance

Alcance: lector de páginas de PDF en `gafira-io-vector` con `hayro-interpret` (Apache-2.0 OR MIT): texto, trazados con relleno y contorno, recortes, opacidad de grupo e imágenes; agrupado del texto en líneas y cajas; correspondencia de fuentes con la biblioteca y las del sistema; inserción en la página activa o como páginas nuevas, en un solo paso de deshacer; Biblioteca con número de páginas, miniatura que pasa de página en página y vista de todas las páginas.

No alcance: incrustar en el proyecto las fuentes del PDF (Gafira no guarda fuentes en el `.gaf`; se usa la más parecida y se avisa); degradados y patrones del PDF (se toma un color sólido); texto girado o vertical como texto editable (sale como forma); PDF con contraseña; anotaciones y formularios; reconocer tablas o gráficos como tales (llegan como formas y textos).

## Dependencias

- `hayro-interpret` 0.9 (Apache-2.0 OR MIT; sus crates nuevos `hayro-font`, `hayro-cmap` y `moxcms` son MIT/Apache/BSD-3), ya verificado como lector previsto en 04 §13 y 02 (tabla de dependencias, «Importar PDF»). Cierra para este lector el punto «clase legal de importar PDF» de 07 ítem 151.
- `gafira-io-vector` (adaptador de capa 4, ya depende de `gafira-doc` y `kurbo`), `gafira-edit` (`InsertNodes`, `InsertPage`, `InsertAsset`, `Transaction`), `gafira-engine` (`assets().import_bytes`), `gafira-platform` (`ImportedFiles`), `gafira-ui` (importar, Biblioteca), `gafira-i18n`.
- Specs 066 (marcos), 067 (importar del sistema), 068 (Biblioteca), 062 (fuentes).

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S126-01 | Leer páginas. | `pdf_info` da el número de páginas y el tamaño de cada una en px a 96 ppp (pt × 96/72, con su rotación); `pdf_page` lee una página y devuelve sus elementos de abajo arriba. Un PDF ilegible o cifrado es `VectorError::Unreadable`. |
| S126-02 | Texto en líneas. | Los glifos seguidos con la misma línea base (diferencia < 0,25 × tamaño) y un hueco menor que 0,8 × tamaño forman una línea; un hueco mayor que 0,15 × tamaño sin espacio escrito añade un espacio; un hueco mayor o un salto de línea base abre otra línea. |
| S126-03 | Líneas en cajas. | Líneas consecutivas del mismo tamaño (±10 %) y la misma fuente base, con un interlineado entre 0,9 y 1,8 × tamaño, constante (±15 %), que se solapan en horizontal y comparten borde izquierdo, derecho o centro, forman una caja de texto. Se unen con un espacio (sin espacio tras un guion final). La alineación es la del borde compartido (izquierda, derecha, centro; ambos bordes en todas menos la última, justificado). El interlineado se guarda como múltiplo del tamaño. Una caja de una línea crece a lo ancho (`AutoWidth`) y cada caja toma el alto de sus líneas maquetadas con las fuentes de Gafira, para que una fuente más ancha no parta palabras. Letras separadas por un hueco regular dan espaciado entre letras, no espacios. |
| S126-04 | Estilos por palabra. | Dentro de una caja, cada tramo con otra fuente, color, negrita o cursiva es un `Span` propio; tramos vecinos iguales se funden. |
| S126-05 | Fuentes. | El nombre PostScript sin prefijo de subconjunto (`ABCDEF+`) da la familia y el estilo (`-Bold`, `-Light`, `Italic`, `Oblique`; peso ≥ 600 es negrita). La familia se busca en la biblioteca y en las del sistema comparando sin espacios ni mayúsculas (`OpenSans` = «Open Sans»). Si no está: una fuente que solo dibujó símbolos (✦, •, →) entra como formas con el contorno de sus glifos; otra se sustituye por la familia de texto de la biblioteca del mismo tipo (palo seco, serif o manuscrita, por su nombre) que tenga todas las letras usadas y cuyo ancho de esas letras se parezca más al del PDF; las que faltan se avisan al importar. |
| S126-06 | Formas. | Cada trazado con relleno o contorno de color es una forma con su caja, su ruta en la caja unidad, su relleno y su contorno (ancho en px). Una línea recta recibe el alto de su contorno. Un relleno con un recorte que no es rectángulo y que lo cubre toma la ruta del recorte; un rectángulo con recortes rectangulares se recorta a su intersección; lo que queda fuera del recorte no se importa. La opacidad del color y la de los grupos se multiplican en la opacidad del elemento. |
| S126-07 | Fondo. | Un relleno sólido inicial que cubre toda la página (±1 px) es el color de fondo de la página, no una forma. |
| S126-08 | Imágenes. | Cada imagen es un `ImageNode` con su caja, recortada al recorte rectangular que la contiene; la máscara suave del PDF es su canal alfa; los píxeles se guardan como PNG en los recursos del proyecto. Una imagen girada se importa con su caja envolvente. |
| S126-09 | Límites. | Una página trae como mucho `MAX_SHAPES` (2000) elementos; lo que sobra se deja fuera y se avisa. Una ruta con más órdenes que `ShapePath::MAX_COMMANDS` se simplifica (como S66-10). |
| S126-10 | Añadir una página. | Importar un PDF de una página, o elegir una página en la Biblioteca, añade sus elementos a la página activa, escalados para caber y centrados, todos seleccionados, en un solo paso de deshacer. |
| S126-11 | Añadir todas. | «Aplicar N páginas» añade cada página del PDF como página nueva tras la activa, con su tamaño, su fondo y sus elementos, en un solo paso de deshacer. Importar un PDF de varias páginas con «Importar archivo…» o soltándolo hace lo mismo. |
| S126-12 | Biblioteca. | En «Diseños» un PDF importado como diseño muestra la miniatura de su primera página y, si tiene más de una, la insignia «1 de N»; al pasar el puntero la miniatura avanza de página cada segundo. Un clic abre su vista: nombre con flecha para volver, «Aplicar N páginas» y la rejilla de páginas; un clic en una página la añade (S126-10). En la Biblioteca un PDF siempre es un documento: un PDF que entró como marco por «Importar forma» también se añade desde ahí como diseño editable (regla de entrada). |

## TDD (lógica crítica: parsing de formato y geometría)

Primero en rojo, en `gafira-io-vector`:

1. `s126_02_glyphs_on_one_baseline_make_one_line`, `s126_02_a_wide_gap_splits_the_line`, `s126_02_a_gap_without_a_space_adds_one`.
2. `s126_03_lines_with_a_regular_leading_make_one_box`, `s126_03_a_different_size_starts_a_new_box`, `s126_03_alignment_from_the_shared_edge`.
3. `s126_04_runs_with_other_styles_become_spans`.
4. `s126_05_postscript_names_give_family_and_style`, `s126_05_unknown_family_falls_back_and_is_reported`.
5. `s126_06_rect_clipped_by_rect_is_the_intersection`, `s126_06_fill_under_a_shaped_clip_takes_the_clip`.

Integración (con PDF escritos en la propia prueba, sin archivos externos): `s126_01_pages_and_sizes`, `s126_07_full_page_fill_is_the_background`, `s126_08_image_with_soft_mask_keeps_alpha`, `s126_12_a_page_thumbnail`; en `gafira-ui`: `s126_10_pdf_pages_come_in_editable` (una página seleccionada en un paso, todas como páginas nuevas en un paso, desde la Biblioteca y recordadas).

## Evidencia

- `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (sin fallos), `cargo deny check` (advisories, bans, licenses, sources ok), los pasos de política de `ci.yml` (ARQ-07, V5, ARQ-06, V12, ARQ-107 ×2, V13, V14) y `tools/sync_agents.py --check`: en verde (2026-11-30).
- Pruebas: `gafira-io-vector` (`pdf_text`: S126-02 a S126-05; `pdf_page`: S126-05, S126-06; `tests/s126_pdf_import.rs`: S126-01, S126-02, S126-05, S126-07, S126-08, S126-12) y `gafira-ui` (`pdf_import`: S126-05, S126-07, S126-10; `editor`: `s126_10_pdf_pages_come_in_editable`, S126-10 a S126-12).
- Revisión a ojo con los PDF del titular, exportados por el renderizador de Gafira: el currículum de una página (firma manuscrita, «GUTIÉRREZ» espaciado, párrafos, barras de idioma, anillos, fotos recortadas, banda al 57 %, la estrella como forma) coincide con el render de poppler; el documento de 16 páginas entra como 16 páginas con fondo, banda, líneas y textos.

## Evidencia para cerrar

- Tests anteriores en verde y gates de `AGENTS.md`.
- Los dos PDF de prueba del titular importados y revisados a ojo: el currículum de una página (cajas de texto, barras, anillos, fotos) y el documento de 16 páginas («Aplicar 16 páginas»).
- Prueba del titular.

## Riesgos

- **Fuentes.** Sin la fuente original el texto ocupa otro ancho y una caja puede partir las líneas en otro sitio. Se mitiga dando a cada caja el ancho de su línea más larga más un 3 %, y avisando de las fuentes que faltan.
- **Agrupado aproximado.** El agrupado en cajas es una heurística: un PDF con texto colocado letra a letra o columnas muy juntas puede dar cajas distintas de las del diseño original.
- **Recortes.** Solo se resuelven los casos comunes (rectángulo recortado por rectángulo, relleno bajo un recorte con forma); otros recortes se ignoran y la forma sale entera.
- **Tamaño.** Una página con miles de trazados (un vectorizado) alcanza `MAX_SHAPES`.
