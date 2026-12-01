# 130 — Gemas: efecto y pincel

> **Estado:** in-progress — 2026-12-01 — Efecto «Gema» en Relieve y pincel «Gemas» en Dibujo implementados y probados en la app. Pendiente de la prueba del titular. Propuesta del titular.

## Objetivo

Que cualquiera pueda convertir una forma en una piedra tallada de su propio color, y pintar con gemas: un pincel que, en vez de una línea, deja una hilera de gemas de distintas formas y colores, sin que un trazo largo pese en el documento ni en el procesador.

## Alcance / no alcance

Alcance:

- **Efecto «Gema»** en «Efectos» → «Relieve», familia de volúmenes:
  - «Gema brillante»: tabla central, anillo de estrella, facetas principales y facetas del filo.
  - «Gema tallada»: bandas escalonadas que siguen el contorno hasta una tabla plana.
  - Funciona con cualquier silueta (círculo, corazón, estrella, gota, texto) y toma el color del elemento.
  - Usa la intensidad y la dirección de la luz del relieve.
- **Pincel «Gemas»** en «Dibujo»:
  - Formas: redondas, ovaladas, cuadradas, corazones, estrellas, gotas, rombos y «Variadas».
  - Color: uno elegido o «Variados» (nueve colores de gema).
  - Talla: brillante o tallada. Grosor (12–160 px) y separación (40–300 %).
  - Arrastrar deja una hilera; un clic deja una gema.

No alcance (pendiente):

- Perlas, flores y otras formas del pincel.
- Editar las gemas de un trazo una a una después de soltarlo.
- Otros pinceles artísticos que estampen motivos.
- Sombra propia de cada gema del trazo (se puede añadir al trazo entero desde «Efectos»).

## Modelo

- **`ReliefKind` gana `Gem` y `GemStep`.** No usan ancho ni profundidad. Un documento sin ellos conserva sus bytes.
- **El trazo del pincel es un elemento de imagen**: un PNG a 2 px por px de página (lado máximo 4096 px) guardado en el proyecto, insertado en un solo paso de deshacer. No hay tipo de nodo nuevo.

## Rendimiento

- Cada gema del pincel es un sello: la silueta tallada una sola vez a 128 px por forma, color y talla, con copias a 64 y 32 px, y guardada en memoria.
- Mientras se dibuja, el lienzo solo coloca texturas ya subidas. Al soltar, el trazo se compone una vez.
- Un trazo deja como máximo 3000 gemas.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S130-01 | Efecto «Gema». | Conserva la cobertura y el tono del elemento. Las facetas de un anillo dan luces distintas y el lado hacia la luz es más claro. Con intensidad 0 deja el elemento igual. La misma semilla da la misma gema (`s130_01_*`). |
| S130-02 | Gemas a lo largo del trazo. | Una gema cada grosor × separación; un clic deja una. El mismo trazo da las mismas gemas al dibujarlo y al guardarlo. «Variadas» mezcla formas y colores; con un color elegido todas lo llevan (`s130_02_*`). |
| S130-03 | Sellos y trazo como imagen. | Un sello se talla una vez y se reutiliza; una gema pequeña sale de una copia menor. El trazo es un PNG cuya caja contiene todas las gemas, a 2 px por px de página (`s130_03_*`). |

## TDD

Lógica crítica con pruebas primero:

- **Tallado:** `gafira-raster`, `finish::gem::tests`.
- **Reparto, sellos e imagen del trazo:** `gafira-ui`, `gems::tests`.

El resto se probó a mano en la app: tarjeta del pincel, ajustes, vista en vivo, trazo guardado como imagen y recuperación del proyecto.
