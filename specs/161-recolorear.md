# 161 — Recolorear imágenes

> **Estado:** in-progress — 2026-12-22 — Implementada en `feat/156-exportar-por-guias`; falta la prueba del titular.

## Objetivo

Cambiar los colores de una foto por los de una paleta, para que combine con la marca o con el diseño, en un clic y sin tocar el archivo original.

## Alcance / no alcance

Alcance: una herramienta de «Editar imagen», no destructiva, con estilos listos y una paleta propia de 1 a 8 colores.

No alcance: cambiar un solo color de la foto y dejar los demás.

## Dependencias

- Aspecto de una imagen (spec 085), estilos de dibujo (137), pixelado (159) y el selector de color.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S161-01 | **Modelo.** `ImageRecolor`: colores, invertir, exactos, luces y sombras, e intensidad. Solo se escribe si existe | Rangos y cantidad de colores validados; un archivo anterior se guarda igual |
| S161-02 | La luz de cada píxel elige su color entre los de la paleta, del más oscuro al más claro, sin importar el orden en que se eligieron | Negro da el más oscuro y blanco el más claro; blanco y negro da grises |
| S161-03 | «Invertir» cambia lo claro por lo oscuro | Negro da el más claro |
| S161-04 | «Colores exactos»: cada zona plana queda en un color de la paleta, sin mezclas | Un gráfico de 3 colores planos con 3 colores los toma tal cual; una foto conserva sus negros, blancos y pliegues según «Luces y sombras» |
| S161-05 | La transparencia no cambia; con un solo color la foto conserva sus luces y sombras | Alfa idéntico |
| S161-06 | Va después del filtro y antes del pixelado y la sombra | Orden fijo |
| S161-07 | **Panel.** Estilos de uno, dos, tres y más colores con miniatura de la propia foto; añadir, cambiar y quitar colores; se ve al instante | Un clic lo pone, «Ninguno» lo quita |

## TDD

- `s161_01_*` en `gafira-doc`; `s161_02_*` a `s161_06_*` en `gafira-raster`; `s161_07_*` en `gafira-ui`.

## Evidencia esperada

Pruebas `s161_*` en verde, gates de `AGENTS.md`, revisión en la app y la del titular.

2026-12-22: `cargo test --workspace --locked --no-fail-fast` 4518 pruebas en verde; clippy con `-D warnings`, `cargo fmt --check`, testkit con `ports` y los pasos de política de `ci.yml`, limpios. Revisado en la app.

## Riesgos y decisiones abiertas

- Los colores se ordenan solos de oscuro a claro: no hace falta arrastrarlos.
- La exportación a PowerPoint lleva la foto ya recoloreada, como los filtros.
