# 152 — Conectores: líneas en codo y curvas, puntos para doblar, texto y conexión rápida

> **Estado:** in-progress — 2026-12-21 — Pedido por el titular con una captura de referencia. En curso en `feat/152-conectores`.

## Objetivo

Que conectar formas sea tan fácil como dibujar una flecha: arrastrar desde el borde de una forma hasta otra crea un conector que queda pegado a las dos; el conector puede ser recto, curvo o en codo; se dobla arrastrando los puntos que aparecen en sus tramos, y lleva texto con un doble clic. Se corrigen de paso dos fallos del lienzo: el tipo de trazo (discontinuo, punteado, esquinas) de rectángulos y elipses no se veía, y el cursor de una forma vacía empezaba en otro sitio que las letras.

## Alcance / no alcance

Alcance:

- `gafira-doc`: `LineNode` gana, de forma aditiva, `route` (`straight`, `curved`, `elbow`), `bends` (puntos de paso relativos a los extremos), `shifts` (tramos movidos de un codo) y `label` (texto, como el de una forma, D-96). La geometría del recorrido (codo automático, curva por los puntos de paso, punto medio) vive en el modelo y la usan el render y el lienzo.
- `gafira-render`: la línea se dibuja por su recorrido con el estilo de contorno de la spec 128 (trazo, puntas), las esquinas del codo redondeadas, y el texto en el medio con un hueco en la línea; el dash entra en la clave.
- `gafira-ui`:
  - una línea seleccionada muestra sus extremos y un punto en el medio de cada tramo;
  - recta o curva: arrastrar un punto medio crea un punto de paso; arrastrar un punto de paso lo mueve; doble clic sobre él lo quita;
  - codo: arrastrar el punto medio de un tramo interior lo desplaza en perpendicular; doble clic lo devuelve a su sitio;
  - conexión rápida: con una forma seleccionada aparecen cuatro asas junto a sus lados; arrastrar una crea un conector en codo pegado a ese lado, que se pega a la forma de destino al soltar; un paso de deshacer;
  - doble clic en una línea abre el texto en su punto medio, como en una forma;
  - barra de contexto de la línea: tipo (recta, curva, codo), puntas de inicio y fin, trazo y grosor;
  - los rectángulos y elipses con trazo discontinuo, punteado o esquinas redondeadas o biseladas se dibujan con su estilo;
  - el cursor de una forma sin texto empieza donde se escribirá la primera letra.

No alcance:

- Evitar formas que no sean los extremos del conector.
- Puntas y estilo distintos por tramo.
- Conectar a puntos que no estén en el borde o en el centro de una forma.
- PPTX: un conector que no es recto sale como forma libre sin conexión nativa; su texto, como cuadro de texto.

## Dependencias y supuestos

- Spec 058 (líneas conectadas, D-98), spec 055 (texto en formas, D-96), spec 096 (puntas y trazo), spec 128 (estilo del contorno, `stroke_layers`), spec 147 (contorno con degradado).
- Los campos nuevos son opcionales y se escriben solo cuando no tienen su valor por defecto: una línea recta sin nada nuevo guarda los mismos bytes.

## Decisiones de diseño

- **Puntos de paso relativos a los extremos.** Un punto de paso se guarda como `[t, n]`: `t` a lo largo del segmento inicio→fin y `n` a su través, ambos en fracciones de su largo. Así la curva conserva su forma cuando una forma conectada se mueve, gira o cambia de tamaño.
- **Codo automático.** El recorrido sale de cada extremo perpendicular al lado de la forma al que está pegado (o hacia el otro extremo si está suelto), no cruza las dos formas que une y elige el recorrido válido más corto con menos giros. Un extremo pegado al centro sale por el lado que mira al otro extremo.
- **Tramos movidos.** Un tramo interior movido guarda su desplazamiento sobre el recorrido automático y el número de tramos que tenía; si el recorrido cambia de forma, el desplazamiento deja de aplicarse.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S152-01 | Trazo de formas en el lienzo. | Un rectángulo o una elipse con trazo discontinuo, punteado o con esquinas redondeadas se dibuja en el lienzo con ese estilo, como en la exportación. |
| S152-02 | Cursor en una forma vacía. | Al escribir en una forma sin texto, el cursor empieza donde aparece la primera letra (al centro por defecto). |
| S152-03 | Modelo. | Una línea con tipo, puntos de paso, tramos movidos y texto se valida, se guarda y se carga igual; una recta sin ellos escribe el mismo JSON que antes; valores no finitos dan error. |
| S152-04 | Recorrido. | Recta: extremos y puntos de paso; curva: pasa por todos sus puntos; codo: solo tramos horizontales y verticales, sale de cada forma perpendicular a su lado y no la cruza. |
| S152-05 | Render. | La línea se dibuja por su recorrido, con trazo, puntas y texto; el texto deja un hueco en la línea; cambiar el trazo cambia la clave. |
| S152-06 | Doblar en el lienzo. | Arrastrar el punto medio de un tramo crea un punto de paso (recta, curva) o desplaza el tramo (codo), en un paso de deshacer; doble clic lo quita. |
| S152-07 | Conexión rápida. | Arrastrar un asa del lado de una forma crea un conector en codo pegado a ese lado y, al soltarlo sobre otra forma, pegado a ella; un paso de deshacer. |
| S152-08 | Texto en la línea. | Doble clic en una línea escribe en su punto medio; vaciarlo lo quita. |
| S152-09 | Barra de contexto. | La línea muestra tipo, puntas, trazo y grosor; cada cambio es un paso de deshacer. |

## Casos TDD

- `s152_01_*` en `crates/gafira-ui` (canvas): un contorno con estilo se dibuja desde la textura y deja huecos.
- `s152_03_*` en `crates/gafira-doc`: ida y vuelta, JSON sin cambios para una recta, validación.
- `s152_04_*` en `crates/gafira-doc`: recorridos del codo (en Z, en L, en U), perpendicular al lado, sin cruzar las formas, tramos movidos; curva por sus puntos; punto medio.
- `s152_05_*` en `crates/gafira-render`: la clave cambia con el trazo; una línea en codo con texto dibuja el texto y deja hueco.
- `s152_05_*` en `crates/gafira-io-pptx`: un conector en codo con texto sale como forma libre con su trazo, sus puntas y su texto.
- `s152_06_*`, `s152_07_*` en `crates/gafira-ui`: puntos de paso y conexión rápida (soltar dentro de una forma la conecta al punto más cercano de su borde).
- `s152_08_*` en `crates/gafira-ui` (editor): escribir en una línea, vaciarla y deshacer.

## Evidencia esperada

Pruebas `s152_*` en verde, gates de `AGENTS.md`, prueba en la app real y la del titular.

Evidencia (2026-12-21):

- Pruebas `s152_*` en verde en `gafira-doc`, `gafira-render`, `gafira-io-pptx` y `gafira-ui`.
- App real (pantalla anidada): conector en codo con texto entre dos formas; círculo con guiones y rectángulo punteado dibujados con su estilo; cuatro asas en la forma seleccionada (la barra flotante sube para no taparlas); arrastre con vista previa y conector creado y seleccionado al soltar; tramo del codo desplazado con su asa hueca; cambio a «Curva» desde la barra con su punto de paso.
- S152-02, causa: el campo de texto pone el cursor por la posición de las letras dentro de su fila, sin sumar dónde está colocada la fila; una línea centrada movida como fila dejaba el cursor y las marcas de ortografía donde empezaría a la izquierda. Ahora se mueven las letras (prueba `the_lines_of_the_field_stay_inside_the_box`, roja antes del cambio). Vale para formas, líneas y cuadros de texto centrados o a la derecha.
- Formas hechas de varias piezas (flores, asteriscos, trébol): el contorno sigue el borde de la forma entera (`s152_01_overlapping_parts_make_one_outline`).
- Formas a menos de 40 px: el codo daba un rodeo porque reservaba 20 px a cada lado; ahora el tramo de salida se acorta (`s152_04_elbow_between_close_shapes`, roja antes del cambio).
- Gates (2026-12-21): `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (334 grupos en verde, 0 fallos), `cargo deny check` y los pasos V5, V12, ARQ-107, V13 y V14 de `ci.yml`.
- Corrección (2026-12-26, pedido del titular): un icono de varios colores entra como grupo y no tenía flechas; ahora los grupos las tienen, el conector se pega al icono entero (la caja alrededor de sus piezas), lo sigue y queda en su sitio al desagrupar (`s152_07_an_icon_of_several_colours_connects`).
- Falta: escribir en la línea dentro de la app (el teclado no llega a la pantalla anidada; cubierto por `s152_08`) y la prueba del titular.

## Riesgos y decisiones abiertas

- Una versión anterior de Gafira abre una línea nueva como recta y pierde su texto (los campos son aditivos).
- El codo no rodea otras formas que se crucen en su camino.
