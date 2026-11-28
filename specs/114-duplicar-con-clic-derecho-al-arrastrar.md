# 114 — Duplicar con clic derecho mientras se arrastra

> **Estado:** in-progress — 2026-11-28 — S114-01/02 con pruebas (`git grep s114_`); puertas del workspace en verde; pendiente de que el titular lo pruebe en la app.

## Objetivo

Mientras se arrastra uno o varios elementos con el botón izquierdo, un clic derecho hace que, al soltar, se deje una copia en el sitio de destino y el original vuelva a donde estaba. Es el gesto de los editores vectoriales clásicos («soltar como copia»): duplicar y colocar en un solo movimiento, sin `Ctrl+D` y sin mover la copia después.

## Alcance / no alcance

Alcance:

- Durante un arrastre de mover (no de tiradores, giro ni extremo de línea), cada pulsación del botón derecho activa o desactiva «soltar como copia»; un segundo clic derecho lo deshace.
- Soltar el botón izquierdo con la copia activa: los originales quedan donde empezaron y las copias, de toda la selección, quedan donde se soltó (con el Imán que hubiera enganchado), seleccionadas. Con nombre, la copia se llama como en `Ctrl+D` («Logo copia», FD-13).
- Todo es un solo paso de deshacer: deshacer quita las copias y no toca los originales.
- Mientras está activa, el cursor es el de copiar.
- El arrastre sigue aunque se suelte el botón derecho antes que el izquierdo (egui da por terminado el arrastre al soltar cualquier botón; el editor lo sigue mientras el izquierdo esté pulsado).
- El clic derecho durante el arrastre no abre el menú contextual (105), tampoco al soltarlo después del izquierdo.
- `Esc` durante el arrastre sigue igual que hoy.

No alcance:

- Copiar al soltar en otra página (051) o dentro de un marco (066): con la copia activa se queda en la página de origen y no entra en el marco.
- Copiar al redimensionar o girar.
- Sellar varias copias en un mismo arrastre.

## Dependencias

- Specs 040 (arrastre, un paso de deshacer), 043 (`Ctrl+D`, `clipboard::duplicate_command`), 105 (menú contextual), FD-13.
- Solo `gafira-ui`; reutiliza `InsertNodes`, sin comando nuevo (V14 sin cambios). Sin crates, dependencias ni cambio de formato.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S114-01 | Soltar como copia. | Cuadrado y elipse seleccionados, arrastre de mover (+100, +40) con un clic derecho: los dos originales siguen en su sitio y hay dos copias desplazadas (+100, +40), seleccionadas, en un paso de deshacer; deshacer deja el documento como al empezar. Con dos clics derechos es un movimiento normal. |
| S114-02 | Por el ratón. | Pulsar el izquierdo sobre el cuadrado, moverlo, pulsar y soltar el derecho, seguir moviéndolo y soltar el izquierdo: el cuadrado sigue en su sitio y su copia queda en el punto final, sin abrir el menú contextual. |

## TDD

Casos que fallaron primero, por la razón esperada: S114-01 con `drag_copy` sin efecto (los originales se movían) y S114-02 porque el clic derecho abría el menú contextual con el izquierdo aún pulsado. S114-02 mide el desplazamiento desde donde egui da por empezado el arrastre (el fotograma en que lo decide no mueve, como en cualquier arrastre).

Decisión de implementación: egui 0.33 termina un arrastre al soltar cualquier botón (`interaction.rs`), así que, solo tras un clic derecho durante el arrastre, el editor sigue el movimiento con el desplazamiento del puntero mientras el izquierdo esté pulsado y lo termina al soltarlo. Sin clic derecho, `Esc` y el fin del arrastre siguen como antes.

## Evidencia esperada

`cargo test -p gafira-ui --locked` con `git grep s114_`; puertas de `AGENTS.md`.

Registro 2026-11-28: `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` y `python3 tools/sync_agents.py --check` sin fallos; `gafira-ui` 522 tests.

## Riesgos

- En escritorios Linux que usan un botón con modificador para mover ventanas, el sistema gana (como en la 044).
