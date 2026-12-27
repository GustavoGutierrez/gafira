# 177 — Infografías con datos

> **Estado:** in-progress — 2026-12-26 — en curso en `feat/176-web-e-infografias`.

## Objetivo

Una persona inserta un indicador, lo conecta a su hoja, la actualiza el mes siguiente y exporta, sin rehacer el diseño.

## Alcance / no alcance

Alcance: componentes, datos vinculados con copia dentro del `.gaf`, gráficos con datos difíciles, infografía vertical, mapas del mundo, de regiones y de países, mini gráficas, bloques de lista y doce ejemplos.

No alcance: sincronización en la nube, tableros en vivo y publicación web interactiva.

## Dependencias

Spec 083 (gráficos), 104 (tabla de lote), 143 (archivos), 153 (diagramas), 156 (dividir por guías). Decisión D-114.

## Inventario

| ID | Estado antes | Dónde | Cambio mínimo |
| --- | --- | --- | --- |
| I1 | Parcial: anillo, arco, barra y medidor sin mínimo, meta ni unidad | `gafira-doc/chart.rs`, `gafira-chart`, `chart_templates.rs` | Bloque `indicator` opcional y tres tipos nuevos: tarjeta, pictograma y comparación |
| I2 | Parcial: tabla de lote única; un gráfico copia los datos y pierde el origen | `gafira-doc/data.rs`, `gafira-bulk`, `sheets.rs` | Tablas con clave, vínculo en el gráfico y actualización en una operación |
| I3 | Parcial: 28 tipos con ejes y leyenda | `gafira-chart` | Avisos de datos, línea de referencia y color por clave |
| I4 | Ausente | — | Secciones con posición local en la página |
| I5 | Ausente | — | Geometrías locales con procedencia |
| I6 | Ausente | `make_templates.rs` | Paquete de ejemplos sintéticos |

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S177-01 | Proporción. | `(45,0,60)` da 0,75; `(120,0,100)` da 1; `(2,0,0)` no da nada. Limitar afecta al dibujo: 120 de 100 se escribe 120 %. |
| S177-02 | Barra, anillo, arco y medidor. | Valor, mínimo, máximo y meta; de 35 a 80 de 100 el anillo pasa a 80 % y 288° con el mismo estilo; la meta se marca. |
| S177-03 | Tarjeta de resultado. | Número, unidad, descripción y referencia; la variación lleva signo y una flecha, no solo color; con referencia cero dice «Sin base de comparación». |
| S177-04 | Pictograma. | 7 de 10 llena siete símbolos; 7,5 llena además medio; el texto equivalente dice la cantidad exacta. |
| S177-05 | Comparación. | Antes y después en la misma escala desde cero, con diferencia absoluta y relativa. |
| S177-06 | Sin dato. | Un valor vacío dice «Sin dato»; el lienzo nunca muestra `NaN` ni infinito. |
| S177-07 | Archivos anteriores. | Un gráfico sin indicador se guarda con los mismos bytes que antes. |
| S177-08 | Elementos → Infografías. | Miniaturas con datos marcados como ejemplo; se encuentran con «porcentaje», «meta» y «personas»; restablecer el estilo conserva los datos. |
| S177-09 | Vínculo. | Tabla, columna clave, clave y campo; claves vacías o repetidas se rechazan en vínculos de un registro. |
| S177-10 | Actualizar datos. | El cambio se calcula en una copia, se muestra antes y se aplica como un paso; un error no cambia nada y dice fila, campo y solución. |
| S177-11 | Copia dentro del `.gaf`. | Sin el archivo de origen el proyecto abre y exporta la última copia; la ruta absoluta no se guarda en el proyecto. |
| S177-12 | Copia para compartir. | Conserva los valores visibles sin tabla, rutas ni versiones anteriores. |
| S177-13 | Datos difíciles. | La dona rechaza negativos o suma cero y propone barras; una serie no une puntos que faltan sin pedirlo; el color sigue a la clave al reordenar. |
| S177-14 | Infografía vertical. | Secciones de 300, 400 y 200: si la primera crece 50, la tercera empieza en 750 y el total es 950; al deshacer, 700 y 900. |
| S177-15 | Cortes. | Dividir en páginas o carrusel no pierde ni duplica objetos y pregunta si un bloque no cabe. |
| S177-16 | Mapa. | Geometrías locales con licencia, fuente y fecha; se une por código textual; las filas sin región se muestran antes de aplicar; sin dato no es cero. |
| S177-17 | Ejemplos. | Doce, dos por categoría, con datos sintéticos y abiertos en un perfil limpio. |
| S177-18 | Más mapas (pedido del titular, 2026-12-26). | 31 mapas: mundo, siete regiones y 23 países por divisiones; cada región se reconoce por su código y por su nombre en español o en inglés; al cambiar de mapa los datos propios se conservan y se avisa de lo que no encaja. |
| S177-19 | Mini gráficas (pedido del titular, 2026-12-26). | Línea, área, barras, saldo, anillo y reparto, sin ejes y pequeñas; en línea, área y barras se resalta el último dato y es el único que se escribe. |
| S177-20 | Bloques de lista (pedido del titular, 2026-12-26). | Ocho: pasos numerados, consejos, tarjetas, números grandes, pasos en fila, lista de tareas, franjas y razones; se encuentran con «consejos» y «viñetas» y siguen el tema de la página. |
| S177-21 | Añadir y quitar elementos. | El nuevo va al final, con el aspecto, el número y el color que le tocan, dentro de la página y en un paso de deshacer; quitar devuelve la lista anterior; una lista desarmada a mano no se toca. |
| S177-22 | Todo desde Infografías. | El panel muestra listas, gráficos y diagramas útiles, «Ver todo» abre su panel y la búsqueda encuentra también gráficos y diagramas. |
| S177-23 | Nota sobre los límites (pedido del titular, 2026-12-27). | Junto a los mapas, en Infografías y en los ajustes de un mapa, se lee en español o en inglés que los límites son los de Natural Earth y no expresan una posición sobre la soberanía de ningún territorio. La nota no se dibuja en el diseño. |

## Evidencia

2026-12-26, todo en local, sin publicar.

- Pruebas `s177_*` en `gafira-doc`, `gafira-edit`, `gafira-bulk`, `gafira-chart`, `gafira-format`, `gafira-ui` y `apps/gafira`: proporción y 288°, 7 y 7,5 de 10, claves vacías y repetidas, hoja reordenada, columna que falta, copia sin origen, copia para compartir, secciones y carrusel, mapa por código y los doce ejemplos en los dos idiomas.
- Pruebas de propiedades: `EditSections`, `SetTables` y el historial con secciones (`Flowed`), con y sin instantáneas.
- Los mapas nuevos y las mini gráficas se dibujaron con el motor de la aplicación y se miraron en imagen.
- El panel Infografías, los ocho bloques y la tabla de datos del gráfico (el color y el gotero, completos en columnas y filas) se dibujaron con el código de la interfaz y se miraron en imagen.
- Los doce ejemplos (24 archivos) se miraron en imagen. El mapa y el mapa de calor también.
- Gates: suite completa, 4857 pruebas en verde y 8 ignoradas; clippy sin avisos; formato; `cargo deny`; `sync_agents --check`; reglas de capas y de comandos de `ci.yml`.
- Web: la sección de infografías está en «Novedades» y solo se publica cuando `tested.version` llega a 2.7.0 (`brought`, en `capabilities.ts`); `astro dev` la muestra siempre. «Recursos» lista dos paquetes gratuitos de iconos ya publicados en el CDN.
- Corrección (S97-11, pedido del titular): los iconos de los paquetes se desplazan con la lista de Elementos → Iconos; la prueba `s97_11_a_large_package_scrolls_with_the_icons` falla con el código anterior.

Falta: revisar en la aplicación los paneles Secciones, Eje, Vincular y Mapa en los dos idiomas y temas, repetir allí la aceptación integrada (mes 1, mes 2, guardar, reabrir y PDF), y la aceptación del titular.

## Límites

- Hay 31 mapas. En Colombia, Malpelo va unido a su departamento; en otros países se omiten islas muy lejanas y pequeñas.
- Los límites entre países son los de Natural Earth, que dibuja quién controla cada territorio; no toman partido en disputas (Malvinas, Crimea, Sahara Occidental, Cachemira).
- Los nombres de las regiones están en español e inglés.
- El mapa del mundo no escribe nombres al principio: no caben.
- Un nombre que no cabe en su departamento no se dibuja y el panel lo cuenta; se puede mover fuera.
- Una lista conserva al menos dos elementos: con menos no se reconoce. Si se mueven sus partes por separado, los botones desaparecen.
- Al cortar entre secciones, las piezas del carrusel pueden tener alturas distintas.
- Las cifras de los doce ejemplos son de muestra y cada página lo dice.

## Riesgos y decisiones abiertas

- Una versión anterior no conoce los tipos nuevos y rechaza el archivo al abrirlo, sin modificarlo.
- La licencia de las geometrías de los departamentos se comprueba antes de incluirlas.
