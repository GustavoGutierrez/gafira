# 119 — Textura: imagen, color y relieve en la superficie

> **Estado:** in-progress — 2026-11-28 — en curso en `feat/119-textura`: núcleo, panel «Efectos» a la izquierda (D-133), página Textura, perspectiva en el lienzo y once materiales incluidos (D-134) hechos; falta la prueba del titular. Pendiente: el crédito de IA en «Acerca de».
> Tercera spec de la serie. Usa el modelo y el panel de la 117.

## Objetivo

Que una persona no diseñadora pueda poner una imagen, un papel o un relieve
sobre cualquier forma, texto o imagen, moverlo y girarlo con las manos, y
elegir si se ve como color, como relieve o como transparencia. Sin jerga de
mapas de bits ni de normales.

## Alcance / no alcance

Alcance:

- Las texturas procedurales originales de Gafira y las imágenes del usuario.
- Los siete modos de `TextureMode`, con sus nombres llanos.
- La transformación de la textura: escala, giro, desplazamiento y perspectiva
  de cuatro esquinas, con asas en el lienzo.
- El muestreo bilineal y bicúbico, el repetido, el espejo y el ajuste.
- La altura y el relieve: luminancia, desenfoque, mapas de relieve y el canal
  verde invertido.
- La transparencia por luminancia.
- El guardado de la textura en el `.gaf` por hash de contenido.

No alcance:

- Texturas, pinceles o presets que no sean originales de Gafira; las
  texturas incorporadas son procedurales y originales.
- Texturas animadas o video.
- Refracción real; el cristal de la 118 no refracta el fondo.
- Relieve con textura: la 118 activa el desplazamiento; esta spec implementa
  el muestreo.

## Dependencias

- Spec 117: `TextureFinish`, `TextureSource`, `plan_finish`, panel y caché.
- Spec 118: `TexturedRelief` usa `warp_uv`.
- `gafira-doc`: `AssetRef`, tabla de assets, validación.
- `gafira-raster`: `ImageView`, `blur_plane`, `half_width`.
- `gafira-io-image` para decodificar el asset.

## Nombres de producto

| `TextureMode` | Español | English | Qué hace |
| --- | --- | --- | --- |
| `Color` | Color | Color | pinta la textura sobre el color base |
| `Relief` | Relieve | Relief | usa la textura como altura y la ilumina |
| `ReliefColor` | Relieve con color | Textured relief | altura iluminada y color de la textura |
| `ReliefSoft` | Relieve suave | Soft relief | altura desenfocada antes de iluminar |
| `Height` | Altura | Height | altura sin costura, sin color |
| `ImageRelief` | Relieve de imagen | Image relief | mapa de relieve listo, con color opcional |
| `ImageReliefSoft` | Relieve de imagen suave | Soft image relief | mapa de relieve suavizado |
| `Transparency` | Transparencia | Transparency | la luminancia decide qué se ve |

En la interfaz no aparecen «bump map», «normal map» ni «height map». El modo
«Relieve de imagen» explica «Imagen que ya trae el relieve; el verde se puede
invertir».

## Modelo

El de la 117. Esta spec fija el significado de cada campo.

| Campo | Uso |
| --- | --- |
| `source` | textura procedural o imagen del usuario |
| `mode` | qué se hace con la textura |
| `scale` | repeticiones sobre la caja del elemento; 1 = una vez |
| `rotation_deg` | giro de la textura |
| `offset_x`, `offset_y` | desplazamiento en px del documento |
| `perspective` | cuatro esquinas en el espacio local, de 0 a 1; ninguna usa la identidad |
| `mix` | 0 = color base, 1 = textura |
| `screen` | aclara en lugar de mezclar |
| `light_azimuth_deg`, `light_elevation_deg` | luz del relieve |
| `depth` | altura del relieve |
| `invert` | invierte la altura o la transparencia |
| `flip_y` | invierte el canal verde del mapa de relieve |
| `wrap` | repetir, espejo o ajustar |
| `blend` | mezcla de la capa de textura |

### Texturas incorporadas

Doce texturas procedurales, generadas en tiempo de ejecución y reproducibles
por semilla; no se guardan píxeles ni se copian de ningún sitio:

| Grupo | Texturas |
| --- | --- |
| Papel | `Paper`, `Grain` |
| Tela | `Canvas`, `Fabric` |
| Piedra | `Stone`, `Cracks` |
| Madera | `Wood` |
| Metal | `Metal` |
| Naturaleza | `Clouds`, `Noise` |
| Formas | `Dots`, `Lines` |

Cada una se genera con value noise/fBm, una función de transferencia y un
patrón propio; el resultado es una imagen de 512 × 512 con ajuste sin costura
(se genera con coordenadas periódicas). La semilla es fija por textura; el
usuario no la edita en v1.

### Materiales incluidos (D-134)

Once materiales en imagen, sin costura, vienen con la app: papel acuarela,
lino rústico, roble envejecido, concreto agrietado, aluminio cepillado, oro,
plata, bronce, cobre, latón y acero inoxidable. Están en `assets/textures/`
en WebP a 1024 px; diez traen su mapa de altura, que los modos de relieve
usan en lugar del brillo del color. El documento guarda solo su nombre
(`TextureSource::Material`); la app los pone en el almacén de contenido al
arrancar. En el panel van primero en su grupo (Papel, Tela, Piedra, Madera,
Metal), antes de las procedurales.

Las imágenes del usuario se importan con `Importar imagen`, se decodifican a
RGBA, se limitan a 8192 px por lado y se guardan en la tabla de assets del
`.gaf` con su hash. Si el asset falta al cargar, la validación falla con
`MissingAsset`; la UI ofrece sustituirlo o quitar la textura.

## Algoritmo

### 1. Espacio de la textura

La textura se mapea sobre la caja local del elemento con una homografía. Las
cuatro esquinas de la textura, en el cuadrado unitario, son:

```text
q0 = (0, 0)   q1 = (1, 0)   q2 = (1, 1)   q3 = (0, 1)
```

Sin perspectiva, se proyectan a las esquinas de la caja local:

```text
p0 = (0, 0)   p1 = (w, 0)   p2 = (w, h)   p3 = (0, h)
```

Con perspectiva, `perspective[i]` da las esquinas en el espacio local
normalizado (0–1) y se multiplican por `(w, h)`. La matriz `H` de 3 × 3 se
resuelve con el sistema clásico de 8 incógnitas y `h33 = 1`:

```text
[x y 1 0 0 0 -u·x -u·y] · h = u
[0 0 0 x y 1 -v·x -v·y]     = v
```

Para cada píxel local `(x, y)` se calcula `uv = H⁻¹ · (x, y, 1)` y se divide
por la tercera coordenada. Después se aplica la transformación de la textura:

```text
uv = R(-rotation) · ((uv - 0.5) · scale) + 0.5
     + (offset_x / box_w, offset_y / box_h)
```

`scale` multiplica: 2 repite la textura dos veces sobre la caja, 0.5 la estira.
`offset` está en unidades del documento y se normaliza por el tamaño de la
caja. El orden es: perspectiva, escala, giro, desplazamiento.

### 2. Muestreo

- **Bilineal** en vista previa: `u·W - 0.5`, `v·H - 0.5`, cuatro texels.
- **Bicúbico Catmull-Rom** en exportación: 4 × 4 texels.
- **Mipmaps** para minificación: niveles de caja, selección por
  `log2(max(|∂u/∂x|, |∂v/∂y|) · W)`, interpolación trilineal.
- **Repetido**: `fract(uv)`; **espejo**: triángulo; **ajustar**: clamp a
  `0..1` con el borde.
- Un `scale` muy grande cambia a mipmaps; uno muy pequeño usa el nivel 0.
- La textura se decodifica a lineal antes de mezclar; el resultado vuelve a
  sRGB al final.

### 3. Modos

**Color.** Mezcla el color de la textura con el color base:

```text
tex = sample(uv).rgb
if screen: color = 1 - (1 - base) · (1 - tex)
else:     color = mix(base, tex, mix)
alpha = mask
```

`mix = 0` deja el color base; `mix = 1` lo sustituye. `screen` aclara y no
oscurece; es útil para texturas claras. El alfa no cambia.

**Relieve.** La luminancia de la textura es la altura:

```text
h = luma(tex)
gx, gy = Sobel(h)
n = normalize(-gx · depth, -gy · depth, 1)
color = base · shade(n, luz)
alpha = mask
```

No se pinta el color de la textura; solo se ilumina el color base.

**Relieve con color.** Como Relieve, y además mezcla el color de la textura:

```text
color = mix(base · shade, tex · shade, mix)
```

**Relieve suave.** Se desenfoca `h` con `sigma = 2 px` de textura antes de
calcular las normales. Suaviza los detalles y evita el aspecto de papel de
lija.

**Altura.** Como Relieve, pero la altura es la luminancia sin iluminar y sin
color; se usa para desplazar o para combinar con otras capas. Para que la
textura sea repetible sin costura:

```text
h = luma(tex)
h = h - blur(h, sigma = W / 8)
h = normalize(h)
```

El resultado se guarda como altura en `0..1`; el `depth` controla la escala.
Este modo no cambia el color del elemento por sí solo.

**Relieve de imagen.** La imagen ya trae las normales:

```text
n = normalize(2 · tex.rgb - 1)
if flip_y: n.y = -n.y
n = normalize(n.x · depth, n.y · depth, n.z)
color = base · shade(n, luz)
if mix > 0: color = mix(color, tex.rgb · shade, mix)
alpha = mask
```

El canal verde se invierte con `flip_y` cuando la imagen viene de otro
programa. `mix > 0` añade el color de la imagen; `mix = 0` solo ilumina.

**Relieve de imagen suave.** Igual, con las normales desenfocadas
(`sigma = 1.5 px`) y renormalizadas.

**Transparencia.** La luminancia decide el alfa:

```text
a = invert ? luma(tex) : 1 - luma(tex)
alpha = mask · mix(1, a, mix)
```

Blanco es transparente y negro es opaco, como en una máscara. `invert` cambia
el sentido; `mix` regula la fuerza.

### 4. Luz

La luz es la de la 117 §3. El `depth` multiplica las derivadas o las
componentes x/y de la normal antes de normalizar; un `depth` grande exagera el
relieve, uno pequeño lo aplana. La luz por defecto es 225° y 45°.

### 5. Repetido y costura

- Las texturas procedurales se generan periódicas; `Repeat` no muestra
  costura.
- Una imagen del usuario puede tener costura. `Mirror` la disimula; `Height`
  la reduce con el filtro de baja frecuencia.
- La UI no promete milagros: si la costura se ve, se cambia a `Mirror` o se
  edita la imagen.

### 6. Texto, imagen y forma

- **Forma**: la textura se mezcla con el relleno o el degradado; el contorno
  no se texturiza.
- **Texto**: la textura se aplica al relleno de las letras, respetando el
  antialias y los tramos de la 106; el contorno no.
- **Imagen**: la textura se superpone a los píxeles ya ajustados por
  `ImageLook`; no sustituye la imagen.
- **Línea**: la textura se aplica al trazo; el ancho y las puntas no cambian.

## Perspectiva en el lienzo

- El botón **Perspectiva** del panel activa un modo de edición sobre el
  elemento: cuatro asas en las esquinas y una cuadrícula de referencia.
- Arrastrar una esquina mueve esa esquina; las otras tres quedan quietas. El
  resultado se guarda en `perspective`.
- Arrastrar dentro mueve la textura; la rueda cambia la escala; Mayús gira en
  pasos de 15°.
- **Esc** cancela y vuelve al estado anterior; **Enter** confirma. Cada gesto
  es un paso de deshacer; el modo entero se confirma con uno.
- **Restablecer** vuelve a la identidad (cuatro esquinas de la caja).

## Panel e interacción

El panel se llama «Efectos» y está a la izquierda (D-133): un texto lo
abre desde su botón «Efectos», una imagen desde «Editar imagen» y una forma,
una línea o una selección desde el botón «Efectos» de Propiedades. La
portada muestra una fila de Relieve y otra de Textura con «Ver todo»; cada
página tiene sus baldosas, «Ninguno» o «Ninguna» primero, sus ajustes y
«Quitar» al pie, como Filtros y Sombras de «Editar imagen».

- Página **Textura** del panel «Efectos», con «Ninguna» y «Quitar».
- Origen: una cuadrícula de texturas por grupos y un botón **Importar
  imagen**. Cada baldosa muestra la textura; la seleccionada se marca.
- Modo: lista desplegable con los ocho nombres llanos y una línea de ayuda.
- Controles:
  1. **Mezcla** (0–1).
  2. **Aclarar** (solo en Color).
  3. **Escala** (0.05–20).
  4. **Giro** (0–360°).
  5. **Desplazamiento** (x, y).
  6. **Perspectiva** (botón que entra al modo del lienzo).
  7. **Luz** (dial) e **Inclinación** (solo en modos de relieve).
  8. **Altura** (0–100, solo en modos de relieve).
  9. **Invertir** (altura o transparencia, según el modo).
  10. **Voltear verde** (solo en Relieve de imagen).
  11. **Repetir** (Repetir, Espejo, Ajustar).
- La baldosa de vista previa usa el mismo `plan_finish`.
- Si el elemento es un texto y la textura es de relieve, el panel avisa de que
  el relieve fino puede perder detalle en tamaños pequeños.
- Si la textura no carga, la sección muestra el error y el botón «Sustituir».

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S119-01 | Homografía | Las cuatro esquinas se mapean exactamente; la inversa recupera el punto original; una perspectiva no degenerada no produce NaN |
| S119-02 | Muestreo | Bilineal en el centro de un texel devuelve su color; repetir y espejo son continuos; el bicúbico no introduce halos fuera de rango |
| S119-03 | Color | `mix = 0` deja el color base; `mix = 1` lo sustituye; «Aclarar» no oscurece |
| S119-04 | Relieve | La luminancia produce normales; el surco y la cresta se iluminan en lados opuestos; `depth = 0` aplana |
| S119-05 | Relieve suave | El desenfoque reduce la varianza de la normal sin cambiar la media |
| S119-06 | Altura | La versión sin costura reduce la diferencia entre bordes repetidos |
| S119-07 | Relieve de imagen | Un mapa plano `(128,128,255)` no cambia el color; `flip_y` invierte el verde |
| S119-08 | Transparencia | Blanco da alfa 0 y negro alfa 1; `invert` lo cambia |
| S119-09 | Perspectiva | Las asas mueven solo su esquina; Esc cancela y Enter confirma en un paso de deshacer |
| S119-10 | Assets | La textura se guarda por hash; un asset ausente falla la validación con `MissingAsset` |
| S119-11 | Paridad | El mismo `FinishSpec` da el mismo píxel en lienzo y exportación con tolerancia 1/255 |
| S119-12 | Límites | Una imagen de más de 8192 px se rechaza o se reduce con aviso; una escala fuera de rango se rechaza |

## TDD

Casos que deben fallar primero:

1. `s119_01_homography_maps_the_four_corners`.
2. `s119_01_inverse_recovers_the_point`.
3. `s119_02_bilinear_at_a_texel_center`.
4. `s119_02_repeat_and_mirror_are_continuous`.
5. `s119_03_mix_zero_keeps_the_base` y `s119_03_screen_never_darkens`.
6. `s119_04_relief_light_and_dark_sides`.
7. `s119_06_seamless_height_reduces_the_edge_step`.
8. `s119_07_flat_normal_map_changes_nothing` y `s119_07_flip_y`.
9. `s119_08_white_is_transparent`.
10. `s119_09_escape_cancels_the_perspective_gesture`.
11. `s119_10_missing_asset_is_rejected`.

## Evidencia para cerrar

- Pruebas en verde y gates de `AGENTS.md`.
- Tabla de las doce texturas procedurales y de los ocho modos sobre una forma,
  un texto y una imagen.
- Prueba del titular importando una foto como textura y moviéndola con las
  asas.

## Riesgos y decisiones abiertas

- **Texturas procedurales**: doce es el mínimo útil; si el titular quiere más,
  se añaden variantes de las mismas familias, no assets copiados.
- **Coste**: el bicúbico y los mipmaps se reservan para exportación; la vista
  previa usa bilineal. Una textura de 8192 px puede consumir mucha memoria; se
  reduce al importar si supera el límite.
- **Perspectiva**: una homografía con esquinas cruzadas produce un resultado
  ilegible. La UI impide el cruce y muestra un aviso.
- **Textura en texto**: el detalle fino se pierde a tamaños pequeños; la UI lo
  avisa, no lo prohíbe.
- **Nombres**: «Textura», «Relieve», «Altura» y «Transparencia» son la
  propuesta; el titular puede cambiarlos antes de implementar.
