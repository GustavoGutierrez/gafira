# 172 — Miniaturas de páginas y transiciones

> **Estado:** in-progress — 2026-12-24 — en construcción.

## Objetivo

Que crear una presentación sea más fácil: ver todas las páginas en una tira bajo el lienzo, añadir una donde haga falta y elegir cómo se pasa de una a otra.

## Alcance / no alcance

- **Entra:** la tira de miniaturas y su botón en la barra de estado; el «+» y las transiciones entre dos páginas; las transiciones en «Presentar en pantalla completa» y en PowerPoint.
- **No entra:** transiciones en PDF o vídeo, y avance automático por tiempo.

## Dependencias

Specs 044 (ajustes de vista), 101 (presentar), 102 (cuadrícula), 163 (atajos).

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S172-01 | El botón «Páginas», a la derecha del zoom, muestra u oculta las miniaturas; también está en «Ver» y en Alt+Mayús+M. Gafira lo recuerda | Prueba de ajustes y aplicación, ES y EN |
| S172-02 | La tira muestra todas las páginas con su forma y su número, y marca la actual; se redibujan sin frenar la edición | En la aplicación |
| S172-03 | Un clic va a la página; arrastrar la cambia de lugar; el clic derecho abre su menú | En la aplicación |
| S172-04 | Con el puntero entre dos páginas aparecen «Agregar una página» y «Transición»; al final hay un «+» con su menú | En la aplicación |
| S172-05 | Transiciones: Ninguna, Disolver, Deslizar, Revelar en círculo, con colores y en línea, Animar grupo, Fluir, Apilar, Helicóptero, Acercar y Persianas (once, doce con Ninguno, en filas de tres); cada una tiene su dibujo y, con el puntero encima, se reproduce sobre la página del lienzo | Pruebas y aplicación |
| S172-06 | Bajo la transición elegida están la duración (0,1 a 3 s), la dirección que admite cada una (Adentro o Afuera en el círculo y Acercar, cuatro en Deslizar, Fluir, Apilar y Persianas, ocho en las de colores y en línea, el sentido del giro y la esquina de origen en Helicóptero) y los cuatro colores de «Revelar con colores»; «Aplicar a todas las páginas» la pone entre todas las páginas en un paso de deshacer | Pruebas y aplicación |
| S172-07 | Las transiciones se eligen en un panel a la izquierda de la página, que se cierra con la X, Esc o un clic fuera. Un hueco con transición muestra el icono de su tipo aunque el puntero no esté encima, y al pulsarlo abre el panel con sus opciones | En la aplicación |
| S172-08 | La presentación usa la transición de la página que entra; al volver atrás se ve al revés. «Ninguna» cambia sin efecto | Pruebas y aplicación |
| S172-09 | Los archivos sin transiciones se guardan igual que antes; una duración inválida se rechaza al cargar y al editar | Pruebas |
| S172-10 | PowerPoint recibe la transición más parecida, con su dirección y duración | Prueba |
| S172-11 | Miniaturas, páginas de la presentación y grupos animados se dibujan fuera del hilo de la ventana, de uno en uno; la presentación solo guarda la página actual y sus vecinas, y nada se redibuja en reposo | Prueba y aplicación |
| S172-12 | En una presentación las miniaturas salen activas sin pedirlas: páginas del tamaño de las diapositivas de «Crear», varias páginas con forma de pantalla (16:9, 16:10 o 4:3) o alguna transición. Ocultarlas vale para ese diseño y no cambia los demás | Pruebas y aplicación |

## Decisiones

- La transición es de la página que entra: al reordenar las páginas va con ella, como en PowerPoint.
- La primera página no tiene transición de entrada; si llega a ser la primera, la suya no se usa.
- «Ninguna» es un corte. Sustituye al fundido corto que tenían todas las páginas (S101-07).
- «Revelar con colores» toma los colores de la página que entra mientras no se elijan otros.
- «Animar grupo» mueve los elementos que están en las dos páginas: textos con las mismas palabras, la misma imagen o la misma forma, hasta doce. Sin ninguno en común, disuelve.
- Los dibujos de «Animar grupo» se preparan aparte; si aún no están listos, la página se disuelve.

## TDD

Casos con el prefijo `s172_` en `gafira-doc`, `gafira-edit`, `gafira-ports`, `gafira-io-pptx` y `gafira-ui`.

## Evidencia

- 2026-12-25: `cargo test --workspace --locked --no-fail-fast`: 4714 correctas, 0 fallos. Tras los últimos cambios en la presentación, `cargo test -p gafira-ui --locked`: 857 correctas, 0 fallos. `cargo clippy --workspace --all-targets --locked -- -D warnings` y `cargo fmt --check` sin avisos.
- En la aplicación: tira activa al abrir una presentación, reordenar, vista previa en la página, opciones por tipo, «Animar grupo», aplicar a todas, atajo y presentación hacia delante y hacia atrás.
- Una presentación con los 11 tipos exportada a `.pptx` se abre en LibreOffice con sus transiciones. Pendiente de comprobar en PowerPoint.
- Pendiente: aceptación del propietario.

## Riesgos y decisiones abiertas

- En PowerPoint, «Animar grupo» sale como Transformación, «Acercar» como Zoom y «Helicóptero» como Caída; «Revelar (colores)» como barrido, sin sus colores, y «Fluir» como empuje. Las versiones antiguas y otros programas reciben una transición sencilla en su lugar.
