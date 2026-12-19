# 146 — Ajustar la página a la selección

> **Estado:** in-progress — 2026-12-19 — implementada en `feat/145-poster-varias-hojas` sobre `design_fit::fit_to_nodes` (spec 135): menú del elemento y barra contextual, guías fuera quitadas, sin ajuste en página bloqueada o caja plana (`s146_03`, `s146_05`); faltan las capturas y la aceptación del titular.

## Objetivo

Con una imagen seleccionada, «Ajustar la página a la imagen» hace que la página mida exactamente lo que ocupa la imagen, sin moverla en el diseño ni cambiar su tamaño. Con varios elementos seleccionados, «Ajustar la página a la selección» hace lo mismo con el rectángulo que ocupan todos juntos, en ancho y alto. Sirve para exportar una foto a su tamaño, recortar un póster a su contenido o preparar un recurso sin márgenes sobrantes.

## Alcance / no alcance

Alcance:

- La acción en el menú contextual de una imagen (y de cualquier elemento o selección múltiple) y en la barra contextual superior de la imagen y de la selección múltiple.
- La página toma el tamaño de la caja visible de la selección (con su giro: la caja alineada a los ejes que la contiene) y todo el contenido de la página se desplaza para que esa caja quede en el origen. Nada se escala.
- Un solo paso de deshacer.
- Lo que quede fuera de la nueva página se conserva en el documento (fuera de la página, como cualquier elemento fuera de ella).

No alcance: redimensionar con escala (eso es «Redimensionar el diseño», spec 108), sangrado automático, varias páginas a la vez.

## Dependencias

- `gafira_edit::ResizePages` (spec 108): reemplaza una página por otra del mismo id en un paso de deshacer.
- La caja visible de un elemento girado que ya usa la selección del lienzo (`canvas::screen_box_of` y la geometría de `Placement`).
- Supuesto: la unidad de la página se conserva (una página en mm sigue en mm); el tamaño se redondea a la precisión que ya usa el panel de página.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S146-01 | La caja de una selección es la unión de las cajas visibles de sus elementos, con giro y volteo; una imagen recortada usa su caja en la página, no su tamaño natural. | Un rectángulo de 100 × 50 girado 90° da una caja de 50 × 100. |
| S146-02 | Ajustar da una página del tamaño de esa caja y desplaza cada elemento raíz de la página por menos su esquina; los hijos de los grupos se desplazan igual. | Tras ajustar, la caja de la selección empieza en (0, 0) y mide lo mismo; las distancias entre todos los elementos no cambian. |
| S146-03 | Guías y márgenes se desplazan con el contenido; los que queden fuera se quitan. El sangrado y el fondo se conservan. | Una guía en x = 300 con la caja en x = 100 pasa a x = 200. |
| S146-04 | Un paso de deshacer; deshacer devuelve el documento igual. | Aplicar y deshacer, con prueba de propiedades V14 si es un comando nuevo. |
| S146-05 | La acción no se ofrece con una caja vacía o de tamaño cero, ni sobre una página bloqueada; respeta el límite de tamaño de página. | Una línea horizontal sola (alto 0) no la ofrece. |
| S146-06 | Interfaz: «Ajustar la página a la imagen» en el menú y en la barra de una imagen; «Ajustar la página a la selección» con varios elementos; textos en español e inglés. | Capturas del menú y de la barra; la página cambia en el lienzo. |

## TDD

Casos que deben fallar primero (geometría y comando):

1. `s146_01`: caja de la selección con giro, volteo, grupo e imagen recortada.
2. `s146_02`: tamaño y desplazamiento de la página y de todos sus elementos.
3. `s146_03`: guías y márgenes desplazados o quitados.
4. `s146_04`: deshacer y prueba de propiedades.
5. `s146_05`: selección vacía, caja de alto cero, página bloqueada.

## Evidencia esperada

- Pruebas `s146_*` en verde; gates de `AGENTS.md`.
- Capturas del menú contextual y de la barra superior, antes y después de ajustar.

## Riesgos y decisiones abiertas

- **Unidad y redondeo:** una página en mm con una foto de 1000 px a 96 ppp da medidas con decimales; se redondea a 0,01 mm, que no cambia lo exportado.
- **Elementos fuera de la nueva página:** se conservan (propuesta) en vez de borrarlos, para que deshacer no sea la única salida.

## Notas de implementación

- El cálculo ya existía (`fit_to_nodes`, spec 135, ofrecido en «Redimensionar»); la spec 146 lo lleva al menú contextual y a la barra, y añade S146-03 y S146-05. `can_fit_to_nodes` decide si se ofrece sin copiar la página.
- Los márgenes son distancias a los bordes: no se desplazan, se conservan como están. Una línea tiene el alto de su trazo, así que una línea horizontal sola sí se puede ajustar; lo que no se ofrece es una caja de alto o ancho cero.
- El deshacer en un paso y su prueba de propiedades V14 vienen de `ResizePages` (spec 108).
