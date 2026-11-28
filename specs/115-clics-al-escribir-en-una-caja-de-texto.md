# 115 — Los clics al escribir en una caja de texto

> **Estado:** in-progress — 2026-11-28 — S115-01..05 con una prueba por el ratón (`git grep s115_`); fmt, clippy y `cargo test --workspace --no-fail-fast` en verde, `gafira-ui` 523 tests; pendiente de que el titular lo pruebe en la app.

## Objetivo

Que escribir en una caja de texto responda a los clics como en los editores habituales: el doble clic entra a escribir con todo el texto elegido, un clic dentro pone el cursor donde cae, y un clic fuera termina de escribir y elige lo que toca.

## Alcance / no alcance

Alcance:

- Doble clic en una caja de texto o en una forma con texto (055): empieza a escribir con todas sus letras elegidas, así que lo que se teclea las sustituye.
- Escribiendo, un clic dentro de la caja pone el cursor en ese punto (sin letras elegidas); doble clic elige una palabra y triple clic la línea (egui).
- Escribiendo en una caja, un clic en otra caja de texto termina de escribir y elige la otra; un doble clic en ella empieza a escribir allí, con su texto elegido.
- Escribiendo, un clic en una forma, imagen u otro elemento termina de escribir y elige ese elemento.
- Escribiendo, un clic en el lienzo vacío termina de escribir y no deja nada elegido.
- Lo escrito queda en un solo paso de deshacer, como hasta ahora.

No alcance:

- Celdas de tabla (081), que tienen su propio flujo.
- Empezar a escribir con un solo clic sobre una caja ya elegida.

## Dependencias

- Specs 027, 055, 061, 095 y 106 (letras elegidas). Solo `gafira-ui`; sin comandos, crates, dependencias ni cambio de formato.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S115-01 | Doble clic elige todo. | Doble clic en «Uno»: se escribe en ella con las letras 0..3 elegidas. |
| S115-02 | Un clic dentro pone el cursor. | Escribiendo en «Uno», un clic en ella: sigue escribiendo y no hay letras elegidas. |
| S115-03 | Un clic en otro elemento lo elige. | Escribiendo en «Uno», un clic en «Dos» termina y elige «Dos»; un clic en el cuadrado termina y elige el cuadrado. |
| S115-04 | Doble clic en otra caja escribe allí. | Escribiendo en «Uno», un doble clic en «Dos» escribe en «Dos» con 0..3 elegidas. |
| S115-05 | Un clic en el lienzo deselecciona. | Escribiendo en «Uno», un clic en el lienzo vacío termina y la selección queda vacía. |

## TDD

`s115_writing_follows_the_clicks` en `editor::tests` recorre los cinco casos con eventos reales del ratón (`frame_events`). Falló primero en S115-01 (el doble clic entraba con el cursor al final, sin letras elegidas). Al implementarlo, S115-02..05 pasaron sin cambiar el código: ya se comportaban así, y ahora una prueba los protege. Entre pasos la prueba deja más de 0,6 s simulados: egui cuenta como triple clic un tercer clic antes de 0,6 s desde el primero (`input_state/mod.rs`), como pasaría con una persona que hace clic muy rápido.

Implementación: `Asked::edit_all`, que pone solo el doble clic del lienzo, hace que `begin_edit` empiece con todas las letras elegidas; al tomar el foco, el campo las elige con el mismo camino que la 106 usa al volver de un control. Quien llama a `begin_edit` sin `edit_all` sigue con el cursor al final.

## Evidencia esperada

`cargo test -p gafira-ui --locked` con `git grep s115_`; puertas de `AGENTS.md`.

## Riesgos

- Si el titular veía otro fallo en estos clics que la prueba no reproduce (por ejemplo, cajas superpuestas, donde el campo de la que se escribe tapa a la de debajo), hay que describirlo para añadir el caso.
