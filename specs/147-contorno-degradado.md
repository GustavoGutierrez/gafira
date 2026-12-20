# 147 — Contorno con degradado

> **Estado:** in-progress — 2026-12-19 — implementada y publicada en 2.0.0, falta la aceptación del titular en la app: modelo, validación, propiedad de edición, render (PNG, PDF, SVG), lienzo y panel «Sólido / Degradado» con los degradados predefinidos en contornos y líneas; pruebas `s147_01`…`s147_06` en verde. Pendiente: «Copiar estilo» no copia aún el degradado del contorno, el control en la barra contextual, y PPTX escribe el color sólido del contorno.

## Objetivo

El contorno de una forma, de una línea y de lo dibujado con las herramientas de forma, pluma o dibujo puede llevar un degradado en vez de un color sólido. Se elige igual que el degradado del relleno: con la misma lista de degradados predefinidos y el mismo editor de paradas.

## Alcance / no alcance

Alcance:

- Formas (`ShapeNode`, con cualquier geometría, también los trazados de pluma y de las herramientas de dibujo) y líneas (`LineNode`).
- En el panel y en la barra contextual, el control del contorno ofrece «Sólido» o «Degradado»; el degradado usa la lista predefinida («Colores degradados predeterminados» y «Ver todo») y el editor de paradas del relleno.
- El degradado se reparte sobre la caja del elemento, como el del relleno, y sigue el giro del elemento.
- Lienzo, PNG/JPEG/WebP/AVIF, PDF y SVG lo dibujan; el resto de exportadores dibuja el primer color del degradado.
- Deshacer en un paso; las guías de estilo («Copiar estilo») lo copian.

No alcance: degradado a lo largo del trazo (de un extremo al otro del camino), contornos de marcos de fotos y de tablas, degradado en las marcas de los extremos distinto del contorno.

## Dependencias

- `gafira_doc::Gradient` (spec 063) y su validación `Gradient::problem`.
- `ShapeStroke` (spec 038 y 128) sigue siendo `Copy`: el degradado va en un campo aparte, `stroke_gradient`, junto al contorno, como `gradient` junto a `fill`.
- `gafira_edit::SetProperty` y la prueba de propiedades V14.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S147-01 | `ShapeNode` y `LineNode` tienen `stroke_gradient: Option<Gradient>`, escrito solo cuando existe; un documento sin él carga igual y guarda los mismos bytes. | Prueba de ida y vuelta con y sin degradado; JSON antiguo sin el campo. |
| S147-02 | La validación del documento rechaza un degradado de contorno inválido como el del relleno. | Un degradado con una sola parada no valida. |
| S147-03 | Una propiedad de edición pone o quita el degradado del contorno en un paso de deshacer, en formas y líneas. | Prueba del comando y estrategia en la prueba de propiedades V14. |
| S147-04 | El render pinta el contorno con el degradado sobre la caja del elemento; sin contorno (ancho 0 o sin contorno) no pinta nada. | Píxeles de un rectángulo con contorno de rojo a azul: rojo a la izquierda y azul a la derecha del borde. |
| S147-05 | PDF y SVG escriben el contorno con degradado. | El SVG pinta las áreas del contorno con `fill="url(#…)"` (el contorno ya se dibuja como áreas); el PDF las dibuja con un sombreado. |
| S147-06 | Interfaz: «Sólido / Degradado» en el contorno del panel y de la barra contextual, con la lista de degradados predefinidos y el editor de paradas. | Capturas del panel y de una forma con el contorno degradado. |

## TDD

Casos que deben fallar primero:

1. `s147_01`: ida y vuelta serde con y sin `stroke_gradient`.
2. `s147_02`: validación de un degradado de contorno inválido.
3. `s147_03`: el comando y deshacer.
4. `s147_04`: píxeles del contorno degradado.
5. `s147_05`: el SVG del contorno degradado.

## Evidencia esperada

- Pruebas `s147_*` en verde; gates de `AGENTS.md`.
- Capturas del control del contorno y de una forma con contorno degradado.

## Riesgos y decisiones abiertas

- **Caja del degradado:** se usa la caja del elemento, como el relleno, para que relleno y contorno con el mismo degradado coincidan.
- **Exportadores sin degradado en el trazo (PPTX y otros):** usan el primer color; se anota como limitación si no se puede escribir.
