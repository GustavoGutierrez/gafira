# 148 — Editar la foto de un marco como una imagen

> **Estado:** in-progress — 2026-12-20 — Pedido por el titular; alcance aprobado el 2026-12-20. En curso en `feat/148-efectos-en-marcos`.

## Objetivo

Que la foto de un marco se edite igual que una imagen suelta: ajustes, zonas, filtros, estilos de dibujo e impresión, mejorar, quitar fondo y borrador mágico. Hoy «Editar imagen» solo aparece para imágenes y, al soltar una imagen editada en un marco, sus efectos se pierden (specs 084, 085 y 066).

## Alcance / no alcance

Alcance:

- «Editar imagen» en la barra de contexto y en el inspector de un marco con foto, con el mismo panel que una imagen.
- Los efectos viven en el marco: `photo_edit` (lo que se puede restaurar, spec 084) y `photo_look` (el aspecto, spec 085), los dos opcionales y aditivos al esquema 1.
- Se ven en el lienzo y en PNG, PDF, SVG y PPTX.
- Al reemplazar la foto se conservan ajustes, filtros y estilos; se descartan mejorar, quitar fondo y borrador mágico, que eran de la foto anterior. Al quitar la foto se descarta todo.
- Una imagen con efectos que se suelta en un marco los conserva.

No alcance:

- «Recortar» (spec 088): el marco tiene su propio encuadre.
- La sombra de imagen del aspecto: el marco la cortaría; las sombras van en «Efectos» (spec 121).
- Acabados de nodo (spec 117–121, 129) y «Contorno de personas» (spec 125) sobre marcos.

## Dependencias y supuestos

- Marcos (spec 066, FD-18, D-107), editar imagen (085), mejorar y quitar fondo (084), borrador mágico (086), estilos de dibujo e impresión (137–139).
- El aspecto se hornea con el mismo camino que una imagen: `ImageNode::shown()` como clave y `decode_image` en la exportación.
- `natural` sigue siendo el tamaño de la foto para el encaje, aunque «Mejorar» cambie los píxeles.

## Requisitos

| ID | Requisito |
| --- | --- |
| S148-01 | **Modelo.** `FrameNode` lleva `photo_edit: Option<ImageEdit>` y `photo_look: Option<Box<ImageLook>>`, omitidos al escribir si están vacíos. `FrameNode::photo()` da la foto como `ImageNode` (sin recorte ni sombra); `with_photo(&ImageNode)` la vuelve a guardar sin tocar `natural` ni el encuadre. |
| S148-02 | **Validación.** Un marco sin foto no tiene efectos; el aspecto es válido; todos los recursos de `photo_edit` y de las zonas están en la tabla. |
| S148-03 | **Comando.** `Property::FramePhoto` pone foto, `photo_edit` y `photo_look` en un paso de deshacer. |
| S148-04 | **Reemplazar y quitar.** Reemplazar conserva `photo_look` y quita `photo_edit`; quitar la foto quita los dos; soltar una imagen pasa su edición y su aspecto (sin recorte ni sombra). |
| S148-05 | **Render.** El lienzo, el grafo de render (PNG, PDF, SVG) y PPTX dibujan la foto con su aspecto. |
| S148-06 | **Panel.** Un marco con foto muestra «Editar imagen» en la barra de contexto, en la barra sobre la selección y en el inspector; el panel oculta «Recortar», la sombra, «Contorno de personas» y «Acabados». Las zonas y el borrador mágico se pintan sobre la foto entera, donde se ve en el marco. |

## Criterios de aceptación

- Un marco con foto abre «Editar imagen» y los cambios se ven en el lienzo y al exportar.
- Deshacer devuelve cada cambio en un paso.
- Un `.gaf` sin efectos en marcos se escribe igual que antes.

## Casos TDD

- `s148_01_*` en `crates/gafira-doc/tests/frame.rs`: ida y vuelta, `photo()` y `with_photo()`.
- `s148_02_*`: rechazo de efectos sin foto, aspecto inválido y recurso ausente.
- `s148_03_*` en `crates/gafira-edit/src/set_property.rs`; `s148_04_*` en `crates/gafira-doc/tests/frame.rs`.
- `s148_05_*` en `crates/gafira-render-cpu/tests/frames.rs`: la foto se dibuja con los píxeles de su aspecto.
- Integración: `s148_the_photo_of_a_frame_is_edited_like_an_image` en `crates/gafira-ui/src/editor.rs`.

## Evidencia esperada

Pruebas `s148_*` en verde, gates de `AGENTS.md`, prueba en la app real y la del titular.

## Riesgos y decisiones abiertas

- Creación en lote (spec 143): al cambiar la foto por fila se conserva el aspecto y se quita la edición, como al reemplazar.
