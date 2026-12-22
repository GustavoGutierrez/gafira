# 159 — Pixelado

> **Estado:** in-progress — 2026-12-22 — Implementada en `feat/156-exportar-por-guias`; falta la prueba del titular.

## Objetivo

Convertir una foto en píxeles grandes, luces, mosaico o arte retro con un clic.

## Alcance / no alcance

Alcance: imágenes y fotos de los marcos (spec 148), en «Editar imagen», junto a «Estilos de dibujo».

No alcance: formas y textos; pixelar solo una zona.

## Dependencias

- Aspecto de la imagen (`ImageLook`, spec 085) y su orden; anclaje a la foto (spec 137).

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S159-01 | **Modelo.** `ImagePixelate`: figura (cuadrado, círculo, rombo, hexágono), tamaño como parte del lado largo, separación, fondo, número de colores, tramado e intensidad. Solo se escribe si existe | Rangos validados |
| S159-02 | Cada celda toma el color medio de lo que cubre, en luz lineal y pesado por la opacidad | Una foto de un color no cambia; lo transparente no oscurece |
| S159-03 | Las celdas dependen de la foto, no de la resolución | La vista previa y la exportación muestran las mismas celdas |
| S159-04 | Con colores limitados la foto usa como mucho esa cantidad; el tramado es siempre el mismo | 2–64 colores contados |
| S159-05 | Va después de los ajustes, el estilo de dibujo y el filtro, y antes de la sombra | Orden fijo |
| S159-06 | **Panel.** Clásico, Luces, Mosaico, Panal y Retro, con miniatura de la propia foto; ajustes a la vista | Un clic lo pone |

## TDD

- `s159_01_*` en `gafira-doc`; `s159_02_*` a `s159_05_*` en `gafira-raster`.

## Evidencia esperada

Pruebas `s159_*` en verde, gates de `AGENTS.md`, revisión en la app y la del titular.

2026-12-22: `cargo test --workspace --locked --no-fail-fast` 4518 pruebas en verde; clippy con `-D warnings`, `cargo fmt --check`, testkit con `ports` y los pasos de política de `ci.yml`, limpios. Revisado en la app.

## Riesgos y decisiones abiertas

- Las celdas del borde de una foto recortada promedian solo lo que queda dentro.
