# 127 — Barra de contexto bajo las pestañas

> **Estado:** in-progress — 2026-11-30 — pedida por el titular con capturas de referencia: acceso directo a las acciones comunes del elemento seleccionado.

## Objetivo

Que las acciones más usadas sobre lo seleccionado (posición y tamaño, giro, voltear, opacidad, alinear, distribuir y orden) estén siempre a la vista, en una barra bajo las pestañas de proyectos, en lugar de al final del panel «Propiedades», donde había que desplazarse para llegar a ellas.

## Alcance / no alcance

Alcance: una barra de una fila, `editor.contextbar`, bajo la barra de pestañas y a todo el ancho, cuyo contenido cambia con la selección; mover a ella «Posición y tamaño», «Giro», los botones de girar y voltear, «Aspecto» (opacidad), «Alinear», «Distribuir» y «Orden», que salen del panel «Propiedades».

No alcance: bloquear la proporción de ancho y alto; acciones que Gafira no tiene en el panel (las capturas de referencia son solo de referencia, titular); menú «···» de desbordamiento (en una ventana estrecha la barra se desplaza en horizontal); personalizar la barra.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S127-01 | Barra bajo las pestañas. | `TopBottomPanel::top("editor.contextbar")` de 40 px (`size.bottombar`), fondo `bg` y borde `border`, bajo `shell.tabs` y a todo el ancho; grupos separados por divisores; si no cabe (ventana estrecha), se desplaza en horizontal sin barra visible. |
| S127-02 | Un elemento. | Compacta, sin desplazarse en una ventana normal, en el orden habitual de las barras contextuales de diseño, de lo propio del elemento a los números exactos: en un texto su fuente (abre el panel «Fuente»), tamaño, negrita, cursiva y alineación (que también siguen en el panel); Opacidad de 0 a 100 %; Alinear (6), Distribuir (2, deshabilitado con su motivo) y Orden (4), con sus atajos en la descripción y deshabilitados cuando no pueden actuar (`CanArrange`); X, Y, W y H (con «Ancho» y «Alto» en la descripción; W y H ≥ 1); Giro de −180 a 180 (no en grupos) y un menú para girar 90° y voltear. Giro, Opacidad y Tamaño se nombran con su icono y su descripción; todos los controles miden 28 px de alto y se alinean en la fila. |
| S127-03 | Varios elementos. | «N elementos»; Opacidad; Alinear, Distribuir y Orden; menú para girar y voltear. |
| S127-04 | Sin selección. | «Ninguna selección»; la página activa y su tamaño en px; Reglas, Guías e Imán como interruptores y «Diseños de guías…». |
| S127-05 | Panel más corto. | El panel «Propiedades» ya no muestra «Posición y tamaño», «Giro», «Aspecto», «Alinear» ni «Orden»; conserva lo propio de cada tipo de elemento. |
| S127-06 | Tamaños habituales (titular, 2026-11-30). | Junto al campo del tamaño de letra, que sigue aceptando cualquier número, un desplegable ofrece 8, 10, 12, 14, 16, 18, 20, 24, 28, 32, 36, 40, 48, 56, 64, 72, 96, 120, 144 y 200 px, con el actual marcado; en la barra y en el panel (`s127_06_common_font_sizes`). |
| S127-07 | Efectos y Editar imagen (titular, 2026-11-30). | Tras el formato de texto, «Efectos» abre los efectos de un texto, o el panel de efectos de formas, líneas y el resto que los admiten (como la barra flotante de selección); con una imagen desbloqueada, «Editar imagen» abre su editor. El menú de girar y voltear no es más ancho que sus entradas. |
| S127-08 | Espaciado, interlineado y agrupar (titular, 2026-11-30). | En un texto, tras su alineación, Espaciado (milésimas de em), Interlineado (múltiplo del tamaño) y Curva (−100 a 100) con su icono y descripción, como en el panel; con varios elementos, el icono «Agrupar», y con un grupo, «Desagrupar» (iconos dibujados por el titular), con sus atajos, antes de Alinear. «Modelos…» de la edición de imagen es un botón discreto con borde y un relleno suave al pasar el puntero. |

## TDD

Lógica pura: `s127_01_what_the_bar_shows` (qué modo muestra según la selección). El resto se valida con las pruebas de fotogramas del editor (`s42_16_frames_draw_the_arrange_buttons` y el resto de la suite) y a ojo en la app.

## Evidencia

- Revisión a ojo en Xephyr (1440 × 900): sin selección, con un texto seleccionado (Alinear y Orden visibles tras la geometría; la fuente tras el desplazamiento horizontal).

## Evidencia para cerrar

- Pruebas y gates de `AGENTS.md` en verde.
- Prueba del titular en la app: un elemento, varios y ninguno; ventana estrecha.

## Riesgos

- Una ventana estrecha esconde parte de la barra tras el desplazamiento horizontal; si molesta, una spec posterior añade un menú «···».
