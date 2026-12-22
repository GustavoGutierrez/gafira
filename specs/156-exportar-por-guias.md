# 156 — Exportar por guías

> **Estado:** in-progress — 2026-12-22 — Implementada en `feat/156-exportar-por-guias`; falta la prueba del titular.

**Objetivo**  
Usar las líneas guía del diseño como límites exactos de corte. En una sola exportación, Gafira genera un archivo por cada área delimitada, sin modificar la página ni sus objetos.

## Cómo se usa

1. El usuario coloca guías verticales u horizontales en la página.
2. Abre **Exportar** y activa **Dividir por guías**.
3. Gafira muestra una vista previa con las piezas numeradas y sus dimensiones. Todas aparecen seleccionadas. El usuario puede desmarcar piezas o cambiar sus nombres.
4. Elige el formato y los ajustes habituales de exportación. Puede seleccionar o cambiar la carpeta de destino.
5. Pulsa **Exportar 6 piezas**. El botón indica siempre la cantidad seleccionada.

## Crear y editar guías

Desde **Guías**, ofrecer **Nueva vertical**, **Nueva horizontal** y **Gestionar guías**. Estas acciones deben funcionar incluso con las reglas ocultas.

| Acción | Comportamiento |
| --- | --- |
| Insertar | Arrastrar desde la regla izquierda para crear una vertical o desde la superior para crear una horizontal. Desde el menú, proponer el centro de la página y permitir escribir la posición antes de confirmar. |
| Ajustar posición | Al seleccionar una guía, mostrar su posición en la unidad del documento. **X** se mide desde la izquierda y **Y** desde arriba. Permitir arrastrar o introducir el valor exacto. |
| Duplicar | Con la guía seleccionada, pulsar **+** o elegir **Duplicar** en el menú contextual. Mostrar la copia provisional sobre la original, sin desplazamiento automático. Moverla con las flechas o escribir su posición. **Enter** confirma y **Esc** cancela. |
| Repetir a distancia fija | En **Duplicar**, permitir indicar distancia con signo y número de copias. Mostrar las posiciones antes de aplicar. Un valor positivo avanza hacia la derecha o hacia abajo. |
| Bloquear o eliminar | Ofrecer **Bloquear**, **Desbloquear**, **Eliminar** y **Propiedades** en el menú contextual y en la lista de guías. Una guía bloqueada sigue delimitando cortes, pero no se mueve ni se elimina hasta desbloquearla. |

**Ejemplo rápido.** Crear una vertical en **X = 1080 px** y pedir **4 copias** a **+1080 px**. La vista previa muestra las nuevas guías en 2160, 3240, 4320 y 5400 px. Al confirmar, quedan seis piezas. Una sola acción de **Deshacer** retira las cuatro copias y conserva la original.

Si una copia coincide con otra guía o queda fuera del área interior de la página, señalar la posición y permitir corregirla antes de aplicar el lote.

## Accesibilidad y teclado

- **Gestionar guías** presenta una lista por orientación y posición. Permite seleccionar, crear, editar, duplicar, bloquear y eliminar sin arrastrar ni acertar sobre una línea fina.
- **Tab** y **Mayús + Tab** recorren los controles con foco visible. **Mayús + F10** abre el menú contextual. Los atajos de guía solo actúan con la guía enfocada y fuera de campos de texto.
- **← / →** mueven una vertical y **↑ / ↓** una horizontal. Usar el paso de desplazamiento configurable del editor, con **Mayús** para multiplicarlo por diez. **Supr** elimina la guía seleccionada si está desbloqueada.
- Ampliar el área de selección alrededor de la línea sin cambiar el corte. Distinguir selección y bloqueo con marcas e iconos, además del color. Mostrar el atajo junto a cada acción.
- Anunciar al lector de pantalla la orientación, posición y estado de la guía, por ejemplo «Guía vertical, X 1080 píxeles, bloqueada». Al confirmar un cambio, actualizar la vista previa y anunciar el total de piezas.
- En **Exportar**, permitir recorrer las piezas con teclado y usar **Espacio** para marcar o desmarcar. Cada casilla debe identificar número, dimensiones y estado.

## Reglas de corte

- Cada guía vertical corta de arriba abajo y cada guía horizontal corta de izquierda a derecha. Los bordes de la página cierran las áreas exteriores.
- Se respeta la posición exacta de cada guía, aunque las piezas tengan tamaños diferentes. Se ignoran las guías duplicadas, las exteriores y las que coincidan con un borde.
- Si un texto, una foto o una forma cruza una guía, cada archivo contiene únicamente la parte visible dentro de sus límites. Se conservan el fondo, las capas visibles y los efectos. Las guías y los números de la vista previa nunca se exportan.
- Las piezas contiguas comparten el mismo límite de corte. Al exportar a píxeles, se redondea cada límite una sola vez a la escala elegida para evitar huecos o duplicaciones.
- Se numeran de izquierda a derecha y de arriba abajo. Los nombres predeterminados siguen el patrón `Diseño_01.png`, `Diseño_02.png`, etc. Se conserva la numeración de la vista previa al omitir piezas.
- **Seleccionar todas** y **Desmarcar todas** permiten ajustar el lote sin eliminar guías. La página completa solo se añade si se activa **Incluir página completa**.
- Sin guías interiores válidas, se muestra «Añade una guía dentro de la página para dividir el diseño». La exportación normal sigue disponible.

## Ejemplo de aceptación

En una página de **6480 × 1920 px**, a escala 1×, colocar cinco guías verticales en 1080, 2160, 3240, 4320 y 5400 px.

| Configuración | Resultado esperado |
| --- | --- |
| Solo las cinco guías verticales | 6 archivos de 1080 × 1920 px |
| Añadir una guía horizontal en 960 px | 12 archivos de 1080 × 960 px |
| Desmarcar la primera pieza de esa cuadrícula | 11 archivos, del 02 al 12 |
| Duplicar una guía y pulsar Esc | Se conservan la guía original y el número de piezas |
| Con las reglas ocultas, crear una horizontal en Y = 960 px usando solo el teclado sobre el diseño inicial de seis piezas | La vista previa muestra 12 piezas y el lector de pantalla anuncia el total |

Al volver a unir todas las piezas PNG en su posición original, la imagen debe coincidir con la exportación completa a la misma escala, incluso cuando una fotografía atraviese varios cortes.

## Integración en Gafira

Añadir la opción al exportador existente y dejarla desactivada por defecto. Reutilizar las guías de la página activa, la vista previa y los ajustes de cada formato compatible con recorte. Aplicar cada rectángulo como límite de salida sobre el diseño original, sin crear páginas nuevas ni dividir los objetos editables.

## Adaptación a Gafira

Gafira es para cualquier persona que crea contenido, no solo para diseñadores. El camino corto son dos clics: abrir **Exportar** y activar **Dividir por guías**. Si la página aún no tiene guías, el mismo diálogo ofrece dividirla en partes iguales, sin tener que ir a crearlas.

- Las guías siguen siendo comunes a todas las páginas del documento (D-99, spec 060).
- Dividen PNG, JPEG, WebP, AVIF, SVG y PDF. PowerPoint, Excel y la impresión en mosaico no se dividen y lo dicen.
- Las piezas van a una carpeta con el nombre del diseño; si ya existe, se crea otra al lado, sin sobrescribir.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S156-01 | Cortes exactos: se ignoran guías repetidas, exteriores y sobre el borde; numeración por filas | 5 verticales en 6480 × 1920 dan 6 piezas; con una horizontal, 12 |
| S156-02 | Cada límite se redondea una vez a la escala elegida | Las piezas cubren la página sin huecos ni solapes |
| S156-03 | Cada exportador recorta sin tocar el documento | PNG, SVG y PDF por piezas |
| S156-04 | Unir las piezas PNG da la exportación completa | Píxeles idénticos, con efectos y fotos que cruzan |
| S156-05 | Los nombres respetan la numeración al omitir piezas | Sin la primera de 12 salen 11, del 02 al 12 |
| S156-06 | Repetir una guía a distancia fija, con los choques señalados | 4 copias a +1080 desde 1080 |
| S156-07 | Dividir en partes iguales, conservando las guías bloqueadas | «6 columnas» en un clic |
| S156-08 | Crear, duplicar, mover, bloquear y borrar solo con el teclado | Enter confirma, Esc no cambia nada |
| S156-09 | El diálogo muestra las piezas numeradas y rechaza lotes inválidos | Vista previa y botón «Exportar 6 piezas» |
| S156-10 | Las piezas llegan a su carpeta | Archivos con su nombre y tamaño |
| S156-11 | Sin guías interiores se explica y se ofrece dividir | La exportación normal sigue disponible |

## Evidencia

Pruebas `s156_*` en `gafira-geom`, `gafira-ports`, `gafira-engine`, `gafira-io-image`, `gafira-io-pdf`, `gafira-io-svg` y `gafira-ui`.

Revisión en la app, en claro y oscuro: menú Ver, tarjeta «Guías», menú de una guía y exportación real de 9 piezas PNG de 360 × 360 px.

2026-12-22: `cargo test --workspace --locked --no-fail-fast` 4518 pruebas en verde; clippy con `-D warnings`, `cargo fmt --check`, testkit con `ports` y los pasos de política de `ci.yml`, limpios.

## Límites conocidos

- Una exportación normal de imagen de más de 8192 px por lado no se puede dibujar de una vez, como antes de esta spec; dividida en piezas de hasta 8192 px sí.
