# 113 — Redimensionar una selección múltiple sin agrupar

> **Estado:** in-progress — 2026-11-28 — S113-01..04 con pruebas (`git grep s113_`); puertas del workspace en verde; pendiente de que el titular lo pruebe en la app.

## Objetivo

Con varios elementos seleccionados, la caja que los une muestra tiradores y arrastrarlos agranda o encoge el conjunto entero, como si fuera un grupo (043), sin tener que agrupar antes. La 047 dejó fuera «redimensionar la caja de una selección múltiple»; esta spec lo añade.

## Alcance / no alcance

Alcance:

- Con dos o más elementos seleccionados en el lienzo, ninguno bloqueado, se dibuja la caja que los une (la de `magnet::selection_box`: alineada a los ejes, lo girado por la caja de su contorno girado) con los 8 tiradores de la 022. Cada elemento sigue con su propio contorno.
- Arrastrar un tirador de esa caja redimensiona la caja con las mismas reglas que un elemento suelto: una esquina conserva la proporción (D-89, 045), `Shift` la libera, `Alt` redimensiona desde el centro (D-90, 047), `Ctrl` suelta el Imán (044), ningún lado baja de 1 px y no se voltea.
- Cada elemento sigue a la caja como los hijos de un grupo (`Change::Frame`, 043): su centro se escala respecto de la caja y su ancho y alto por eje; lo girado conserva el giro; un grupo seleccionado escala todo lo que tiene debajo.
- Una esquina escala las letras de todos los textos y formas con texto de la selección por un mismo factor, con el tope de `textbox::corner_factor` (regla del titular para grupos).
- El Imán engancha los bordes que arrastra el tirador de la caja (la caja es recta), con su guía.
- El cursor de redimensionar y la etiqueta de tamaño (045) se muestran sobre la caja.
- Todo el arrastre es un solo paso de deshacer (040).

No alcance:

- Girar la selección múltiple con el asa de giro (no hay asa en la caja).
- Escalar el grosor del trazo o el radio de las esquinas (los grupos tampoco lo hacen hoy).
- Una selección con algún elemento bloqueado: no muestra tiradores de caja (D-91); se mueve como hoy.
- Elementos de páginas distintas (la selección es de una sola página).

## Dependencias

- Specs 022, 040, 041, 043, 044, 045, 047; D-89, D-90, D-91.
- Solo `gafira-ui`; reutiliza `SetProperty` y `Transaction`, sin comando nuevo (V14 sin cambios). Sin crates, dependencias ni cambio de formato.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S113-01 | La caja de varios escala a cada uno como un grupo. | `group::framed` con dos rectángulos sueltos y un grupo: cada centro se escala respecto de la caja, los tamaños por eje, lo girado conserva su giro y el grupo arrastra a sus hijos. |
| S113-02 | Las letras de toda la selección, por un factor. | Los tres textos de una combinación de fuentes seleccionados (no el grupo): una esquina escala el tamaño de las letras de todos por el mismo factor (`group::scaled_letters_of`). |
| S113-03 | Por el editor. | El cuadrado (360, 360, 360 × 360) y la elipse (760, 360, 360 × 360) seleccionados: la esquina abajo-derecha (+380, 0) sin Imán da la caja 1140 × 540; el cuadrado 540 × 540 en (360, 360) y la elipse 540 × 540 en (960, 360), en un paso de deshacer; `Shift` libera la proporción; `Alt` crece desde el centro de la caja; el lado derecho engancha con el Imán y deja la guía. |
| S113-04 | Tiradores y bloqueo. | Con la selección múltiple, el fotograma muestra el cursor de redimensionar mientras se arrastra un tirador de la caja; con un elemento bloqueado en la selección, un tirador pedido no redimensiona. |

## TDD

Casos que fallaron primero, los 4 por la razón esperada: S113-01 en `group::tests` con `framed` vacío (0 nodos en vez de 4); S113-02/03/04 en `editor::tests` porque el tirador se descartaba con más de un elemento (el arrastre movía en vez de redimensionar, sin cursor de redimensionar). Tras implementarlos pasaron sin tocar las aserciones (salvo una tolerancia de coma flotante en la de `Shift`).

`s40_05` usaba un tirador pedido con dos elementos para probar que «mueve en vez de redimensionar»; esa regla es la que cambia esta spec, así que ahora prueba el movimiento con un arrastre del cuerpo.

## Evidencia esperada

`cargo test -p gafira-ui --locked` con `git grep s113_`; puertas de `AGENTS.md`.

Registro 2026-11-28: `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` y `python3 tools/sync_agents.py --check` sin fallos; `gafira-ui` 520 tests.

## Riesgos

- Lo girado bajo una escala desigual conserva el giro y su caja cambia algo (lo mismo que en un grupo, `group.rs`).
- Un texto de ancho automático estirado por un lado se comporta como dentro de un grupo.
