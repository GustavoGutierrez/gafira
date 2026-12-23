# 158 — Reflejos

> **Estado:** in-progress — 2026-12-22 — Implementada en `feat/156-exportar-por-guias`; falta la prueba del titular.

## Objetivo

Poner un reflejo a una imagen (con fondo o recortada), una forma o un texto con un clic, y ajustarlo con pocos controles.

## Alcance / no alcance

Alcance: un efecto más de «Efectos» y de «Editar imagen», no destructivo, en el lienzo y en todas las exportaciones.

No alcance: marcos y collages, que reciben los efectos con la spec 150; reflejar otros objetos de la página.

## Dependencias

- Acabados (spec 117) y su orden; desenfoque (spec 129).

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S158-01 | **Modelo.** `ReflectionFinish`: lado (abajo, arriba, izquierda, derecha), largo 5–100 %, opacidad, desvanecido, separación, desenfoque y ondas. Solo se escribe si existe | Valores fuera de rango o no finitos se rechazan |
| S158-02 | El reflejo nace donde termina lo **visible**, no en el borde de la caja | Un PNG transparente con aire abajo toca su reflejo |
| S158-03 | Se dibuja detrás del elemento y pierde fuerza al alejarse; el elemento no cambia | Píxeles del elemento idénticos |
| S158-04 | «Abajo» es abajo en la página aunque el elemento esté volteado; en uno inclinado el reflejo sigue su borde | Volteado en vertical, el reflejo sigue abajo |
| S158-05 | Las baldosas de la página dan los mismos píxeles que el dibujo entero | Sin costuras |
| S158-06 | **Panel.** Cuatro estilos: Suelo brillante, Suave, Agua y Espejo; y sus ajustes | Un clic lo pone, «Ninguno» lo quita |
| S158-07 | **Sin espera.** Un reflejo se dibuja de una vez, no una vez por baldosa; mientras se hace el siguiente se ve el último, que sigue al elemento | Foto de 1000 × 750 en menos de 0,2 s; al girar o ajustar, el reflejo no desaparece |

## TDD

- `s158_01_*` en `gafira-doc`; `s158_02_*` a `s158_05_*` en `gafira-raster` y `gafira-render-cpu`.

## Evidencia esperada

Pruebas `s158_*` en verde, gates de `AGENTS.md`, revisión en la app y la del titular.

2026-12-22: `cargo test --workspace --locked --no-fail-fast` 4518 pruebas en verde; clippy con `-D warnings`, `cargo fmt --check`, testkit con `ports` y los pasos de política de `ci.yml`, limpios. Revisado en la app.

2026-12-23 (S158-07, aviso del titular): foto de 3000 × 2250 dibujada a 1000 × 750, en release: suelo 6,4 s → 0,08 s, suave 9,5 s → 0,14 s, agua 8,9 s → 0,12 s, espejo 6,4 s → 0,06 s; los mismos píxeles, bit a bit.

## Riesgos y decisiones abiertas

- El reflejo necesita ver el elemento entero: por encima de 8 millones de píxeles se dibuja en piezas de 2048 px, y tarda más.
- La exportación a PowerPoint no lleva los efectos, tampoco el reflejo.
- En SVG y PDF una página con reflejo sale como imagen.
- Un elemento que se sale de la página refleja solo su parte visible.
- El contorno (spec 123) se dibuja después de los efectos y no se refleja.
