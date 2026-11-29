# 121 — Sombras: una sola sombra para todo, con tipos nuevos

> **Estado:** in-progress — 2026-11-29 — en curso en `feat/121-sombras`: dieciséis tipos y nueve estilos dibujados con su alcance, sombra dibujada (S120-08), conversión de las sombras de imagen y de letras, página «Sombra», PDF/SVG con vectores; falta arrastrar la sombra en el lienzo (S121-10), la sombra nativa en PPTX y la prueba del titular.
> Quinta spec de la serie. Sustituye las tres sombras actuales por una sola y
> añade los tipos que faltan, sin romper los documentos existentes.

## Objetivo

Que una forma, un texto o una imagen tenga la misma sombra, con los mismos
controles y el mismo resultado en el lienzo y en la exportación; que las
sombras actuales se puedan conservar o convertir sin perder su aspecto; y que
la aplicación gane sombras que hoy no tiene: contacto, perspectiva, ambiente y
multicapa.

## Alcance / no alcance

Alcance:

- Un solo `ShadowFinish` (117) para forma, texto, imagen y línea.
- Los catorce tipos de `ShadowKind`.
- La migración opt-in de la sombra de imagen (085) y de la sombra de letras
  (089) al nuevo modelo, con una vista previa antes de convertir.
- El alcance (`reach`) y el bleed exactos, para que la sombra no se corte.
- La exportación: sombra vectorial-conservadora en PDF/SVG cuando solo hay
  sombra; sombra nativa en PPTX cuando el tipo lo permite.
- Las sombras interiores (`overlay`) y las exteriores (`behind`).

No alcance:

- La sombra de la página en la interfaz (es un adorno del lienzo, no se
  exporta).
- Sombras animadas.
- Lentes, destellos y «pasar por detrás»: no son sombras.
- Cambiar el aspecto de las sombras existentes sin que el usuario lo pida.

## Dependencias

- Spec 117: `ShadowFinish`, `ShadowKind`, `FinishPlan` (`behind`, `overlay`,
  `flattened`), panel y caché.
- Spec 085: `ImageShadow`, `ShadowKind` de imagen y su `reach`/`bleed`.
- Spec 089: `TextEffectKind::Drop` y `Glow`.
- `gafira-raster`: `ParallelShadow` y `blur_plane` como referencia de
  implementación; no se usa `ParallelShadow` en nodos.
- `gafira-render`, `gafira-render-cpu`, `gafira-io-pdf`, `gafira-io-svg`,
  `gafira-io-pptx`.

## Nombres de producto

| `ShadowKind` | Español | English | Grupo |
| --- | --- | --- | --- |
| `Soft` | Sombra difusa | Soft shadow | Básicas |
| `Directional` | Sombra direccional | Directional shadow | Básicas |
| `Glow` | Resplandor | Glow | Básicas |
| `Outline` | Contorno | Outline | Básicas |
| `Gradient` | Sombra degradada | Gradient shadow | Básicas |
| `Contact` | Sombra de contacto | Contact shadow | Básicas |
| `Inset` | Hundido | Inset | Interiores |
| `InsetAndOuter` | Hundido con sombra | Inset and shadow | Interiores |
| `Halo` | Halo | Halo | Especiales |
| `Cutout` | Recorte | Cutout | Especiales |
| `Knockout` | Sombra recortada | Knockout | Especiales |
| `Perspective` | Sombra en perspectiva | Perspective shadow | Especiales |
| `Ambient` | Sombra ambiental | Ambient shadow | Especiales |
| `Layered` | Sombra multicapa | Layered shadow | Especiales |

En la interfaz no aparecen «drop shadow», «inset», «knock-out» ni «cutout».
Se dice «sombra», «hundido», «recorte» y «sombra recortada».

## Modelo

El de la 117. Esta spec fija el significado y los valores iniciales.

| Campo | Uso |
| --- | --- |
| `kind` | tipo de sombra |
| `color` | color de la sombra |
| `opacity` | 0–1 |
| `blur` | radio de la caída visible, 0–200 px |
| `distance` | separación, 0–500 px |
| `spread` | dilatación o radio del halo, 0–200 px |
| `angle_deg` | dirección, −180–180; 0 = derecha, 90 = abajo |
| `elevation_deg` | inclinación para direccional y perspectiva, 5–85 |
| `curve` | curvatura de la direccional, 0–1 |
| `layers` | capas de la multicapa, máximo 3 |
| `blend` | mezcla de la capa de sombra (Normal o Multiplicar) |
| `follows_artistic` | usa la silueta del acabado artístico |

### Valores iniciales

| Tipo | distance | blur | spread | opacity | angle | elevation | curve |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Sombra difusa | 12 | 18 | 0 | 0.45 | 45 | 45 | 0 |
| Sombra direccional | 40 | 12 | 0 | 0.45 | 45 | 35 | 0.3 |
| Resplandor | 0 | 24 | 8 | 0.55 | 0 | 45 | 0 |
| Contorno | 6 | 0 | 2 | 0.65 | 45 | 45 | 0 |
| Sombra degradada | 30 | 10 | 0 | 0.55 | 45 | 45 | 0 |
| Sombra de contacto | 4 | 8 | 0 | 0.45 | 90 | 45 | 0 |
| Hundido | 6 | 10 | 0 | 0.55 | 225 | 45 | 0 |
| Hundido con sombra | 10 | 14 | 0 | 0.55 | 45 | 45 | 0 |
| Halo | 0 | 6 | 12 | 0.60 | 0 | 45 | 0 |
| Recorte | 10 | 14 | 0 | 0.55 | 45 | 45 | 0 |
| Sombra recortada | 12 | 16 | 0 | 0.60 | 45 | 45 | 0 |
| Sombra en perspectiva | 60 | 18 | 0.6 | 0.50 | 90 | 30 | 0 |
| Sombra ambiental | 0 | 60 | 20 | 0.35 | 0 | 45 | 0 |
| Sombra multicapa | — | — | — | — | — | — | — |

La multicapa usa tres capas por defecto: cerca (distance 4, blur 4, opacity
0.35), media (12, 16, 0.25) y lejos (28, 40, 0.15).

## Algoritmo

### 1. Base común

Con la máscara `A`, su distancia con signo `d` (positiva dentro) y
`dir = (cos θ, sin θ)`:

```text
offset = dir * distance
A_shift = sample(A, p - offset)
A_spread = clamp(smoothstep(-spread - 1, -spread + 1, d), 0, 1)
sigma = blur / 3
S = blur(A_spread) * opacity
color = shadow_color premultiplicado
```

- El desenfoque es el de la 117 §2, reutilizando `blur_plane`.
- El spread se aplica antes del desenfoque, con la SDF, no con un filtro de
  máximo; así el borde queda suave y no se pixela.
- La composición es alfa normal; `blend = Multiply` multiplica el color de la
  sombra con lo que hay debajo, y solo se permite cuando el backend puede
  hacerlo (CPU y exportación; PDF/SVG lo aproximan con el color ya oscurecido).
- `follows_artistic` decide la máscara: la del acabado artístico (por defecto)
  o la original.

### 2. Sombras básicas

**Sombra difusa.** `S` desplazada y desenfocada; se dibuja detrás. Es la
sombra por defecto y la que usa la mayoría de los elementos.

**Sombra direccional.** La silueta se alarga en la dirección de la luz según la
inclinación. Con `φ = elevation`:

```text
length = clamp(distance / max(0.1, tan φ), 0, 500)
squash = clamp(sin φ, 0.2, 1)
M = R(θ) · scale(1 / max(0.2, tan φ), squash) · R(-θ)
A_warp = sample(A, M⁻¹ · (p - offset))
S = blur(A_warp) * opacity
```

`curve` añade una curvatura al extremo lejano:

```text
bend = curve * t² * 0.5 * length, t = distancia normalizada al objeto
p' = p + perpendicular(dir) * bend
```

El desenfoque es variable: tres bandas con `sigma` 0.6×, 1.0× y 1.4× desde el
objeto hacia el extremo; se mezclan con el mismo peso. El resultado se lee como
una sombra alargada que se separa y se suaviza.

**Resplandor.** Sin desplazamiento; `S = blur(A_spread) * opacity`. Se dibuja
detrás; el color claro produce un resplandor y el oscuro un halo sucio. El
`spread` lo separa del borde.

**Contorno.** Sombra dura: `S = A_spread(p - offset) * opacity`, sin
desenfoque (solo el antialias de 0.5 px). Se dibuja detrás y el elemento la
tapa en el centro; se ve como un contorno desplazado.

**Sombra degradada.** La sombra se desvanece hacia el extremo lejano:

```text
t = clamp(dot(p - center, dir) / length, 0, 1)
fade = 1 - smoothstep(0.15, 1.0, t)
S = blur(A_spread)(p - offset) * opacity * fade
```

Cerca del objeto es densa; lejos, casi invisible. Es la sombra de un objeto
que se apoya en una superficie.

**Sombra de contacto.** Se toma la banda inferior de la máscara, se desplaza
hacia abajo y se desenfoca poco:

```text
band = A * smoothstep(bottom - 0.25 * height, bottom, y)
S = blur(band)(p - (0, distance)) * opacity
```

No usa ángulo; la UI lo fija en 90°. Hace que el objeto «se apoye» en la
página.

### 3. Sombras interiores

**Hundido.** La sombra se pinta dentro de la silueta, en el lado opuesto a la
luz:

```text
inner = A * (1 - blur(A_spread)(p + offset))
S = inner * opacity
```

Se recorta a `A` y se dibuja **encima** del elemento (`overlay`). El resultado
es un borde interior oscuro en el lado de la luz, como un hueco.

**Hundido con sombra.** Suma el Hundido interior y una Sombra difusa exterior;
se dibujan en `overlay` y `behind` respectivamente.

### 4. Sombras especiales

**Halo.** Un anillo fuera del objeto:

```text
e = -d                       // distancia positiva fuera
ring = smoothstep(spread - blur, spread, e)
     * (1 - smoothstep(spread, spread + blur, e))
S = ring * opacity
```

No hay relleno dentro del anillo. `spread` es el radio y `blur` el grosor
suave. Se dibuja detrás.

**Recorte.** La sombra solo se ve fuera del objeto:

```text
S = blur(A_spread)(p - offset) * (1 - A) * opacity
```

El objeto se dibuja normal; la sombra parece un hueco alrededor. Se dibuja
detrás.

**Sombra recortada.** Como Recorte, pero el objeto no se dibuja: el
`flattened` contiene solo la sombra y el área del objeto queda transparente.
Es útil para crear siluetas.

**Sombra en perspectiva.** Se proyecta la silueta sobre un plano que pasa por
el borde inferior:

```text
anchor = (cx, bottom)
t = clamp((y - anchor.y) / max(1, distance), 0, 1)
scale = 1 + t * spread
src = ((x - cx) / scale + cx, (y - anchor.y) / max(0.2, sin φ) + bottom)
S = sample(A, src) * (1 - t) * opacity
sigma = blur/3 * (0.7 + 1.3 * t)
```

La sombra se ensancha y se suaviza al alejarse. Se dibuja detrás.

**Sombra ambiental.** Un halo grande y suave, sin desplazamiento, que oscurece
alrededor del objeto:

```text
S = blur(A_spread)(p) * opacity
S *= 1 + 0.4 * (1 - smoothstep(0, 2 * blur, -d))
```

La segunda línea refuerza la sombra cerca del borde. Se dibuja detrás y no
cambia el interior.

**Sombra multicapa.** Se renderizan hasta tres capas `Soft` con sus propios
`distance`, `blur`, `spread`, `opacity` y `angle`, de la más lejana a la más
cercana, y se componen en orden. Es una sola propiedad y un solo paso de
deshacer.

### 5. Alcance y bleed

| Tipo | `reach` en px |
| --- | --- |
| Difusa, degradada, recorte, recortada | `distance + spread + 3·sigma` |
| Direccional | `length + spread + 3·sigma` |
| Resplandor, ambiental | `spread + 3·sigma` |
| Contorno | `distance + spread + 1` |
| Contacto | `distance + 3·sigma` |
| Hundido | 0 (interior) |
| Hundido con sombra | `distance + spread + 3·sigma` |
| Halo | `spread + blur + 3·sigma` |
| Perspectiva | `distance + spread + 3·sigma + height·0.5` |
| Multicapa | máximo de sus capas |

`bleed = ceil(reach)` por lado; nunca menor que 1 px. Se acota a 4096 px. El
grafo y la exportación usan el mismo valor; si no, la sombra se corta.

### 6. Migración de las sombras existentes

Nada se convierte solo. El panel muestra la sombra heredada y un botón
**Convertir**; la conversión es un paso de deshacer y borra el campo antiguo.

| Origen | Destino | Campos |
| --- | --- | --- |
| Imagen `Glow` | Resplandor | color, opacidad, `blur = blur·lado_menor`, `spread = size·lado_menor` |
| Imagen `Drop` | Sombra difusa | color, opacidad, `distance = distance·lado_menor`, `blur`, ángulo |
| Imagen `Outline` | Contorno | color, opacidad, `spread = size·lado_menor` |
| Imagen `Curved` | Sombra direccional | `curve = 0.6`, `elevation = 35`, `distance` |
| Imagen `Floating` | Sombra ambiental | `spread`, `blur`, `opacity`, `distance` se pierde |
| Imagen `Angled` | Sombra direccional | `curve = 0`, ángulo y distancia |
| Imagen `Ground` | Sombra en perspectiva | `distance`, `spread`, `blur`, `opacity` |
| Texto `Drop` | Sombra difusa | `distance = distance/100·font_size`, `blur`, ángulo, color, opacidad |
| Texto `Glow` | Resplandor | `spread = 0.4·font_size`, `opacity = intensity/100`, color |

Las sombras de imagen heredadas se siguen dibujando con su código actual
hasta que se convierten; así un documento antiguo no cambia de aspecto. La
conversión se prueba comparando el antes y el después con tolerancia de
posición y opacidad, no de píxel exacto.

### 7. Exportación

- **PDF/SVG**: si solo hay sombra y el tipo es Difusa, Resplandor, Contorno o
  Direccional, se dibuja la sombra como imagen detrás y el vector o el texto
  original encima; el texto sigue siendo texto. Una sombra interior se dibuja
  como imagen recortada a la silueta (`overlay`). Una sombra que necesita
  aplanar (Recorte, Recortada, Perspectiva, Multicapa) rasteriza el elemento.
- **PPTX**: usa sombra nativa para Difusa y Resplandor sin `spread` ni acabado
  artístico; en el resto, imagen.
- **PNG/JPEG/WebP**: se renderiza a la resolución de exportación, con el bleed
  incluido.
- **Minituras y tarjetas**: usan el mismo `plan_finish`; la sombra se ve en la
  miniatura.

## Panel e interacción

- Sección **Sombra** del panel de la 117, con interruptor y «Quitar».
- Cuadrícula de tipos agrupada en **Básicas · Interiores · Especiales**, con
  una miniatura de 40 px.
- Controles dinámicos:
  1. **Color** y **Opacidad**.
  2. **Distancia** y **Ángulo** (dial).
  3. **Difuminado**.
  4. **Extensión** (spread).
  5. **Inclinación** (direccional y perspectiva).
  6. **Curvatura** (direccional).
  7. **Capas** (multicapa): tres filas con distancia, difuminado, extensión,
     opacidad y ángulo.
  8. **Seguir el dibujo** (si hay acabado artístico).
- Presets rápidos: **Suave**, **Direccional**, **Resplandor**, **Hundido**,
  **Recorte**, **Contacto**, **Ambiente**, **Multicapa**.
- La sombra se puede arrastrar en el lienzo para cambiar distancia y ángulo;
  la rueda cambia el difuminado. Cada gesto es un paso de deshacer.
- Si hay una sombra heredada, la sección muestra el aviso y el botón
  **Convertir**; la vista previa muestra el resultado antes de confirmar.
- En textos con `TextEffectKind::Drop` o `Glow`, el aviso ofrece **Convertir
  sombra de letras** y explica que se quitará el efecto de letras para no
  duplicar.
- La misma sección aparece para forma, texto, imagen y línea.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S121-01 | Modelo único | Forma, texto, imagen y línea usan `ShadowFinish`; un documento anterior conserva su sombra heredada |
| S121-02 | Básicas | Difusa, direccional, resplandor, contorno, degradada y contacto producen las formas descritas |
| S121-03 | Interiores | Hundido se recorta a la silueta y se dibuja encima; Hundido con sombra suma interior y exterior |
| S121-04 | Especiales | Halo es un anillo sin relleno; Recorte deja el objeto visible; Recortada lo oculta; Perspectiva y Ambient se dibujan detrás; Multicapa compone tres capas |
| S121-05 | Alcance | El bleed calculado cubre la sombra y no se corta en ningún tipo |
| S121-06 | Migración | Convertir una sombra de imagen o de letras conserva posición, color y opacidad dentro de la tolerancia y es un paso de deshacer |
| S121-07 | Herencia | Sin convertir, la sombra antigua se sigue viendo igual; el panel no la duplica |
| S121-08 | Exportación | PDF/SVG conservan texto y vectores con sombra difusa; PPTX usa sombra nativa cuando puede |
| S121-09 | Panel | La misma sección funciona para los cuatro tipos de nodo; los controles cambian con el tipo |
| S121-10 | Lienzo | Arrastrar la sombra cambia distancia y ángulo; la rueda cambia el difuminado; un gesto es un deshacer |
| S121-11 | Paridad | Lienzo y exportación coinciden con tolerancia 1/255 |
| S121-12 | Validación | Valores fuera de rango, no finitos o más de tres capas se rechazan |

## TDD

Casos que deben fallar primero:

1. `s121_01_legacy_image_shadow_renders_the_same` (regresión de la 085).
2. `s121_02_soft_shadow_is_offset_and_blurred`.
3. `s121_02_directional_shadow_grows_at_low_elevation`.
4. `s121_03_inset_is_clipped_to_the_mask` y `s121_03_inset_draws_over_the_base`.
5. `s121_04_halo_has_no_fill_inside`.
6. `s121_04_cutout_keeps_the_object_visible` y `s121_04_knockout_hides_it`.
7. `s121_04_perspective_widens_away_from_the_anchor`.
8. `s121_05_reach_covers_every_kind`.
9. `s121_06_converting_an_image_shadow_is_one_undo`.
10. `s121_06_converting_a_text_drop_removes_the_text_effect`.
11. `s121_08_pdf_keeps_text_with_a_soft_shadow`.
12. `s121_10_dragging_the_shadow_changes_distance_and_angle`.

## Evidencia para cerrar

- Pruebas en verde y gates de `AGENTS.md`.
- Tabla de los catorce tipos sobre una forma, un texto y una foto.
- Prueba del titular con un documento que tenga sombra de imagen y de letras:
  convertir una, comprobar que no se duplica y deshacer.
- Revisión de PDF y SVG con texto y sombra difusa.

## Riesgos y decisiones abiertas

- **Tres sombras actuales**: la de imagen, la de letras y `ParallelShadow`. La
  spec unifica la primera y la segunda con conversión opt-in; `ParallelShadow`
  queda como efecto de filtro, no como sombra de nodo. Si el titular quiere
  una migración automática, es un cambio de alcance.
- **Paridad exacta**: el desenfoque nuevo no es bit a bit el antiguo. La
  conversión se acepta por posición, color y opacidad; el documento antiguo no
  se toca hasta que el usuario convierte.
- **Sombra direccional**: la longitud a baja inclinación puede ser enorme; se
  acota a 500 px y el bleed a 4096 px. La UI avisa si se alcanza el límite.
- **PDF/SVG**: una sombra interior se rasteriza recortada; el texto sigue
  siendo texto, pero la sombra no es vectorial. Es una limitación conocida.
- **Nombres**: «Sombra», «Hundido», «Recorte» y «Sombra recortada» son la
  propuesta; el titular puede cambiarlos antes de implementar.

## Cambios del titular (2026-11-29)

- **Tipos nuevos**: «Eco» (`Echo`: tres copias del propio elemento a lo largo
  de la luz, cada una más tenue) y «Distorsión» (`Split`: dos copias duras a
  lados opuestos, de dos colores; campo `second`). Las letras con «Eco» y
  «Distorsión» de la spec 089 se convierten a ellos.
- **Grupo «Estilos»**: nueve estilos con nombre, que son un tipo con su color
  y sus valores: Radioactivo, Retro, Medianoche, Malibú, Chroma, Digital,
  Aura, VHS y Láser. «Atardecer» y «Metálico» de la referencia no son
  sombras (relleno degradado y relieve) y no se incluyen.
- **Sombra direccional**: la silueta se proyecta lejos de la luz conservando
  su ancho, no se aplasta ni se estira hacia atrás.
- **Contacto**: valores iniciales 8 / 12 / 0,6 (a 4 px quedaba tapada).
- **Alcance de lectura**: toda sombra lee la silueta hasta
  `distancia + extensión + difuminado`; sin ese margen «Hundido» mostraba
  una costura entre baldosas.
- **Editar imagen**: una sola sombra, la de «Efectos»; la antigua solo
  aparece, con «Convertir», en las imágenes que la traen.

