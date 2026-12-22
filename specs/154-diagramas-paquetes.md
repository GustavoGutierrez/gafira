# 154 — Diagramas: paquetes `.gafpack`, pasos que se acomodan, tema de la página y medidores con valor

> **Estado:** in-progress — 2026-12-21 — Pedido por el titular tras la 153. Hecho y verificado en `feat/154-diagramas-paquetes`; falta la prueba del titular.

## Objetivo

La spec 153 dejó 46 diagramas editables con tres límites: al añadir un paso no se abre hueco, los colores no siguen el tema de la página y los medidores no tienen un valor que cambiar. Además, la categoría no se puede ampliar con paquetes. Esta spec quita los tres límites y hace que los diagramas se puedan guardar, empaquetar en un `.gafpack`, instalar y usar como los incluidos. Los 46 diagramas siguen dentro del programa.

## Alcance / no alcance

Alcance:

- **Paquetes.** Tipo de paquete `diagrams`, recurso `diagram` y sección «Diagramas», con el manifiesto 1.3. Los diagramas de los paquetes instalados salen en el panel, en su grupo y en la búsqueda, junto a los incluidos.
- **Crear sin programar.** «Guardar como diagrama…» desde una selección la añade a «Mis diagramas»; «Crear paquete…» hace un `.gafpack` con ellos. `scripts/gafpack.py` también construye y revisa paquetes de diagramas (y los firma, como los demás).
- **Pasos.** Con una forma conectada seleccionada: «Añadir paso», «Añadir rama» y «Quitar paso»; el resto del diagrama se acomoda.
- **Tema.** Los diagramas siguen el tema de la página, y se puede desactivar para cada uno.
- **Medidores.** Un control de valor por medidor mueve la aguja o el tramo y cambia su número.
- Al duplicar o pegar formas con sus conectores, los de la copia se pegan a las formas de la copia (antes seguían pegados a las originales).

No alcance:

- Un motor que recoloque desde cero un diagrama hecho a mano: los pasos abren o cierran hueco, no cambian la composición elegida.
- Imágenes, tablas, gráficos o fuentes dentro de un diagrama guardado (v1: formas, textos, líneas y grupos).
- Firmar desde la app: la clave privada solo la usa el script.

## Dependencias y supuestos

- Specs 097 y 112 (paquetes y firma), 136 (tema por roles), 152 (conectores), 153 (diagramas).
- Las posiciones de los hijos de un grupo están en coordenadas de página (D-35) y un conector pegado calcula sus extremos al leerse, así que mover una forma basta para que su flecha la siga.

## Decisiones de diseño

- **Abrir hueco, no recomponer.** Añadir un paso corta el diagrama por el borde de la forma en la dirección del flujo: lo que queda después se desplaza, los fondos y carriles que cruzan el corte se alargan. Así ninguna forma que no se solapaba pasa a solaparse. Si el diagrama deja de caber en la página, se reduce entero.
- **Dónde cae lo nuevo.** El paso va detrás de la forma elegida y se queda con todo lo que salía por ese lado; tras una forma final sale por un lado al que no llega ninguna flecha. La rama prueba los sitios junto a sus hermanas, antes y después, y al final del diagrama, y se queda con el primero que ningún conector ajeno atraviesa. Los codos que cruzarían la forma nueva giran a su lado y las curvas en S se vuelven a trazar. No se ofrece un paso donde no tiene sitio: la espina de un pescado o un centro con flechas por los cuatro lados.
- **El medidor se describe a sí mismo.** Cada pieza (aguja, tramo lleno, tramo vacío, color fijo) guarda en el documento su centro, sus radios, su arco y su valor en su propia caja. Cambiar el valor vuelve a dibujar solo esas piezas, aunque el medidor esté movido, escalado o girado, y conserva sus colores. Campo aditivo: un documento sin medidores escribe los mismos bytes.
- **Tema por enlaces, no recoloreando** (regla de la 136): cada pintura enlaza con un rol al insertarse. Los tramos de color de un medidor no enlazan: rojo, ámbar y verde significan algo.
- **Un diagrama es datos del documento.** El fichero guarda los mismos nodos que un proyecto, y se valida con las mismas reglas que un documento antes de aceptarlo. Nada de un paquete se ejecuta.

### Formato `gafira.diagram`, versión 1

Un JSON en el paquete, nombrado por `definition`:

| Campo | Contenido |
| --- | --- |
| `schema`, `version` | `"gafira.diagram"`, `1` |
| `name` | `{es, en}`; sin él vale el nombre del recurso |
| `group` | `process`, `lanes`, `hierarchy`, `ideas`, `analysis`, `comparison`, `stages`, `education` o `gauges` |
| `share` | la parte de la página que ocupa como mucho, de 0.05 a 1 (0.8 si falta) |
| `nodes`, `roots` | los nodos, como en un proyecto, y los de arriba, en orden |
| `words` | opcional: `{"en": {"Inicio": "Start"}}`, el texto de cada párrafo en el otro idioma |

Límites: 2 MiB, 400 nodos, solo grupos, formas, textos y líneas, sin archivos externos; los conectores se pegan a nodos del propio diagrama.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S154-01 | Medidor en el modelo. | Una pieza con medidor se guarda, se carga y se valida; cambiar el valor y volver deja la misma pieza; el centro del medidor no se mueve aunque la pieza esté escalada o girada. |
| S154-02 | Valor. | Con un medidor seleccionado, «Valor» mueve la aguja o los tramos y actualiza su número; un gesto es un paso de deshacer. |
| S154-03 | Tema. | Un diagrama insertado en una página con tema toma sus colores, con sus textos legibles; sin tema se ve como siempre; «Seguir el tema» lo activa y lo quita. |
| S154-04 | Añadir paso y rama. | La forma nueva copia el aspecto de la elegida y queda conectada; no se solapa con ninguna ni queda bajo un conector ajeno; el diagrama sigue dentro de la página; un paso de deshacer. |
| S154-05 | Quitar paso. | La forma y sus flechas se van, la anterior queda unida a todas las siguientes y el hueco se cierra si está libre. |
| S154-06 | Fichero de diagrama. | Todo diagrama incluido pasa por el formato y vuelve igual; uno inválido (versión, límites, nodos no admitidos, conexiones rotas, números no finitos) se rechaza. |
| S154-07 | Paquete. | Un paquete `diagrams` 1.3 se valida, se instala y sus diagramas se insertan como los incluidos; un manifiesto anterior con diagramas se rechaza. |
| S154-08 | Mis diagramas. | «Guardar como diagrama…» lo deja en el panel tras reiniciar; se puede borrar. |
| S154-09 | Crear paquete. | «Crear paquete…» escribe un `.gafpack` que Gafira y `gafpack.py check` aceptan. |
| S154-10 | Copias. | Duplicar o pegar un diagrama deja sus conectores pegados a la copia. |

## Casos TDD

- `s154_01_*` en `gafira-doc` y `gafira-edit`; `s154_02..06_*`, `s154_10_*` en `gafira-ui`; `s154_07..09_*` en `gafira-ui` y `apps/gafira`; `tests/test_gafpack.py` para el script.

## Evidencia esperada

Pruebas `s154_*` en verde, gates de `AGENTS.md`, la prueba en la app real y la del titular.

## Evidencia

2026-12-21, en `feat/154-diagramas-paquetes`:

- `cargo test --workspace --locked --no-fail-fast`: 4450 pasan, 0 fallan, 4 omitidas. Tras el último ajuste visual (muestras de color alineadas), `cargo test -p gafira-ui --lib --locked`.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny --offline check`, los pasos de política de `ci.yml`, `gafira-testkit` con `ports` y `tools/sync_agents.py --check`: sin fallos.
- `python3 tests/test_gafpack.py`: 9 pasan. Un paquete hecho con el código de la app y los 46 diagramas pasa `gafpack.py check`.
- App real: insertar, añadir y quitar paso, añadir rama, deshacer, valor del medidor, seguir el tema (la página en blanco cambia con el diagrama), «Guardar como diagrama…», «Mis diagramas» e instalar un paquete hecho con el script.
- Sin comprobar en pantalla: escribir los datos de «Crear paquete…» (el entorno de prueba no recibe teclas).

## Riesgos y decisiones abiertas

- Una versión anterior de Gafira abre un proyecto con medidores como formas normales y pierde su valor al guardar.
- «Crear paquete…» pone como versión mínima la de la app que lo crea. Los diagramas salen en la 2.2.0, que es lo que exige el script: un paquete hecho con una compilación de prueba 2.1.0 no pasa `gafpack.py check` por esa versión mínima.
- Los temas tienen dos acentos: un diagrama de muchos colores usa menos al seguir el tema.
