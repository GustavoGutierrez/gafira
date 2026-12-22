# 160 — Fusión de imágenes

> **Estado:** in-progress — 2026-12-22 — Implementada en `feat/156-exportar-por-guias`; falta la prueba del titular.

## Objetivo

Mezclar una imagen con lo que tiene debajo: que se desvanezca en una dirección, alrededor de un círculo o donde pase el pincel, y que sus colores se combinen.

## Alcance / no alcance

Alcance: imágenes, formas y textos; lienzo y exportaciones. La imagen original no cambia.

No alcance: marcos y collages (spec 150); fusionar un grupo como una sola pieza.

## Dependencias

- Acabados (spec 117), asas del desenfoque progresivo (spec 129), modos de fusión (`BlendMode`, ya en el modelo y el renderizador, sin interfaz).

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S160-01 | **Modelo.** `FusionFinish`: lineal, radial o pincel; puntos en la caja del elemento, suavidad, invertir y trazos. Solo se escribe si existe | Rangos y cantidad de trazos validados |
| S160-02 | **Lineal**: entera en un extremo, nada en el otro. **Radial**: entera en el centro y nada fuera del círculo | Transición sin escalones; «Invertir» da el complemento |
| S160-03 | **Pincel**: oculta o recupera con tamaño, dureza y fuerza, también encima de un lineal o un radial | Recuperar del todo devuelve los píxeles |
| S160-04 | La sombra y el reflejo se desvanecen con el elemento | Sin sombra donde no hay imagen |
| S160-05 | **Lienzo.** Al elegir Lineal o Radial aparecen sus asas sobre la imagen; al elegir Pincel se pinta encima | Un arrastre o un trazo es un paso de deshacer |
| S160-06 | **Modos.** Los 16 modos con nombre y una frase de para qué sirven, y la opacidad | El lienzo muestra lo mismo que la exportación |
| S160-07 | El lienzo muestra la mezcla con lo que hay debajo mientras se mueve | Sin bordes dobles en las zonas a medias |

## TDD

- `s160_01_*` en `gafira-doc`; `s160_02_*` a `s160_04_*` en `gafira-raster`; `s160_06_*` y `s160_07_*` en `gafira-ui` y los exportadores.

## Evidencia esperada

Pruebas `s160_*` en verde, gates de `AGENTS.md`, revisión en la app y la del titular.

2026-12-22: `cargo test --workspace --locked --no-fail-fast` 4518 pruebas en verde; clippy con `-D warnings`, `cargo fmt --check`, testkit con `ports` y los pasos de política de `ci.yml`, limpios. Revisado en la app.

## Riesgos y decisiones abiertas

- El contorno (spec 123) se dibuja después de los efectos y no se desvanece.
- La exportación a PowerPoint no lleva ni el desvanecido ni los modos.
- En SVG y PDF una página con un desvanecido sale como imagen; los modos solos siguen siendo vectores.
