# 153 — Diagramas prediseñados: flujo, análisis, comparación, etapas y medidores

> **Estado:** in-progress — 2026-12-21 — Pedido por el titular con capturas de referencia. En curso en `feat/152-conectores` junto a la 152, de la que depende.

## Objetivo

Una categoría nueva, «Diagramas», en «Elementos», con una galería de diagramas prediseñados listos para editar: diagramas de flujo de procesos, decisiones y algoritmos, carriles por responsable, organigramas, mapas mentales, análisis (FODA, matriz 2×2, espina de pescado), comparaciones (Venn, en T, pros y contras), etapas (embudo, pirámide, ciclo, línea de tiempo) y medidores. Cada diagrama llega a la página como formas con texto unidas por conectores de la spec 152, todo editable, en un paso de deshacer. Los ejemplos cubren usos de empresa, ingeniería, diseño y educación, en estilos distintos.

## Alcance / no alcance

Alcance:

- `gafira-ui`:
  - «Diagramas» en la cuadrícula de «Elementos», con su icono y su nombre en español e inglés;
  - el panel: grupos con «Ver todo», búsqueda por nombre y miniaturas dibujadas del diagrama real, en caché;
  - clic o arrastre inserta el diagrama en un grupo normal (se puede desagrupar), escalado a la página y centrado en ella o en el punto de soltar, seleccionado, en un paso de deshacer;
  - los conectores quedan pegados a sus formas (spec 152): mover una forma arrastra sus flechas;
  - el texto de ejemplo, en el idioma de la interfaz (español o inglés);
  - catálogo por grupos: Procesos, Carriles, Jerarquía, Ideas, Análisis, Comparación, Etapas, Educación y Medidores.
- Estilos distintos entre diagramas: clásico de ingeniería, pastel con borde negro, contorno de color, plano moderno, oscuro.
- Medidores: arcos o círculos de tramos de color con aguja y centro, como formas editables.

No alcance:

- Que el diagrama siga el tema de la página (spec 136): los colores son los del estilo del diagrama.
- Reordenar o reorganizar un diagrama automáticamente al añadir pasos.
- Diagramas con datos (eso es «Gráficos», spec 083).
- Notaciones formales completas (BPMN, UML).

## Dependencias y supuestos

- Spec 152 (conectores con recorrido, texto en la línea, extremos pegados), spec 055 (texto en formas), spec 054/096 (formas de diagrama de flujo del panel «Formas»), spec 083 (patrón del panel de gráficos).
- `InsertNodes` asigna los identificadores en preorden (el grupo primero, luego sus hijos en orden), así que los conectores pueden pegarse a formas del mismo diagrama antes de insertarlo.

## Decisiones de diseño

- **Catálogo en código.** Cada diagrama se describe con un pequeño constructor (formas, textos, conectores, en un lienzo de diseño propio) y se escala al insertarlo; así el diagrama, su miniatura y su inserción salen de la misma descripción.
- **Texto de ejemplo bilingüe en el catálogo.** El contenido de un diagrama es texto del documento, no de la interfaz: cada texto lleva su versión en español y en inglés; el nombre del diagrama y de su grupo sí van en los ficheros de idioma.
- **Un grupo normal.** El diagrama se inserta agrupado para moverlo entero, pero se puede desagrupar y editar pieza a pieza.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S153-01 | Categoría. | «Diagramas» aparece en «Elementos» y abre su panel con grupos, «Ver todo», búsqueda y vuelta atrás. |
| S153-02 | Catálogo. | Al menos 36 diagramas en los nueve grupos, cada uno con nombre en español e inglés y contenido en los dos idiomas; ningún nombre repetido. |
| S153-03 | Construcción. | Cada diagrama se construye con formas válidas (números finitos, tamaños positivos), todos sus conectores pegados a formas del propio diagrama y todas las formas dentro de su lienzo. |
| S153-04 | Inserción. | Insertar un diagrama añade un grupo con sus piezas, escalado dentro de la página, seleccionado y en un paso de deshacer; sus conectores siguen a sus formas al moverlas. |
| S153-05 | Miniaturas. | Cada diagrama tiene una miniatura dibujada de su contenido real, guardada en caché. |
| S153-06 | Medidores. | Los medidores se dibujan con tramos de arco de color, aguja y centro, como formas editables. |

## Casos TDD

- `s153_02_*` en `crates/gafira-ui` (diagramas): catálogo completo, nombres únicos, textos en los dos idiomas.
- `s153_03_*`: cada diagrama valida como documento; los conectores apuntan a formas del diagrama; todo dentro del lienzo.
- `s153_04_*` en el editor: insertar es un paso de deshacer, el grupo queda seleccionado y dentro de la página; mover una forma mueve el extremo de su flecha.
- `s153_06_*`: los tramos de un medidor cubren su arco sin huecos ni solapes.

## Evidencia esperada

Pruebas `s153_*` en verde, gates de `AGENTS.md`, capturas de la galería y de diagramas insertados, y la prueba del titular.

Evidencia (2026-12-21):

- 46 diagramas en los nueve grupos, en español e inglés, en estilos distintos (clásico, pastel con borde negro, contorno de color, plano, oscuro).
- Pruebas `s153_*` en verde. Además de lo pedido, comprueban en los dos idiomas que el texto de cada forma cabe dentro de su contorno sin cortar palabras.
- Los 46 diagramas revisados a la vista en los dos idiomas (`GAFIRA_DIAGRAMS=<carpeta>` con `s153_05_every_diagram_has_a_picture` los escribe como PNG).
- App real (pantalla anidada): la tarjeta «Diagramas», la galería con sus miniaturas, insertar con un clic, deshacer, y arrastrar un medidor a la página.
- La revisión destapó un rodeo de los codos entre formas cercanas; arreglado en la spec 152.
- Un diagrama ocupa hasta el 80 % de la página; un medidor, hasta la mitad.
- Gates: `cargo fmt --check`, clippy del workspace con `-D warnings`, `cargo test --workspace --locked --no-fail-fast` (334 grupos en verde, 0 fallos) y `cargo deny check`. Después de arrancar la suite solo cambiaron el tamaño de los medidores y cuatro nombres; se repitieron clippy y las pruebas `s153_*` y de textos.
- Falta: la prueba del titular.

## Riesgos y decisiones abiertas

- Si el titular quiere que los diagramas sigan el tema de la página, se añade con roles (spec 136) en otra spec.
- El tamaño del catálogo hace crecer el código del panel; si crece mucho, se pasa a ficheros de datos.
