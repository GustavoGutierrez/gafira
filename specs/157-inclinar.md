# 157 — Inclinar imágenes, formas y marcos

> **Estado:** in-progress — 2026-12-22 — Implementada en `feat/156-exportar-por-guias`; falta la prueba del titular.

## Objetivo

Dar sensación de perspectiva a una imagen, una forma, un texto o un marco inclinándolo en horizontal y en vertical, sin saber de diseño: un deslizador o un clic.

## Alcance / no alcance

Alcance: imágenes, formas, textos y marcos (con su foto); lienzo y todas las exportaciones.

No alcance: la perspectiva de cuatro esquinas con punto de fuga (una inclinación conserva los lados paralelos), y los grupos: se inclina cada elemento.

## Dependencias

- `Placement` ya guarda una inclinación horizontal (`skew`) sin interfaz; giro y volteo (spec 041); asas (specs 045, 047).

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S157-01 | **Modelo.** `Placement.skew_y`, en grados, se suma a `skew`. Solo se escribe si no es 0 | Un archivo anterior se abre igual y se guarda con los mismos bytes |
| S157-02 | La transformación conserva el centro y el área; ninguna combinación aplasta el elemento | Determinante ±1 en todo el rango |
| S157-03 | Voltear refleja también las dos inclinaciones | Voltear dos veces deja el elemento como estaba |
| S157-04 | **Panel.** Icono «Inclinar» en la barra de la selección: cuatro ajustes rápidos, horizontal y vertical de −60° a 60° y «Enderezar» | Un arrastre es un paso de deshacer; con varios elementos cambia todos en un paso |
| S157-05 | **Lienzo.** Ctrl + Mayús y arrastrar un asa lateral inclina: arriba y abajo en horizontal, izquierda y derecha en vertical | El borde sigue al puntero y el centro no se mueve |
| S157-06 | Selección, imán, recorte y exportaciones siguen la forma inclinada | PNG, SVG y PDF iguales al lienzo |

## TDD

- `s157_01_*`, `s157_02_*` en `gafira-doc`; rango en `gafira-edit`.
- `s157_03_*`, `s157_05_*` en `gafira-ui`.

## Evidencia esperada

Pruebas `s157_*` en verde, gates de `AGENTS.md`, revisión en la app y la del titular.

2026-12-22: `cargo test --workspace --locked --no-fail-fast` 4518 pruebas en verde; clippy con `-D warnings`, `cargo fmt --check`, testkit con `ports` y los pasos de política de `ci.yml`, limpios. Revisado en la app.

## Riesgos y decisiones abiertas

- La exportación a PowerPoint escribe la caja, el giro y los volteos: la inclinación se pierde. PNG, JPEG, WebP, AVIF, SVG y PDF la conservan.
- El arrastre con Ctrl + Mayús se comprobó con pruebas, no a mano en la app.
