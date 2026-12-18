# 128 — Pluma, edición de puntos y estilo del contorno

> **Estado:** done — 2026-12-01 — cerrada por el titular tras probarla en la app: Pluma (con Curva suave y doble clic para terminar), Dibujo libre, edición de puntos con abrir, invertir y continuar, y estilo del contorno en la barra de contexto. Pruebas `s128_*` y gates de `AGENTS.md` en verde. Lo de «No alcance» queda fuera de esta spec.

## Objetivo

Que cualquiera pueda dibujar formas libres y líneas vectoriales punto a punto, aunque nunca haya usado una pluma Bézier, y darles un contorno con guiones, extremos, esquinas y puntas (una flecha curva punteada, una línea con un círculo al final, una forma con interior transparente y borde a guiones, una figura rellena sin contorno), con los controles habituales de Gafira.

## Alcance / no alcance

Alcance:

- **Herramientas en «Formas»:** **Pluma** y **Dibujo libre**, en una fila fija bajo el título, fuera de la lista que se desplaza.
- **En el lienzo:** el borrador de cada herramienta y sus acciones en la barra de contexto (spec 127).
- **Editar puntos** de una forma de trazado, con sus acciones de extremos.
- **El estilo del contorno** (`ShapeStroke`) en la barra de contexto, con muestras dibujadas: grosor, patrón, extremos, esquinas, puntas y su tamaño, y guiones ajustados.
- **Un solo dibujo del contorno** para el lienzo y toda exportación.

No alcance (pendiente):

- **Guiones:**
  - Guiones a medida, con un editor de tramos, espacios y fase.
  - Alinear los guiones a las esquinas marcadas.
- **Puntas:** tamaño distinto para cada punta y opción de extender la punta fuera del extremo.
- **Uso táctil:** el radio de 14 pt y Tab entre puntos.
- **Trazos variables:** presión y perfil de ancho.
- **Render:** mallas por nivel de zoom en caché.
- **Validación con personas:** sin experiencia previa (§5).

Decidido sin cambio:

- **Regla de relleno:** los trazados nuevos siguen con la no nula de toda forma (S54-04). Una regla por forma cambiaría el plan de render y los cinco destinos de exportación sin una petición del titular.
- **Identificadores de nodo:** los nodos no llevan identificador. Cada edición rehace el trazado completo en un solo paso.

Una línea (`NodeKind::Line`, spec 058) sigue como estaba: dos extremos rectos. Sus puntas y las del contorno usan el mismo dibujo.

## Modelo

Un trazado de la Pluma es una forma más: `ShapeNode` con `ShapeGeometry::Path` en la caja unidad de su colocación (spec 054). Lo abierto y lo cerrado lo dice el propio trazado (`Close`).

Una curva sale de dos nodos A y D: B = A + A.salida y C = D + D.entrada. Sin tiradores es una recta.

`ShapeStroke` gana cinco campos, cada uno con su valor por omisión. Solo se escriben cuando no valen ese valor, así que un archivo anterior conserva sus bytes y su dibujo (ADR 0006, esquema 1 abierto):

| Campo | Tipo | Valores | Por omisión |
| --- | --- | --- | --- |
| `cap` | `StrokeCap` | `butt`, `round` o `square` | `butt` |
| `join` | `StrokeJoin` | `miter`, `round` o `bevel` | `miter` |
| `dash` | `StrokeDash` | `solid`, `dashed` (4/2 grosores), `dotted` (un punto cada 2 grosores) o `dash_dot` (4/2/punto/2) | `solid` |
| `start` y `end` | `LineCap` | las puntas de las líneas | `none` |

Las puntas solo se dibujan en los extremos de un trazado abierto. En uno cerrado se conservan para cuando se abra.

`Property::Reshape(Placement, ShapeGeometry)` cambia la caja y el trazado juntos. Así, mover un punto es un solo paso de deshacer y la caja sigue al trazado, con su giro, sesgo y volteo intactos.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S128-01 | El estilo del contorno se guarda sin romper lo anterior. | Un contorno sin estilo se escribe como antes y se lee con extremos planos, esquinas en punta, continuo y sin puntas. Uno con estilo hace el viaje de ida y vuelta. Cambiar su color o grosor conserva el estilo (`s128_01_*`, `recolor`, preajustes de color). |
| S128-02 | Dibujar con la Pluma. | **Clic y arrastre:** un clic pone una esquina y un arrastre desde el punto tira de tiradores simétricos, tras 3 pt de movimiento. **Cierre:** un clic en el primer punto, a 8 pt o menos, cierra la forma; el primer punto se marca con un aro y el puntero lleva un aro pequeño. **Teclas:** Mayús gira el tramo nuevo de 45° en 45°. Enter o un doble clic terminan abierto (el doble clic, además, vuelve a seleccionar, como V; titular, 2026-12-01); Retroceso o Supr quitan el último punto. Esc suelta primero el arrastre, luego el borrador y luego la Pluma. **Requisitos del resultado:** «Terminar línea» exige dos posiciones y longitud. «Cerrar forma» exige área, contada por lazos para que un ocho también cierre. Las mismas reglas valen para la vista previa y los botones (`s128_02_*`). |
| S128-03 | El trazado como forma. | La caja ajusta el trazado; una línea plana mide 1 px de alto. Los tiradores que se salen del rango de la caja unidad hacen crecer la caja. **Abierta:** nace sin relleno, con contorno oscuro de 4 px y extremos y esquinas redondos. **Cerrada:** toma además el relleno de «Formas». Entra seleccionada como un paso de deshacer, y la Pluma sigue en la mano para la siguiente (`s128_03_*`). |
| S128-04 | Editar puntos. | **Entrada:** el botón «Editar puntos» (icono de curva) de la barra, en una forma de trazado libre. **Lo que se ve:** el trazado, sus puntos (el inicio de uno abierto en círculo, los elegidos rellenos) y los tiradores de los elegidos, sin la caja de selección ni su barra flotante. **Arrastres:** arrastrar mueve los puntos elegidos o un tirador. Un punto suave gira su gemelo y Alt lo suelta. Cada arrastre es un solo `Reshape` y la vista previa no entra en el historial. **Elegir:** Mayús añade o quita puntos. **Botones de la barra:** «Añadir punto» (a mitad del tramo, sin cambiar la curva; también con doble clic en un tramo), «Eliminar punto» (deja al menos dos puntos, o tres en uno cerrado), «Esquina / suave» y «Listo». **Salida:** Enter o Esc salen, y un clic fuera también sale y selecciona como siempre. **Prioridad del clic:** tirador, punto y tramo (`s128_04_*`). |
| S128-05 | Un trazado hueco no tapa lo de debajo. | Un trazado sin relleno, degradado, luz, foto, marco ni texto, y con contorno, se elige solo cerca del contorno: a la mitad de su grosor o a 5 px de pantalla. |
| S128-06 | El mismo contorno en el lienzo y en la exportación. | `gafira_render::stroke_layers` da las áreas del cuerpo, los guiones y las puntas. **Medida:** los guiones y puntos se reparten por longitud de arco, no por parámetro. **Puntas huecas:** el cuerpo se recorta donde empiezan. **Dirección de cada punta:** sale del primer punto o control distinto del extremo. **Uso:** el plan de render y la textura del lienzo rellenan esas áreas. La clave de contenido de un contorno sin estilo no cambia (`s128_10_*`). |
| S128-07 | El estilo en la barra de contexto (titular, 2026-12-01). | **Botones:** con un elemento con contorno, la barra muestra su grosor y cinco botones que dibujan la opción actual: patrón, extremos y esquinas, y además, en un trazado abierto, punta inicial, «Intercambiar puntas» y punta final. **Menús:** cada botón abre un menú que dibuja cada opción con su nombre, tan ancho como su contenido. El color sigue en «Propiedades». |
| S128-08 | El puntero y volver a seleccionar (titular, 2026-12-01). | **El botón de la Pluma:** usa el plumín de Phosphor (`pen-nib`), del grosor del resto de iconos. **El puntero:** es el plumín relleno dibujado por el titular, negro con borde blanco y la punta en el puntero. **Volver a seleccionar:** P toma la Pluma. V, la tecla habitual de la herramienta de selección, y Esc vuelven a seleccionar. También lo hace la flecha (`cursor` de Phosphor) al inicio de la barra de la Pluma. |
| S128-09 | Ayuda en contexto. | **Texto:** la barra de la Pluma dice qué hacer: «Haz clic para poner el primer punto», «Haz clic para una línea o arrastra para una curva», y además «… o haz clic en el primer punto para cerrar» cuando se puede cerrar. **Atajos:** salen en la descripción y en la lista de atajos. **Botones:** «Terminar línea», «Cerrar forma» y «Cancelar» sirven también en táctil. |

| S128-10 | Curva suave (V3). | **Modos:** la barra de la Pluma ofrece «Puntos» y «Curva suave». **Curva suave:** cada clic pone un punto por el que la curva pasa suave. Los tiradores se calculan con Catmull–Rom centrípeta y se recalculan en los vecinos. **Puntos repetidos:** un punto encima de su vecino queda como esquina. **Esquina:** el botón «Esquina» convierte el último punto. **Arrastre:** arrastrar fija los tiradores a mano. **Vista previa:** el tramo hasta el puntero se ve ya suave (`s128_12_*`). |
| S128-11 | Dibujo libre (V3). | **Gesto:** se mantiene pulsado y se dibuja; se toma con N, y V o Esc vuelven a seleccionar. **Al soltar:** el trazo se ajusta con pocas cúbicas, por mínimos cuadrados con reparametrización de Newton y división en el mayor error. Conserva las esquinas de más de unos 60° y un trazo casi recto queda en una línea. **Resultado:** queda un trazado abierto, editable con «Editar puntos». Con «Cerrar cerca del inicio», si acaba cerca de donde empezó, se cierra y toma el relleno de «Formas». **Suavizado:** bajo, medio o alto, es decir 1, 2,5 o 6 pt de pantalla al zoom del trazo (`s128_11_*`). |
| S128-12 | Acciones de extremos (V3). | En «Editar puntos»: **Abrir aquí** abre una forma cerrada en el punto elegido y duplica ese punto, sin mover ningún tramo. **Invertir dirección** recorre al revés el contorno del punto elegido, o todos, y sus puntas cambian de extremo. **Continuar línea**, desde el primer o el último punto, toma la Pluma con ese contorno como borrador y, al terminar, lo sustituye en la misma forma en un solo paso; Esc lo deja como estaba. **X e Y** del punto elegido, en px de la página, y las flechas lo mueven 1 px, o 10 con Mayús (`s128_13_*`). |
| S128-13 | Tamaño de puntas y guiones ajustados (V2). | **Tamaño de puntas:** `mark_size` va de 25 % a 400 % y se edita en «Puntas» de la barra. **Ajustar:** con «Ajustar», `fit_dashes` estira o encoge los guiones hasta una quinta parte para que cada subtrazado acabe en un guion entero. **Compatibilidad:** los dos campos solo se escriben si no valen su valor por omisión (`s128_14_*`). |
| S128-14 | Carga (V4). | **Prueba de carga:** 10.000 segmentos curvos con guiones, puntos o extremos y esquinas redondos se dibujan. Ningún patrón pasa de 20.000 piezas, aunque el contorno sea muy fino. **Optimización:** el refinado de los arcos redondos de `gafira-pathops` buscaba en todos los vértices; ahora solo se hace si hay partes redondas y busca en una rejilla. La prueba pasó de 24,6 s a 0,25 s en depuración (`s128_15_*`). |
| S128-15 | Líneas rectas con Mayús en «Dibujo libre». | Con Mayús pulsada mientras se arrastra, el trazo sigue en línea recta desde el punto en que se pulsó, horizontal o vertical según el eje en que más se ha movido el puntero. Lo dibujado antes se conserva. Al soltar Mayús, la mano sigue desde el final de la recta. Una pasada entera con Mayús queda como una sola línea (`s128_15_*`). |

## TDD

Lógica crítica con pruebas primero:

- **Modelo y JSON:** `crates/gafira-doc/tests/s128_stroke_style.rs`.
- **Geometría del contorno:** `gafira-render`, `stroke_style::tests`.
- **Geometría de la Pluma y de la edición de puntos:** `gafira-ui`, `pen::tests`. Cubre clic y arrastre, terminar y cerrar, ocho, radio de cierre, 45°, caja unidad, ida y vuelta de contornos, `Reshape` con giro y volteo, división exacta, tiradores suaves, prioridad del clic, quitar y alternar puntos.
- **El comando:** `Property::Reshape` en `prop_commands`.
- **Ajuste a mano alzada y Curva suave:** `gafira-ui`, `pen_fit::tests`.
- **Carga:** `stroke_style::tests::s128_15_*`.

El resto se probó a mano en la app: dibujar, cerrar, terminar, editar, menús y puntas.
