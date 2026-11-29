# 123 — Contornos: líneas y adornos que siguen la silueta

> **Estado:** in-progress — 2026-11-29 — en curso en `feat/123-contornos`: modelo, geometría, render vectorial y sección «Contorno» de «Efectos» con los trece tipos hechos; falta la prueba del titular y revisar el contorno en texto e imagen recortada dentro de la app.
> Sexta spec de la serie de efectos. Usa el panel «Efectos» de la 117 (D-133).

## Objetivo

Que cualquier forma, texto o imagen tenga un contorno que siga su silueta
—también la de una imagen recortada con fondo transparente, no el rectángulo
de la imagen—, desde una línea simple hasta contornos dobles, separados,
ondulados, en zigzag o hechos de estrellas, con color o degradado. El
contorno es vectorial cuando la exportación lo permite y se combina con
relieve, textura, efecto artístico, sombra y filtros sin interrumpirlos.

## Alcance / no alcance

Alcance:

- Una sección «Contorno» en «Efectos», con portada, «Ver todo», grupos,
  baldosas, «Ninguno» y ajustes, como Sombra, Relieve y Textura.
- Formas, textos, imágenes (también recortadas) y líneas.
- Contorno exterior, centrado o interior; separado del borde por una
  distancia, hacia fuera o hacia dentro.
- Color sólido o degradado lineal.
- Tipos (ver tabla) y sus ajustes.

No alcance:

- Contornos animados.
- Que la sombra la proyecte también el contorno (queda para una versión
  posterior; la sombra sigue la silueta del elemento).
- Grupos, marcos, QR, tablas, gráficos y 3D (igual que la 117).
- Formas de usuario como adorno; las formas son las incluidas.

## Dependencias

- Spec 117: `FinishStack`, panel y validación.
- Spec 121: página «Sombra» como patrón de la página y de los estilos.
- `gafira-raster`: `signed_distance`; un rasterizador de trazados propio
  (sin dependencia del backend).
- `gafira-render`: el grafo emite los pasos del contorno.
- `gafira-io-pdf`, `gafira-io-svg`: los rellenos de trazado ya son vectores.

## Tipos

| `OutlineKind` | Español | Grupo | Qué es |
| --- | --- | --- | --- |
| `Solid` | Línea | Básicos | una línea continua |
| `Double` | Doble | Básicos | dos líneas con espacio entre ambas |
| `Inner` | Interior | Básicos | una línea dentro, separada del borde |
| `Offset` | Separado | Básicos | una línea fuera, separada del borde |
| `Dashed` | Discontinuo | Líneas | rayas |
| `Dotted` | Punteado | Líneas | puntos redondos |
| `Stitched` | Cosido | Líneas | puntadas cortas, separadas del borde |
| `Wavy` | Ondulado | Creativos | una línea en onda |
| `Zigzag` | Zigzag | Creativos | una línea en dientes de sierra |
| `Shapes` | Con formas | Creativos | estrellas, cuadrados, triángulos, círculos o corazones a lo largo |
| `Sticker` | Pegatina | Creativos | banda ancha (blanca) y una línea fina por fuera |
| `Bands` | Bandas | Creativos | varias bandas alternando dos colores |
| `Neon` | Neón | Creativos | una línea con su resplandor |

## Modelo

`OutlineFinish` en `FinishStack` (campo `outline`, opcional; los documentos
anteriores no cambian):

| Campo | Uso | Rango |
| --- | --- | --- |
| `kind` | tipo | |
| `color` | color | |
| `gradient` | segundo color del degradado; sin él, color sólido | |
| `gradient_angle_deg` | dirección del degradado | −360–360 |
| `second` | segundo color (pegatina, bandas) | |
| `width` | grosor de la línea, unidades del documento | 0,5–100 |
| `position` | exterior, centrado o interior | |
| `distance` | separación del borde, hacia fuera (+) o dentro (−) | −200–200 |
| `gap` | espacio entre líneas (doble, bandas) | 0–100 |
| `count` | líneas de las bandas | 2–6 |
| `dash` | largo de raya o paso de puntos y formas | 1–200 |
| `amplitude` | altura de la onda o del diente | 0–100 |
| `wavelength` | largo de la onda o del diente | 2–400 |
| `shape` | estrella, cuadrado, triángulo, círculo, corazón | |
| `size` | tamaño de las formas | 1–200 |
| `opacity` | opacidad | 0–1 |

## Algoritmo (D-136)

1. **Silueta**, una vez por elemento al construir el grafo, en coordenadas
   de la página: los trazados de la forma o de las letras, o el alfa de la
   imagen decodificada (umbral 0,5). Se rasteriza a una rejilla de la caja
   del elemento más su margen, a 2 muestras por unidad del documento y como
   mucho 2048 por lado.
2. **Distancia con signo** de la rejilla (la de la 117).
3. **Curvas de nivel** con cuadrados en marcha a la distancia pedida
   (`distance ± width/2` según la posición), unidas en polilíneas cerradas y
   suavizadas; pasan a trazados de `kurbo` en la página.
4. **Adornos** sobre la polilínea, por longitud de arco: rayas y puntos,
   onda (desplazamiento por la normal con un seno), zigzag (triangular),
   formas estampadas con la tangente.
5. **Pasos**: rellenos de trazado (`FillPath` o `FillGradient`) después del
   elemento; el contorno exterior no tapa el elemento y el interior va
   encima, como en un contorno real.
6. Mismo resultado en el lienzo y en la exportación; PDF y SVG lo guardan
   como vectores.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S123-01 | Silueta | Una imagen recortada recibe el contorno de su forma, no de su rectángulo; una forma y un texto, el de su trazado, con los huecos de las letras |
| S123-02 | Posición y distancia | Exterior, centrado e interior caen donde dicen; la distancia separa la línea del borde hacia fuera o hacia dentro |
| S123-03 | Tipos | Cada tipo produce su geometría (doble: dos anillos; discontinuo: rayas del largo pedido; ondulado y zigzag: amplitud y largo; con formas: formas al paso pedido) |
| S123-04 | Color | Sólido y degradado con su ángulo |
| S123-05 | Vector | PDF y SVG guardan el contorno como trazado |
| S123-06 | Combinación | Con relieve, textura, efecto artístico, sombra y filtros, todos se ven |
| S123-07 | Panel | Sección «Contorno» con portada, grupos, baldosas, «Ninguno», ajustes y estilos |
| S123-08 | Validación | Valores fuera de rango o no finitos se rechazan |
| S123-09 | Paridad | Lienzo y exportación coinciden (1/255) |

## TDD

1. `s123_08_outline_values_are_checked` (modelo).
2. `s123_01_a_cutout_image_is_outlined_by_its_shape` (silueta del alfa).
3. `s123_02_positions_and_distance` (curvas de nivel).
4. `s123_03_kinds_make_their_geometry` (adornos por longitud de arco).
5. `s123_05_pdf_keeps_the_outline_as_a_path`.
6. `s123_09_canvas_and_export_match`.

## Evidencia esperada

Pruebas en verde y gates de `AGENTS.md`; tabla de los tipos sobre una forma,
un texto y una imagen recortada; prueba del titular.

## Riesgos y decisiones abiertas

- **Precisión**: la curva de nivel sale de una rejilla; con 2 muestras por
  unidad el error es de medio punto o menos, invisible a la escala habitual.
- **Coste**: la silueta se rasteriza una vez por elemento y versión; se
  cachea por clave de contenido.
- **Sombra del contorno**: fuera de alcance en esta versión.

## Implementación (2026-11-29)

- Geometría en `gafira-raster/src/outline.rs`: rejilla, distancia con signo,
  curvas de nivel orientadas (relleno no-cero), anillos, rayas, puntos,
  ondas, zigzag y formas por longitud de arco. Un nivel se desplaza una
  milésima de px para que una distancia que cae justo en él (un borde recto
  a medio px) no deje la curva indecisa.
- Render en `gafira-render/src/outline.rs`: la silueta sale de los pasos del
  propio elemento (trazados, letras, alfa de la imagen) y se trabaja desde
  un origen entero cercano, así la posición en la página no cambia ningún
  bit; los pasos van después de la capa del elemento.
- Paridad: Línea y Con formas coinciden al 1/255; en Ondulado la cinta se
  cruza a sí misma en astillas en las curvas cerradas y la precisión simple
  del rasterizador puede cambiar algún px suelto (≤ 0,1 %).
- Tests: `s123_08` (modelo), `s123_01`, `s123_02`, `s123_03` y
  `dots_go_round_a_rectangle` (geometría), `s123_01_an_image_is_outlined_by_its_alpha`
  (render), `s123_05` (PDF), `s123_07` (panel), `s123_09` (paridad).

