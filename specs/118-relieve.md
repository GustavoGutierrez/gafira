# 118 — Relieve: altura, luz y borde para cualquier elemento

> **Estado:** in-progress — 2026-11-28 — en curso en `feat/118-relieve`; núcleo del relieve en `gafira-raster` primero.
> Segunda spec de la serie. Usa el modelo y el panel de la 117.

## Objetivo

Que una persona no diseñadora pueda dar volumen a una forma, un texto o una
imagen eligiendo un tipo de relieve y moviendo cuatro controles: grosor,
altura, luz y brillo. El mismo acabado sirve para un botón, un título o una
foto, y se ve igual en el lienzo y en la exportación.

## Alcance / no alcance

Alcance:

- Las veinte variantes de `ReliefKind` de la 117, agrupadas en la interfaz en
  **Bordes**, **3D**, **Movimiento** y **Luz**.
- El cálculo de altura, normal, luz difusa y especular, y la composición sobre
  el color base.
- Los perfiles de pendiente `ReliefProfile`.
- El dial de luz en el panel y en el lienzo.
- El límite para elementos pequeños y el aviso correspondiente.

No alcance:

- Textura de superficie (spec 119) y acabado artístico (120).
- Sombras (121); el relieve no proyecta sombra por sí solo.
- Malla 3D real, iluminación con varias luces o reflejo del entorno. El 3D es
  una simulación de superficie, no geometría.
- Animación.

## Dependencias

- Spec 117: `ReliefFinish`, `FinishStack`, `plan_finish`, panel y caché.
- `gafira-raster`: `blur_plane`, `half_width`, `ImageView`.
- `gafira-doc`: `Color`, `BlendMode`, validación.

## Nombres de producto

| `ReliefKind` | Español | English | Familia |
| --- | --- | --- | --- |
| `Rounded` | Redondeado | Rounded | Bordes |
| `Chamfered` | Biselado | Chamfered | Bordes |
| `Frame` | Marco | Frame | Bordes |
| `Edge` | Borde | Edge | Bordes |
| `ReliefOnly` | Solo relieve | Relief only | Bordes |
| `SoftEdge` | Borde suave | Soft edge | Bordes |
| `Sunken` | Hundido | Sunken | Bordes |
| `InnerFrame` | Marco interior | Inner frame | Bordes |
| `Sphere` | Esfera | Sphere | 3D |
| `Block` | Bloque | Block | 3D |
| `Bulged` | Abombado | Bulged | 3D |
| `Glass` | Cristal | Glass | 3D |
| `Trail` | Estela | Trail | Movimiento |
| `Zoom` | Zoom | Zoom | Movimiento |
| `Backlight` | Contraluz | Backlight | Movimiento |
| `Blur` | Desenfoque | Blur | Movimiento |
| `GradientLight` | Luz degradada | Gradient light | Luz |
| `Noise` | Ruido | Noise | Bordes |
| `TexturedRelief` | Relieve con textura | Textured relief | Bordes |
| `SpotHighlight` | Brillo puntual | Spot highlight | Luz |

Perfiles en la interfaz: **Redondeado**, **Recto**, **Curvo**, **Muy curvo**,
**Suave** y **En V**. En código: `Rounded`, `Linear`, `Quadratic`, `Quartic`,
`Hyperbolic`, `V`.

## Modelo

El modelo es el de la 117. Esta spec fija los valores iniciales y el uso de
cada campo por variante.

| Campo | Uso |
| --- | --- |
| `width` | grosor del borde o longitud de la estela/zoom/desenfoque, en px del documento |
| `depth` | altura de la luz o intensidad del 3D; en movimiento, fuerza |
| `light_azimuth_deg` | dirección de la luz; 225° es superior izquierda |
| `light_elevation_deg` | inclinación; 45° es lo normal |
| `intensity` | mezcla del sombreado con el color base |
| `softness` | suavizado de la altura y de la normal |
| `profile` | forma de la pendiente |
| `light_color` | color del brillo especular; ninguno usa blanco |
| `shade_color` | color de la zona oscura; ninguno usa el color base oscurecido |
| `invert` | invierte la altura |
| `noise` | ruido de la altura, solo en `Noise` y `TexturedRelief` |
| `seed` | semilla del ruido |

### Valores iniciales

| Variante | width | depth | intensity | softness | Perfil | Notas |
| --- | --- | --- | --- | --- | --- | --- |
| Redondeado | 24 | 24 | 0.85 | 0.20 | Redondeado | el botón típico |
| Biselado | 20 | 16 | 0.85 | 0.00 | Recto | arista marcada |
| Marco | 40 | 20 | 0.85 | 0.15 | Suave | borde elevado con centro plano |
| Borde | 4 | 0 | 1.00 | 0.00 | Recto | banda de color |
| Solo relieve | 24 | 24 | 1.00 | 0.20 | Redondeado | sin relleno |
| Borde suave | 12 | 0 | 1.00 | 0.00 | Redondeado | solo alfa |
| Hundido | 24 | 20 | 0.85 | 0.20 | Redondeado | `invert`, luz 45° |
| Marco interior | 40 | 18 | 0.85 | 0.20 | Suave | cresta interior |
| Esfera | 0 | 60 | 0.90 | 0.00 | Redondeado | normales esféricas |
| Bloque | 24 | 24 | 0.90 | 0.00 | Recto | extrusión |
| Abombado | 0 | 30 | 0.85 | 0.20 | Redondeado | altura radial |
| Cristal | 24 | 30 | 0.80 | 0.15 | Redondeado | Fresnel |
| Estela | 60 | 0 | 0.70 | 0.00 | Recto | longitud de la estela |
| Zoom | 60 | 0 | 0.70 | 0.00 | Recto | radio del zoom |
| Contraluz | 40 | 0 | 0.80 | 0.15 | Redondeado | brillo exterior |
| Desenfoque | 20 | 0 | 1.00 | 0.00 | Recto | sigma = width/3 |
| Luz degradada | 0 | 0 | 0.50 | 0.00 | Recto | horizontal/vertical |
| Ruido | 24 | 20 | 0.85 | 0.20 | Redondeado | `noise = 0.35` |
| Relieve con textura | 32 | 30 | 0.85 | 0.15 | Redondeado | requiere textura |
| Brillo puntual | 24 | 24 | 1.00 | 0.10 | Redondeado | especular estrecho |

## Algoritmo

### 1. Base común

Para cada píxel del elemento, con la distancia con signo `d` de la 117 en
unidades del documento (positiva dentro):

```text
w = max(width, 0.5)
t = clamp(d / w, 0, 1)
h = profile(t)                 // 0 en el borde exterior, 1 en el interior
H = depth * h                  // altura en unidades del documento
```

- `softness > 0` desenfoca `H` con `sigma = softness * w * 0.5` antes de
  derivar; el borde de la máscara no se desenfoca.
- La normal se calcula con diferencias centrales:
  `N = normalize(-dH/dx, -dH/dy, 1)`.
- Si `invert`, `H = -H` y las normales se invierten.
- La luz y el sombreado son los de la 117 §3.
- `intensity = 0` deja el color base intacto; `intensity = 1` lo sustituye por
  el sombreado.
- El resultado se recorta a `0..=1` en lineal y se vuelve a sRGB.

### 2. Perfiles

| Perfil | Fórmula `h(t)` | Uso |
| --- | --- | --- |
| Redondeado | `sqrt(1 - (1 - t)^2)` | cuarto de círculo, el más natural |
| Recto | `t` | bisel de arista viva |
| Curvo | `t^2` | pendiente que se acelera |
| Muy curvo | `t^4` | pendiente casi plana y subida final |
| Suave | `tanh(3t) / tanh(3)` | transición suave sin esquina |
| En V | `abs(2t - 1)` | cresta en el centro del grosor |

`En V` solo tiene sentido en `Marco` y `Marco interior`; en el resto se
comporta como una cresta y la UI lo marca como avanzado.

### 3. Variantes de borde

**Redondeado.** La base del algoritmo. El borde exterior queda a altura 0 y el
interior a `depth`; la luz produce un lado claro y otro oscuro. Es el tipo por
defecto.

**Biselado.** `h = t` con una arista en `t = 1`. Si `softness = 0`, la normal
cambia de golpe en el borde; es el aspecto de un bisel tallado.

**Marco.** Una cresta elevada junto al borde y un centro plano:

```text
h = smoothstep(0.00, 0.35, t) * (1 - smoothstep(0.65, 1.00, t))
```

El resultado sube desde el borde, se mantiene y baja hacia el centro. La altura
máxima está en la banda `0.35..0.65`.

**Borde.** No hay altura. Se pinta una banda `0 <= d <= width` con el color de
luz (o el color base si no hay `light_color`), con alfa `intensity` y
antialias. Sirve para remarcar el contorno sin mover la silueta.

**Solo relieve.** El alfa es el del relieve, no el del relleno:

```text
alpha = mask * smoothstep(0, 1, t)
color = light_color.unwrap_or(white) * shade
```

No se dibuja el relleno; se ve el relieve sobre lo que haya detrás.

**Borde suave.** Solo alfa: `alpha = mask * smoothstep(0, 1, t)`. No hay luz.
Se usa para difuminar el borde hacia dentro sin sombra.

**Hundido.** `H = -depth * h`; por defecto la luz va abajo a la derecha (45°)
para que el hueco se lea como un botón pulsado. `invert` ya lo aplica; la UI
elige el ángulo inicial.

**Marco interior.** Una cresta cerca del borde interior:

```text
h = exp(-((t - 0.80) / 0.12)^2)
```

El exterior queda plano y la cresta marca el marco por dentro.

### 4. Variantes 3D

**Esfera.** Se usan las normales de una esfera sobre la caja de la máscara:

```text
u = 2(x - cx) / box_w
v = 2(y - cy) / box_h
r2 = u*u + v*v
n = normalize(u, v, sqrt(max(0, 1 - r2)))
```

Si `r2 > 1`, `n = normalize(u, v, 0)`. El alfa es la máscara original: la
silueta no se convierte en un círculo. El especular es alto (32–64) y hay un
punto de luz; la zona del borde se oscurece. Así cualquier forma, texto o
imagen se lee como un objeto redondo.

**Bloque.** Extrusión de la silueta en la dirección de la luz:

```text
e = (cos(azimut), sin(azimut)) * depth
S = union(mask(p - e * k / N)) para k = 0..N
top = mask(p - e)
side = S - top
```

`N` es 16 en vista previa y 64 en exportación. El lado se sombrea con la normal
2D del contorno (`normalize(∇d)`) y la luz; la cara superior usa el color base
plano. El orden de dibujo es lado y después tapa. El alfa final es `S`.

**Abombado.** La altura se reparte desde el centro de la caja:

```text
H = depth * sqrt(max(0, 1 - r2))
```

Se suma a una cara plana; la silueta no cambia. Es una tapa hinchada, no una
esfera completa.

**Cristal.** Relieve redondeado con transparencia de Fresnel:

```text
F = pow(1 - dot(N, (0,0,1)), 3)
alpha = mask * mix(0.35, 1.0, F)
color = base * (0.60 + 0.40 * shade) + specular * light_color
```

No refracta el fondo en esta versión; se documenta como limitación.

### 5. Variantes de movimiento

**Estela.** Desenfoque direccional de la capa a lo largo del ángulo, hacia
atrás:

```text
for i in 0..N:
    p_i = p - (i / N) * width * (cos θ, sin θ)
    w_i = (1 - i / N)^2
out = Σ w_i * src(p_i) / Σ w_i
```

El objeto se mueve hacia `θ`; la estela queda detrás. `intensity` mezcla con el
original. `N` = 8 en vista previa, 32 en exportación.

**Zoom.** Desenfoque radial desde el borde de la caja en la dirección `θ`:

```text
focus = punto de la caja en la dirección θ desde el centro
p_i = focus + (p - focus) * (1 + (i / N) * strength)
strength = width / max(box_w, box_h)
```

Promedio con pesos decrecientes. El centro queda nítido y los bordes se abren.

**Contraluz.** Se extrae una banda de contorno `B = exp(-(d / w)^2)`, se
desenfoca radialmente hacia fuera y se compone **detrás** del elemento con el
color de luz (o el color base aclarado). `intensity` es la opacidad del brillo;
el objeto queda encima.

**Desenfoque.** Gaussiano separable de toda la capa, alfa incluido, con
`sigma = width / 3`. `intensity` mezcla el original y el desenfocado. El bleed
crece `3·sigma`.

### 6. Variantes de luz

**Luz degradada.** Un degradado lineal en la dirección `θ`:

```text
g = clamp(0.5 + 0.5 * ((x - cx) cos θ + (y - cy) sin θ) / max_dim, 0, 1)
color = base * (1 + intensity * (2g - 1))
```

Un lado se aclara y el otro se oscurece. Horizontal es 0°; vertical, 90°.

**Brillo puntual.** Como Redondeado, pero el difuso baja a 0.25 y el especular
sube a exponente 128 con fuerza 1.0; el resultado es un brillo estrecho en el
borde iluminado, sin oscurecer el resto.

### 7. Ruido y textura

**Ruido.** A la altura del perfil se le suma fBm en espacio del documento:

```text
H = depth * (h + noise * 0.5 * fbm((x, y) / period, seed))
period = max(width, 8)
```

La normal se calcula de la altura total. La semilla hace el resultado
reproducible; `noise = 0` es el perfil limpio.

**Relieve con textura.** Como Redondeado, pero activa `warp_uv` para la etapa
de textura: el muestreo de la textura se desplaza por `N.xy * depth`. Si no hay
textura activa, se comporta como Redondeado y el panel muestra «Añade una
textura para ver el relieve con textura».

### 8. Elementos pequeños

Si `width * scale > min(box_w, box_h) / 2`, el grosor se limita a la mitad del
lado menor. No es un error: la UI muestra «El relieve se ha limitado al tamaño
del elemento» y el valor efectivo se ve en la vista previa. Los elementos de
menos de 8 px de lado usan `ReliefOnly` o `SoftEdge`; los demás tipos pueden
producir un resultado ilegible y la UI lo advierte.

## Panel e interacción

- Sección **Relieve** del panel de la 117, con interruptor y botón «Quitar».
- Fila de familias: **Bordes · 3D · Movimiento · Luz**. Cada familia muestra
  sus tipos en una cuadrícula de tarjetas de 40 px con una vista previa.
- Controles, en este orden y con estos nombres:
  1. **Grosor** (0–200 px).
  2. **Altura** (0–100).
  3. **Luz**: dial circular + **Inclinación** (0–90°).
  4. **Brillo** (0–1).
  5. **Suavidad** (0–1).
  6. **Perfil** (solo en «Avanzado», con los seis nombres llanos).
  7. **Color de luz** y **Color de sombra** (opcionales, con «Ninguno»).
  8. **Invertir** (solo en tipos que lo admiten).
  9. **Ruido** (solo `Ruido` y `Relieve con textura`).
- El dial de luz también se puede arrastrar sobre el lienzo: un círculo
  alrededor del elemento con un punto; al soltar, el ángulo queda fijado. Doble
  clic vuelve a 225°. Con teclado, las flechas mueven 15°.
- La baldosa de vista previa de la sección usa el mismo `plan_finish` y se
  actualiza al cambiar cualquier control.
- Si el elemento tiene una luz de la 065, la sección queda desactivada con la
  explicación «Las luces sustituyen el relleno; quita la luz para usar
  relieve». No se pierde nada.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S118-01 | Altura y normal | La altura sigue el perfil y la normal se calcula de sus derivadas; `depth = 0` deja el color base intacto |
| S118-02 | Luz | Una luz superior izquierda aclara el borde superior izquierdo y oscurece el inferior derecho; el dial cambia el lado claro |
| S118-03 | Perfiles | Los seis perfiles son monótonos en `0..1` (salvo `En V`, que tiene cresta) y producen pendientes distintas |
| S118-04 | Bordes | Redondeado, Biselado, Marco, Borde, Solo relieve, Borde suave, Hundido y Marco interior producen las siluetas y bandas descritas |
| S118-05 | 3D | Esfera conserva la silueta y produce un punto de luz; Bloque extiende la silueta en la dirección de la luz; Abombado no cambia la silueta; Cristal tiene alfa variable |
| S118-06 | Movimiento | Estela se extiende detrás del ángulo; Zoom enfoca un punto del borde; Contraluz brilla fuera del elemento; Desenfoque usa `sigma = width/3` |
| S118-07 | Luz degradada | Un lado se aclara y el otro se oscurece; horizontal y vertical son 0° y 90° |
| S118-08 | Ruido | La misma semilla da el mismo resultado; `noise = 0` coincide con el perfil limpio |
| S118-09 | Límite pequeño | El grosor se limita a la mitad del lado menor y la UI lo avisa |
| S118-10 | Panel | El mismo panel funciona para forma, texto, imagen y línea; la luz de la 065 desactiva la sección |
| S118-11 | Paridad | El relieve del lienzo y el de la exportación coinciden con tolerancia 1/255 |
| S118-12 | Validación | Los campos fuera de rango, no finitos o con un asset ausente se rechazan con `InvalidFinish` |

## TDD

Casos que deben fallar primero:

1. `s118_01_a_flat_depth_keeps_the_base` en `gafira-raster/src/finish/relief.rs`.
2. `s118_02_top_left_light_brightens_the_top_left` (pin del signo de la normal).
3. `s118_03_the_profiles_are_monotonic` y `s118_03_v_profile_has_a_ridge`.
4. `s118_04_edge_draws_a_band_inside_the_mask`.
5. `s118_05_sphere_keeps_the_silhouette` y `s118_05_block_extends_along_the_light`.
6. `s118_06_trail_goes_opposite_the_angle` y `s118_06_zoom_focus_is_on_the_edge`.
7. `s118_07_gradient_light_has_a_light_and_a_dark_side`.
8. `s118_08_noise_is_deterministic`.
9. `s118_09_width_is_clamped_for_a_small_element`.
10. `s118_11_canvas_and_export_match`.

## Evidencia para cerrar

- Pruebas en verde y gates de `AGENTS.md`.
- Tabla de las veinte variantes renderizada sobre un cuadrado redondeado y un
  texto «Aa», revisada visualmente.
- Prueba del titular con un botón, un título y una foto.

## Riesgos y decisiones abiertas

- **Coste del Bloque y del Cristal**: la extrusión por muestreo es la parte más
  cara. Si el presupuesto de 16 ms no se cumple, se baja `N` en vista previa,
  nunca la geometría.
- **Esfera sobre texto**: cada letra se abomba; es el comportamiento buscado,
  pero puede sorprender. La vista previa lo muestra antes de aplicar.
- **Cristal sin refracción**: es una limitación consciente de la v1. Una
  refracción real necesita el fondo renderizado y otro contrato de capas.
- **Nombres**: «Relieve», «Grosor», «Altura» y «Brillo» son la propuesta; el
  titular puede cambiarlos antes de implementar.
