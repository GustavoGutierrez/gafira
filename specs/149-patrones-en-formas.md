# 149 — Rellenar formas con patrones

> **Estado:** in-progress — 2026-12-20 — Pedido por el titular. Construida en `feat/149-patrones-en-formas`; gates verdes. Queda en curso hasta que el titular la pruebe.

## Objetivo

Que una forma se rellene, además de con color sólido o degradado, con los patrones del fondo de página (spec 069): puntos, cuadrícula, rayas, cuadros, zigzag, cruces, ladrillos, hexágonos, isométrico, rombos, triángulos y los demás. El patrón se pinta con un color sólido o con un degradado, sobre el relleno de la forma.

## Alcance / no alcance

Alcance:

- Formas (rectángulo, elipse y trazados), con o sin texto dentro.
- «Patrón» junto a «Color sólido» y «Degradado» en el relleno del inspector: rejilla de los 14 patrones, color o degradado del patrón, tamaño y el relleno de debajo («Fondo del patrón»: sólido, degradado o ninguno).
- Se ve en el lienzo y en PNG, PDF, SVG y PPTX.

No alcance:

- Patrones en textos, líneas, contornos y marcos.
- Patrones nuevos, girar el patrón o moverlo dentro de la forma.
- Un rol de tema para el color del patrón (spec 136): los temas cambian el fondo, no el patrón.

## Dependencias y supuestos

- Patrones de fondo (spec 069): `PatternKind` y `gafira_raster::pattern_path`.
- Degradados (spec 063) y el selector sólido/degradado (spec 147).
- El grafo de render ya tiene capas y recortes (`PushLayer`, `ClipPath`); PDF y SVG los exportan como vectores.

## Requisitos

| ID | Requisito |
| --- | --- |
| S149-01 | **Modelo.** `ShapeNode.pattern: Option<ShapePattern>`, omitido al escribir si no hay. `ShapePattern { kind, color, gradient, cell }`: el degradado pinta el patrón en lugar del color; `cell` es el tamaño de una celda en px de la forma, de 4 a 256 (32 si falta). Un archivo sin patrones se escribe igual que antes. |
| S149-02 | **Validación.** Color finito, degradado válido y celda dentro del rango. |
| S149-03 | **Comando.** `Property::Pattern` pone o quita el patrón en un paso de deshacer. |
| S149-04 | **Render.** El patrón se dibuja sobre el relleno, recortado a la forma, bajo el contorno y el texto. Una forma con solo patrón dibuja solo el patrón. La celda dibujada crece si hiciera falta para no pasar de 4096 celdas por forma. |
| S149-05 | **Salidas.** Lienzo, PNG, PDF y SVG (vectoriales) y PPTX (`pattFill` con el primer color del degradado si lo hay). |
| S149-06 | **Panel.** «Patrón» en el relleno del inspector, con la rejilla de patrones, el color o degradado del patrón, el tamaño y el fondo. Elegir «Color sólido» o «Degradado» quita el patrón. |

## Criterios de aceptación

- Una forma con patrón se ve igual en el lienzo y en cada exportación.
- Deshacer devuelve cada cambio en un paso.
- Copiar estilo lleva el patrón.

## Casos TDD

- `s149_01_*`, `s149_02_*` en `crates/gafira-doc`: ida y vuelta, archivo sin patrones igual, validación, celda dibujada.
- `s149_03_*` en `crates/gafira-edit/src/set_property.rs`.
- `s149_04_*` en `crates/gafira-render-cpu`: píxeles del patrón dentro de la forma y nada fuera.

## Evidencia esperada

Pruebas `s149_*` en verde, gates de `AGENTS.md`, prueba en la app real y la del titular.

## Riesgos y decisiones abiertas

- Archivos PDF y SVG pesados con celdas pequeñas en formas grandes: por eso el tope de 4096 celdas.
- PPTX solo tiene patrones de dos colores: un degradado sale con su primer color.

## Notas de implementación

- `ShapeNode.pattern: Option<Box<ShapePattern>>`: en caja para no agrandar `NodeKind`. `ShapePattern` vive en `background.rs` junto a `PatternKind`.
- Render: tras el relleno, `PushLayer`, el trazado de `gafira_raster::pattern_path` en color o degradado sobre la caja de la forma, `ClipPath` del contorno y `PopLayer`; el contorno y el texto van encima.
- Lienzo: la forma con patrón se dibuja como textura (`textured`) y el patrón se recorta con una máscara de tiny-skia.
- Al elegir «Patrón» en una forma sin relleno se le pone blanco debajo; «Color sólido» y «Degradado» quitan el patrón.
- Pruebas: además de las de arriba, `s149_06_the_pattern_is_put_and_taken_off` (editor) y `s149_the_pattern_goes_with_the_style` (copiar estilo).
