# 120 — Acabado artístico: lápiz, tinta, acuarela y más

> **Estado:** in-progress — 2026-11-29 — en curso en `feat/120-acabado-artistico`: doce medios, trazo por distancia al borde (D-135), relleno, carga de color, papel, onda, texto pequeño, página «Acabado artístico» de «Efectos» y aplicación a selección, página y nuevos hechos; S120-08 espera a la sombra de la spec 121; falta la prueba del titular.
> Cuarta spec de la serie. Usa el modelo y el panel de la 117.

## Objetivo

Que cualquier forma, texto o imagen se pueda convertir en un dibujo a mano
—lápiz, carboncillo, acuarela, óleo, rotulador, tinta, grabado— sin perder el
original: el acabado es un ajuste que se enciende y se apaga, no un cambio
destructivo. La audiencia no tiene por qué saber jerga de ilustración; elige un
medio y ve el resultado.

## Alcance / no alcance

Alcance:

- Los doce medios de `ArtisticMedium`.
- El contorno con pincel: grosor, dureza, color, solape, transparencia de capa
  y tamaño relativo.
- El relleno con pincel: trazo, multicapa, intensidad y carga de color.
- El papel, la onda del borde y el tratamiento de la sombra.
- La aplicación global, a la selección y a los elementos nuevos.
- Los interruptores para textos e imágenes.
- La legibilidad de textos pequeños.

No alcance:

- Grupos, marcos, QR, tablas, gráficos y 3D.
- Pinceles animados o simulación física de pintura.
- Pinceles, papeles o presets que no sean originales de Gafira; los pinceles
  y papeles incorporados son procedurales y originales.
- La sombra externa: la pone la spec 121; aquí solo se procesa su aspecto.

## Dependencias

- Spec 117: `ArtisticFinish`, `plan_finish`, panel y caché.
- Spec 121: la sombra que este acabado puede ondular, recortar o texturizar.
- `gafira-raster`: `ImageView`, `blur_plane`, `half_width`, SDF.
- `gafira-text`: los contornos de las letras para el trazo.

## Nombres de producto

| `ArtisticMedium` | Español | English | Se reconoce por |
| --- | --- | --- | --- |
| `Pencil` | Lápiz | Pencil | trazo fino gris y papel con grano |
| `Charcoal` | Carboncillo | Charcoal | trazo grueso, negro y difuminado |
| `Watercolor` | Acuarela | Watercolor | bordes suaves, manchas y papel húmedo |
| `Oil` | Óleo | Oil | trazos largos, color saturado y brillo |
| `Marker` | Rotulador | Marker | color plano, borde duro y solape |
| `Crayon` | Crayón | Crayon | trazo roto y relleno ceroso |
| `Ink` | Tinta | Ink | línea negra y relleno por umbral |
| `Engraving` | Grabado | Engraving | rayado fino y monocromo |
| `Gouache` | Gouache | Gouache | color opaco y borde suave |
| `ColoredPencil` | Lápiz de color | Colored pencil | rayado de color y grano |
| `DryBrush` | Pincel seco | Dry brush | trazos rotos y poca cobertura |
| `InkWater` | Tinta y agua | Ink and water | línea de tinta con manchas |

En la interfaz no aparece jerga de ilustración ni nombres internos de pinceles.
Se dice «medio», «trazo», «relleno» y «papel».

## Modelo

El de la 117. Esta spec fija el uso de cada campo.

| Campo | Uso |
| --- | --- |
| `medium` | preset de medio; cambia los valores iniciales de los demás |
| `intensity` | fuerza global del acabado |
| `outline_width` | grosor del contorno, en px del documento |
| `outline_hardness` | dureza del contorno (0 suave, 1 seco) |
| `outline_color` | color fijo, color del objeto u oscurecido |
| `outline_brush` | pincel del contorno |
| `overlap` | los trazos se solapan |
| `use_layer_alpha` | el contorno respeta la transparencia de la capa |
| `size_relative` | el pincel crece con el tamaño del elemento |
| `fill_brush` | pincel del relleno |
| `multisample` | varias muestras por píxel para un trazo fino |
| `fill_intensity` | intensidad relativa del relleno |
| `paint` | tipo de pintura del relleno |
| `thinning` | disolvente: aclara y transparenta |
| `smear` | arrastre del color fuera del borde |
| `wave` | onda del borde |
| `paper` | papel |
| `paper_strength` | fuerza del papel |
| `wave_strength` | onda global; 0–200 |
| `shadow_wave` | la sombra se ondula |
| `shadow_clamp` | la sombra se vuelve dura |
| `shadow_texturize` | la sombra usa el pincel de relleno |
| `apply_to_text` | el texto editable recibe el acabado |
| `apply_to_images` | las imágenes reciben el acabado |
| `small_text` | los textos pequeños se procesan con más detalle |
| `seed` | semilla del ruido y de los trazos |

### Valores iniciales por medio

| Medio | outline_width | outline_hardness | fill_intensity | thinning | paper | paper_strength | wave |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Lápiz | 2 | 0.7 | 0.55 | 0.15 | Grain | 0.55 | 8 |
| Carboncillo | 6 | 0.9 | 0.70 | 0.10 | Rough | 0.70 | 18 |
| Acuarela | 2 | 0.2 | 0.60 | 0.55 | Watercolor | 0.65 | 28 |
| Óleo | 5 | 0.8 | 0.90 | 0.05 | Canvas | 0.30 | 12 |
| Rotulador | 3 | 1.0 | 0.95 | 0.00 | Smooth | 0.10 | 2 |
| Crayón | 4 | 0.6 | 0.65 | 0.05 | Grain | 0.75 | 16 |
| Tinta | 3 | 1.0 | 0.80 | 0.00 | Smooth | 0.05 | 2 |
| Grabado | 1 | 1.0 | 0.75 | 0.00 | Smooth | 0.05 | 0 |
| Gouache | 4 | 0.5 | 0.90 | 0.10 | Canvas | 0.25 | 6 |
| Lápiz de color | 3 | 0.6 | 0.65 | 0.05 | Grain | 0.60 | 10 |
| Pincel seco | 5 | 0.8 | 0.50 | 0.20 | Rough | 0.70 | 22 |
| Tinta y agua | 3 | 0.8 | 0.70 | 0.45 | Watercolor | 0.60 | 30 |

El medio fija estos valores al elegirlo; después el usuario puede ajustarlos.
Cambiar de medio no borra los ajustes manuales de las demás secciones: cada
medio guarda su propio estado por nodo.

## Algoritmo

### 1. Entradas

- RGBA premultiplicado del elemento, su máscara y la SDF de la 117.
- Luminancia `Y = 0.2126R + 0.7152G + 0.0722B` en lineal.
- Color base por píxel y color del objeto (el color dominante del relleno).
- Semilla estable del nodo y del stack.

### 2. Contorno

1. Extraer el contorno de la máscara: los píxeles donde `|d| <= 0.75 px`.
2. Ordenarlos en una polilínea por vecindad de 8; si hay varios contornos
   (letras, huecos), se procesan todos.
3. Re-muestrear a `spacing = max(1, brush_size * 0.25)` px a lo largo del
   contorno.
4. Para cada muestra:
   - `t` = tangente; `n` = normal.
   - Jitter de posición `±brush_size * 0.15`, de ángulo `±12°` y de tamaño
     `±10%`, con el PRNG de la semilla.
   - Estampar el pincel: una máscara de alfa `B(u,v)` del pincel, rotada por
     `atan2(t) + jitter`, escalada por `brush_size` y con dureza
     `pow(B, 1 + 4*(1 - hardness))`.
   - Acumular con `max` si `overlap`, con `over` si no.
5. Color del contorno:
   - `Fixed(c)`: `c`.
   - `Object`: el color base del píxel.
   - `Darker`: el color base multiplicado por 0.55.
6. `use_layer_alpha`: multiplicar el contorno por la máscara; si no, el
   contorno se ve aunque la capa sea transparente.
7. `size_relative`: `brush_size = outline_width * (min(box_w, box_h) / 512)`,
   acotado a `0.5..=4×` el grosor base.

El contorno de un texto sale de los contornos de las letras, no de la caja.

### 3. Relleno

El relleno sustituye el color plano por una textura de trazos:

1. **Campo de flujo**:
   - En formas y textos, `F = dirección global` (por defecto 35°) mezclada con
     un curl noise de baja frecuencia.
   - En imágenes, `F = perpendicular(∇Y)` mezclada con la global; así los
     trazos siguen los bordes de la foto.
   - `F` se normaliza y se suaviza con un desenfoque de 2 px.
2. **LIC** (line integral convolution) para cada píxel:
   ```text
   acumulado = 0
   for k in -K/2..K/2:
       p_k = p + F * (k * step)
       acumulado += sample_color(p_k) * kernel(k)
   fill = acumulado / suma_kernel
   ```
   `K = 12`, `step = max(1, brush_size * 0.5)`, kernel triangular.
3. **Multicapa**: si `multisample`, se repite el LIC con `S` desplazamientos
   subpíxel y fases de ruido distintas (`S = 4` vista previa, `16`
   exportación) y se promedian. Sin multicapa, `S = 1`.
4. **Intensidad**: `fill_intensity` mezcla el relleno con el color base:
   `color = mix(base, fill, fill_intensity)`. Un valor bajo deja ver el color
   original; uno alto lo sustituye.
5. **Pintura**: `paint` modula la respuesta del relleno:
   - `Wash`: baja saturación y contraste.
   - `Marker`: saturación alta y borde duro.
   - `Watercolor`: sangrado de baja frecuencia y borde más oscuro.
   - `Acrylic`: opaco y contrastado.
   - `Chalk`: grano y poca cobertura.
   - `Oil`: trazos largos, saturación alta y brillo.
   - `Gouache`: opaco y plano.
   - `Pencil`: trazos cortos y grano.
   - `ColoredPencil`: como Pencil, con el color base.
   - `Ink`: umbral de luminancia y tinta sólida.
   - `InkWater`: tinta más el sangrado de acuarela.
   Los medios de la tabla eligen el `paint` correspondiente; el usuario puede
   cambiarlo en «Avanzado».

### 4. Carga de color

- **Disolvente** (`thinning`): `color = mix(color, white, thinning * 0.5)` y
  `alpha *= 1 - 0.35 * thinning`; la pintura se aclara y se transparenta.
- **Arrastre** (`smear`): se mezcla con una versión desenfocada del color a lo
  largo del flujo, con peso `smear` y preservando los bordes:
  `color = mix(color, blur_along(F), smear)`.
- **Onda** (`wave`): el borde se desplaza con fBm de baja frecuencia:
  `p' = p + n * wave * fbm(p / 64, seed)`; el desplazamiento se aplica a la
  máscara antes del contorno, no al color.

### 5. Papel

- Se muestrea el papel en espacio del documento, con escala fija (no depende
  del zoom).
- `color = color * (1 - paper_strength * (1 - paper))` (multiplicar) y se
  añade un poco de grano con `overlay`.
- Un papel de usuario se trata como una imagen de luminancia; uno procedural
  se genera con fBm y una función de transferencia.
- El papel no cambia el alfa.

### 6. Sombra dibujada

Si la spec 121 añade una sombra al mismo elemento:

- `shadow_wave`: la máscara de la sombra se desplaza con el mismo fBm de la
  onda, con la mitad de fuerza.
- `shadow_clamp`: la caída desenfocada se convierte en un umbral duro:
  `alpha = smoothstep(0.45, 0.55, alpha)`.
- `shadow_texturize`: la sombra se multiplica por el pincel de relleno y por el
  papel, para que no parezca un degradado digital.
- `follows_artistic` de la sombra decide si se usa la silueta acabada o la
  original.

### 7. Onda global

`wave_strength` desplaza la muestra final en la dirección de la normal del
borde:

```text
p' = p + N * wave_strength * 0.01 * fbm(p / 48, seed)
```

`0` no desplaza; `>100` produce una onda poco realista y la UI lo advierte.
La onda no cambia la caja del elemento; el bleed la absorbe.

### 8. Textos pequeños

Si la altura de las letras es menor de 24 px en dispositivo:

- `outline_width` se reduce a `max(0.75, min(outline_width, glyph_height / 12))`.
- El jitter baja a la mitad y `multisample` sube a 8.
- El relleno usa `K = 6` y un paso menor.
- El papel baja a `paper_strength * 0.5`.
- Si `small_text` está apagado, se aplica el acabado normal y la UI avisa de
  que puede perder legibilidad.

### 9. Aplicación

- **Global**: se aplica a todos los elementos de la página que admiten
  acabado; los nuevos lo heredan hasta que se cambie. Es una acción con
  confirmación y un solo paso de deshacer para toda la página.
- **Selección**: solo a los nodos seleccionados; un paso de deshacer.
- **Nuevos**: el estilo activo se copia a los elementos que se creen después.
- `apply_to_text` y `apply_to_images` excluyen esos tipos del acabado global;
  el nodo conserva su stack, pero el render lo ignora. La UI lo muestra como
  «excluido».

### 10. Determinismo y escala

- Los pinceles se dimensionan en unidades del documento y se rasterizan a la
  escala del render; la vista previa y la exportación deben producir el mismo
  dibujo, no el mismo número de píxeles.
- La semilla no depende de la escala; el jitter se genera en espacio del
  documento.
- El resultado es reproducible bit a bit para la misma semilla, stack y escala.

## Panel e interacción

- Sección **Acabado artístico** del panel de la 117, con interruptor y
  «Quitar».
- Cuadrícula de doce medios con una miniatura de 48 px; la seleccionada se
  marca.
- Controles:
  1. **Fuerza** (0–1).
  2. **Trazo**: grosor, dureza, color (Objeto / Oscuro / Fijo) y «Solapar».
  3. **Relleno**: intensidad, multicapa y tipo de pintura (Avanzado).
  4. **Color**: disolvente, arrastre y onda.
  5. **Papel**: papel y fuerza.
  6. **Ondulación** (0–200) con aviso por encima de 100.
  7. **Sombra dibujada**: ondular, endurecer, texturizar.
  8. **Aplicar a textos**, **Aplicar a imágenes**, **Texto pequeño legible**.
  9. **Restablecer** vuelve a los valores del medio.
- En la cabecera de la sección: **Aplicar a toda la página**, **Aplicar a la
  selección** y **Aplicar a los nuevos**. La primera pide confirmación y avisa
  de cuántos elementos se van a cambiar.
- La baldosa de vista previa muestra una forma redondeada y «Aa» con el medio
  actual.
- Un texto con el acabado activo sigue siendo editable; al escribir, el
  acabado se recalcula.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S120-01 | No destructivo | Encender y apagar el acabado devuelve exactamente el color y el alfa originales |
| S120-02 | Contorno | El contorno sigue el borde de la máscara, incluidos los huecos de las letras; el color Objeto y Oscuro se distinguen |
| S120-03 | Pincel | El estampado es determinista con la misma semilla; el solape cambia la densidad como se describe |
| S120-04 | Relleno | El LIC sigue el flujo; multicapa reduce el ruido; la intensidad mezcla con el color base |
| S120-05 | Medios | Los doce medios producen resultados distinguibles (histograma de luminancia y saturación) y sus valores iniciales son los de la tabla |
| S120-06 | Carga de color | El disolvente aclara y transparenta; el arrastre mezcla sin cruzar bordes; la onda desplaza el borde |
| S120-07 | Papel | El papel cambia el grano sin cambiar el alfa; la fuerza 0 no cambia nada |
| S120-08 | Sombra | Ondular, endurecer y texturizar cambian la sombra como se describe |
| S120-09 | Aplicación | Global, selección y nuevos funcionan; textos e imágenes se excluyen con sus interruptores; todo es un paso de deshacer |
| S120-10 | Texto pequeño | Un texto de 12 px sigue siendo legible; el aviso aparece si se apaga |
| S120-11 | Determinismo | La misma semilla, stack y escala producen bytes idénticos; la escala no cambia el dibujo |
| S120-12 | Paridad | El lienzo y la exportación coinciden con tolerancia 1/255 |

## TDD

Casos que deben fallar primero:

1. `s120_01_turning_off_restores_the_base`.
2. `s120_02_outline_follows_the_mask_and_its_holes`.
3. `s120_03_the_brush_stamp_is_deterministic`.
4. `s120_04_lic_follows_the_flow_field` y `s120_04_multisample_reduces_variance`.
5. `s120_05_the_mediums_are_distinct`.
6. `s120_06_thinning_lightens_and_smear_stays_inside_edges`.
7. `s120_07_paper_zero_is_identity`.
8. `s120_08_clamped_shadow_is_harder`.
9. `s120_09_global_apply_is_one_undo`.
10. `s120_10_small_text_stays_legible`.
11. `s120_11_same_seed_same_bytes`.

## Evidencia para cerrar

- Pruebas en verde y gates de `AGENTS.md`.
- Tabla de los doce medios sobre una forma, un texto y una foto, revisada
  visualmente.
- Prueba del titular con un dibujo de varias formas y un título.

## Riesgos y decisiones abiertas

- **Coste**: el LIC con 16 muestras es lo más caro del pipeline. La vista
  previa usa 4 y la exportación 16; si el presupuesto no se cumple, se reduce
  `K` antes que la calidad del color.
- **Imágenes**: aplicar un medio a una foto puede producir un resultado poco
  útil; la UI lo permite y avisa, no lo prohíbe. Los medios de tinta y grabado
  son los que mejor funcionan.
- **Texto pequeño**: el acabado puede volver ilegible un texto de 8 px. El
  modo «Texto pequeño legible» lo evita; si se apaga, es una decisión del
  usuario.
- **Pinceles**: los incorporados son procedurales; un pincel de usuario se
  guarda como asset.
- **Nombres**: «Acabado artístico», «Medio», «Trazo» y «Relleno» son la
  propuesta; el titular puede cambiarlos antes de implementar.

## Implementación (2026-11-29)

Lo que hay y en qué se aparta del texto de arriba:

- **Trazo (D-135)**: banda de la distancia con signo al borde, con dureza,
  grano del pincel, temblor de posición y grosor y una segunda pasada si
  «Solapar»; no hay polilínea ni estampado muestra a muestra.
- **Ruido sobre el elemento**: todo el ruido se mide en unidades del
  documento desde la esquina de la caja del elemento, no de la página; el
  lienzo dibuja el elemento movido a una esquina y así coincide con la
  exportación (S120-12). Los campos lentos (flujo, onda, manchas) van en una
  rejilla de 4 px sobre el elemento, igual en cada baldosa.
- **Coste**: multicapa toma 4 muestras en vista previa y 8 en exportación
  (no 16), con `K = 8`; sin multicapa, 1 muestra y `K = 12`. Medido en un
  megapíxel: unos 0,5 s sin multicapa y 1,8 s con ella.
- **Aplicar a textos / a imágenes**: deciden a qué elementos llegan
  «Aplicar a toda la página» y «Aplicar a los nuevos»; un elemento que tiene
  el acabado lo dibuja siempre (aplicar a la selección también llega a
  textos e imágenes). No hay marca «excluido».
- **Aplicar a los nuevos** es un paso de deshacer propio, después del que
  creó el elemento; no se aplica al abrir otro documento ni al deshacer.
- **Medios**: elegir un medio pone sus valores y conserva a dónde se aplica,
  la semilla y la sombra dibujada; no se guarda un estado por medio y nodo.
- **Pinceles y papeles del usuario** (`BrushSource::Asset`,
  `PaperSource::Asset`) se dibujan como el pincel redondo y el papel de
  grano hasta que haya forma de elegirlos.
- **Sombra dibujada** (S120-08): los tres interruptores se guardan; se verán
  cuando la spec 121 dibuje la sombra.
- **Texto pequeño**: la altura de las letras se estima como 0,7 × el tamaño
  de la letra más pequeña del texto, a la escala del render.

## Evidencia

- Tests: `s120_05_the_initial_values_of_each_medium` (gafira-doc);
  `s120_01`, `s120_02`, `s120_03`, `s120_04` (dos), `s120_05`, `s120_06`,
  `s120_07`, `s120_10`, `s120_11` en `gafira-raster/src/finish/artistic_tests.rs`;
  `s120_05`, `s120_09`, `s120_10` del panel; `s120_09_global_apply_is_one_undo`
  del editor; `s120_12_canvas_and_export_match` (lienzo y exportación, 1/255,
  escalas 1 y 2).
- Pendiente: S120-08 (spec 121), la tabla visual de los doce medios y la
  prueba del titular.

