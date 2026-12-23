# 166 — Ecuaciones

> **Estado:** in-progress — 2026-12-23 — Implementada en `develop`; falta la prueba del titular.

## Objetivo

Poner fórmulas de matemáticas y ciencias en un diseño y cambiarlas sin saber LaTeX y sin que se descoloquen.

## Alcance / no alcance

- Categoría «Ecuaciones» en Elementos, con fórmulas por materia, y un editor que las cambia parte por parte.
- No entra: resolver o comprobar las fórmulas, reconocerlas desde una imagen ni ponerlas dentro de una línea de texto.

## Dependencias

- Crates `ratex-parser`, `ratex-layout`, `ratex-types` y `ratex-katex-fonts` 0.1.16 (MIT; fuentes KaTeX, OFL 1.1), registrados en `THIRD_PARTY_NOTICES.md`.
- Catálogo propio: `assets/equations/equations.json`.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S166-01 | **Dibujo.** Una ecuación es una sola forma vectorial, con cinco letras (clásica, recta, sin remates, negrita, máquina de escribir) y recuadro opcional | Admite color, degradado, contorno, efectos y todos los formatos de exportación como cualquier forma; las funciones siguen la letra elegida |
| S166-02 | **Guardar y cambiar.** El documento guarda la fórmula junto a la forma | Al cambiarla, las letras conservan su tamaño y la forma su centro; un paso de deshacer |
| S166-03 | **Partes.** Cada número, letra, signo y función de la ecuación se puede elegir con un clic | Toda fórmula del catálogo tiene un lugar para cada parte |
| S166-04 | **Escritura sencilla.** «x^2», «2x/3», «sqrt(x)» o «pi» se convierten al escribir | Lo que no se entiende se dice y no cambia la ecuación |
| S166-05 | **Catálogo.** 121 fórmulas en once grupos, en español e inglés, más las que son para rellenar | Todas se dibujan en los dos idiomas |
| S166-06 | **Buscar y añadir.** Por nombre, materia o uso; un clic la añade y un arrastre la suelta donde se quiera | «pitagoras» encuentra el teorema sin tilde |
| S166-07 | **Estructuras.** Fracción, potencia, subíndice, raíz, paréntesis, suma, integral, y añadir antes o después | Rodean la parte elegida, o toda la ecuación, y dejan elegido el primer hueco |
| S166-08 | **Abrir el editor.** Doble clic en cualquier punto de la caja de la ecuación, o «Editar ecuación» en la barra rápida y en Propiedades | El hueco entre letras responde al clic; Escape o «Cancelar» no cambian nada |

## TDD

`git grep s166_`: contorno, letras, errores, partes y lugares, reemplazo, escritura sencilla, catálogo, búsqueda, estructuras, tamaño al cambiar, guardado y deshacer.

## Evidencia esperada

Pruebas `s166_*`, puertas de `AGENTS.md`, revisión en la app y prueba del titular.

## Riesgos y decisiones abiertas

- Las letras matemáticas solo cubren el alfabeto latino, el griego y los signos habituales; otra letra da un aviso.
- En PowerPoint la ecuación llega como forma, no como ecuación editable de Office.
- Si se modifica el trazado con la herramienta de nodos, volver a editar la fórmula lo dibuja de nuevo.
