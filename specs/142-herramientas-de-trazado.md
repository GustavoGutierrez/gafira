# 142 — Herramientas de trazado en Formas: rejilla, Curva, Polilínea, Arco y Espiral

> **Estado:** in-progress — 2026-12-18 — Pedido por el titular, con una maqueta de la rejilla. Implementado: rejilla de cuatro columnas, Curva, Polilínea, Arco y Espiral; pruebas `s142_*` en verde y prueba en la app real (Xephyr) de las cuatro herramientas. Pendiente: la prueba del titular, y Dibujo inteligente en su propia spec.

## Objetivo

Que Elementos → Formas reúna las herramientas para dibujar trazados en una rejilla de botones con icono y nombre, y que, además de Pluma y Dibujo libre, se puedan crear curvas suaves, polilíneas, arcos y espirales sin manejar tiradores Bézier. Gafira está pensada para quien no domina el dibujo vectorial: colocar unos puntos debe bastar.

## Alcance / no alcance

Alcance:

- **Rejilla de herramientas** bajo el título de Formas, en cuatro columnas: Pluma, Dibujo libre, Curva y Polilínea en la primera fila; Arco y Espiral en la segunda.
- **Curva:** cada clic pone un punto y el trazado pasa suave por todos.
- **Polilínea:** cada clic pone un punto unido al anterior por un tramo recto.
- **Arco:** tres clics, inicio, fin y un punto por el que pasa.
- **Espiral:** un arrastre desde el centro, con el número de vueltas en la barra.
- El resultado de todas es una forma de trazado como la de la Pluma (spec 128): se edita con «Editar puntos» y lleva el mismo contorno.

No alcance (pendiente):

- **Dibujo inteligente** (reconocer un dibujo a mano y convertirlo en una figura exacta): necesita su propia spec.
- **Pincel vectorial** de grosor variable: Dibujo (spec 079) ya tiene pinceles.
- Atajos de teclado para las herramientas nuevas.

## Dependencias y supuestos

- Pluma, «Curva suave» y «Editar puntos» (spec 128): Curva y Polilínea usan el borrador de la Pluma; Curva coloca sus puntos como «Curva suave» y Polilínea como esquinas.
- Dibujo libre (spec 128): la Espiral sigue el mismo ciclo de pulsar, arrastrar y soltar.
- Iconos propios de Gafira en `assets/icons/gafira/` (spec 037), contornos rellenos.
- Las herramientas de trazado y las de Dibujo (spec 079) se excluyen: tomar una suelta las demás.

## Requisitos

| ID | Requisito |
| --- | --- |
| S142-01 | **Rejilla.** Las herramientas de trazado van en una rejilla de cuatro columnas bajo el título de Formas. Cada botón mide unos 68 × 56 px, con el icono de 24 px y el nombre centrado debajo (11–12 px) y esquinas de 8 px; todo el botón responde al clic. Estados: normal, sin fondo; al pasar, fondo gris suave; activo, fondo menta suave con borde menta; deshabilitado, al 40 % de opacidad. La pista de cada botón dice qué hace y su atajo, si lo tiene. |
| S142-02 | **Curva.** Cada clic pone un punto y el trazado pasa suave por todos, sin tiradores; arrastrar no los saca. Enter o doble clic la terminan abierta; un clic en el primer punto la cierra; Retroceso quita el último punto; Esc la cancela. |
| S142-03 | **Polilínea.** Cada clic pone un punto unido al anterior por un tramo recto; arrastrar no saca tiradores. Mayús gira el tramo en pasos de 45°. Termina, cierra, quita y cancela como la Curva. |
| S142-04 | **Arco.** El primer clic pone el inicio, el segundo el fin y el tercero un punto por el que pasa el arco, que entonces se crea. Entre clics se ve la línea o el arco que saldría hacia el puntero. Si los tres puntos están alineados, sale una línea recta del inicio al fin. Retroceso quita el último punto y Esc cancela. |
| S142-05 | **Espiral.** Se pulsa en el centro y se arrastra: la distancia da el radio exterior y la dirección, dónde acaba la espiral. Al soltar se crea. La barra fija las vueltas, de 1 a 10 (3 por omisión), que se guardan mientras dura la sesión. Un arrastre de menos de 4 px de pantalla no crea nada. |
| S142-06 | **Resultado.** Cada herramienta crea una forma de trazado nombrada como la herramienta, con el contorno de la Pluma, en un solo paso de deshacer, y la herramienta sigue en la mano para la siguiente. Una forma cerrada lleva el relleno de Formas; una abierta, ninguno. |
| S142-07 | **Exclusión.** Tomar una herramienta de trazado suelta la que estuviera en la mano (terminando su borrador como hace la Pluma) y devuelve Dibujo a «Seleccionar». Tomar una herramienta de Dibujo las suelta todas. V y Esc vuelven a seleccionar. |

## Criterios de aceptación

- **CA-01 (S142-02):** tres clics y Enter dan una forma abierta cuyo trazado pasa por los tres puntos sin esquina en el del medio.
- **CA-02 (S142-03):** cuatro clics y Enter dan una forma de tres tramos rectos.
- **CA-03 (S142-04):** el arco por (0,0), (100,0) y (50,50) es medio círculo de radio 50 que pasa por los tres; con tres puntos alineados sale una línea.
- **CA-04 (S142-05):** una espiral de 3 vueltas y radio 100 empieza en el centro, acaba a 100 px de él y da tres vueltas.
- **CA-05 (S142-07):** con la Curva en la mano, tomar la Polilínea la cambia; tomar un pincel de Dibujo suelta la herramienta.

## Pruebas

- Unitarias de la geometría (`path_tools`): arco por tres puntos, puntos alineados y espiral (`s142_*`).
- Del editor: modos de la Pluma por herramienta, exclusión entre herramientas y con Dibujo (`s142_*`).
- Iconos dentro de su rejilla (`s37_02`).

## Definition of Done

- Requisitos S142-01 a S142-07 implementados con sus pruebas en verde.
- `cargo fmt`, clippy sin avisos y `cargo test` del crate en verde.
- Textos en español e inglés.
- CHANGELOG y `specs/README.md` al día.
- Prueba del titular en la app.
