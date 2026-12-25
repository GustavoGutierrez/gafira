# 174 — Guardar en una marca lo que hay en el lienzo

> **Estado:** in-progress — 2026-12-25 — implementada y probada en Linux; falta la aceptación del titular.

## Objetivo

Una persona crea algo en el lienzo (una forma, un sello, un texto, una foto retocada) y lo guarda en su marca con el clic derecho, sin exportarlo ni volver a subirlo.

## Alcance / no alcance

- «Guardar en una marca…» en el clic derecho de un elemento, en el menú de Capas, en Edición y con Alt+Mayús+B, que se puede cambiar.
- Un diálogo pide la marca (la que está en uso, por defecto), dónde guardarlo (Elementos gráficos, Iconos, Fotos o Logos) y el nombre. Varios elementos seleccionados se guardan juntos, como uno.
- Fuera de alcance: guardar el movimiento de una animación (se guarda su vista fija) y mantener el elemento editable como en el diseño (para eso está «Guardar como diagrama…» o la plantilla de marca).

## Dependencias

Spec 093 (`BrandStore`), spec 164 (`ExportDesk`) y «Copiar como imagen».

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S174-01 | Vector. | Lo que tiene forma vectorial se guarda como SVG, solo, sin la página ni su fondo, y con las letras en trazos. |
| S174-02 | Imagen. | Las fotos, y lo que no se puede expresar en vectores, se guardan como PNG con transparencia, con los píxeles que tiene la imagen original y no los del tamaño en la página. Se propone «Fotos» para imágenes y marcos. |
| S174-03 | Destino. | Va a la marca y a la sección elegidas y aparece al momento en el panel Marca; el diseño no cambia. |
| S174-04 | Primera marca. | Sin marcas, el mismo diálogo pide el nombre y la crea. |
| S174-05 | Nombre. | Se propone el del elemento o el del archivo de la imagen, en una línea; cualquier nombre es válido como archivo en los tres sistemas. |
| S174-06 | Teclas bajo un diálogo. | Con un diálogo abierto, ni Supr ni Esc ni las teclas de herramienta actúan sobre el diseño de detrás. |

## Diseño

`brand_save.rs` pone la selección en una página de su tamaño (`picture::selection_document`) y dibuja el archivo en un hilo con `ExportDesk::files` (SVG en memoria) o `picture_document` (PNG). Un SVG que solo envuelve píxeles se descarta y se guarda el PNG. El archivo entra en la marca por `BrandStore::add_file`.

## Evidencia

- `cargo test -p gafira-ui s174`: `s174_01`, `s174_02`, `s174_04` y `s174_05`. S174-03 se comprueba en `s174_01`.
- En pantalla, en Linux: guardar una elipse creando la primera marca, un texto como icono, ver ambos en el panel Marca y volver a insertarlos; Supr con el diálogo abierto no borra (S174-06).
