# 117 — Acabados: un modelo y un panel para formas, textos e imágenes

> **Estado:** done — 2026-11-28 — modelo, validación, comando, pipeline compartido, `ApplyFinish` en grafo/CPU/PDF/SVG y panel «Acabados» con pruebas (`git grep s117_`); aceptada por el titular en la app; la paridad lienzo/exportación y la caché del lienzo pasan a la 118, primer acabado que dibuja.
> Primera spec de la serie 117–122. Las specs 118 a 121 añaden los algoritmos de
> cada acabado; esta fija el modelo, el pipeline y el panel compartido.

## Objetivo

Que cualquier forma, texto, imagen o línea pueda recibir los mismos acabados
(relieve, textura, sombra y acabado artístico) desde **un solo panel**, con el
mismo resultado en el lienzo y en la exportación, y sin repetir el código de
efectos por tipo de elemento.

## Alcance / no alcance

Alcance:

- `FinishStack` en `ElementBase`, aditivo al esquema 1: un documento anterior
  carga con el stack vacío y conserva sus bytes.
- Un pipeline de acabados en `gafira-raster` que trabaja sobre una capa RGBA
  premultiplicada y su máscara de alfa: máscara, distancia con signo,
  desenfoque, luz y composición.
- Un panel `finish_panel` en `gafira-ui` que se muestra para forma, texto,
  imagen y línea, con secciones plegables y estado mixto para selección
  múltiple.
- El contrato de render `FinishPlan` (`behind` + `flattened` + `bleed`) y su
  uso en el grafo, el backend CPU, el lienzo y las exportaciones.
- La migración visible de los efectos que ya existen: luces de forma (065),
  efectos de letras (089) y sombra de imagen (085) aparecen en el mismo panel
  como secciones heredadas, sin cambiar sus datos hasta que la spec 121 los
  convierta.
- Copiar y pegar estilo (105) transporta el `FinishStack` entre elementos
  compatibles.

No alcance:

- Los algoritmos concretos de relieve, textura, acabado artístico y sombras:
  specs 118, 119, 120 y 121.
- Los presets guardados: spec 122.
- Acabados en grupos, marcos, QR, tablas, gráficos y objetos 3D. El campo
  existe para el futuro, pero la validación los rechaza en esta versión.
- Animación de acabados, GPU y efectos de lente o destello (no son acabados de
  superficie).

## Nombres de producto

La audiencia no es de diseñadores. Estos son los nombres de la interfaz; los
identificadores de código van en inglés.

| Concepto | Español | English | Alias técnico |
| --- | --- | --- | --- |
| Panel | Acabados | Finishes | finish stack |
| Altura y luz en el borde | Relieve | Relief | bevel |
| Imagen o patrón en la superficie | Textura | Texture | texture / bump |
| Estilo dibujado a mano | Acabado artístico | Artistic finish | stylization |
| Sombra, resplandor, hundido | Sombra | Shadow | drop shadow / glow |
| Presets completos | Estilos guardados | Saved styles | style presets |
| Biblioteca principal | Mis estilos | My styles | full-style library |
| Acceso rápido | Favoritos | Favorites | starred presets |

La interfaz no usa jerga técnica de efectos.

## Dependencias

- 02 §3–§5 (capas, `ElementBase`, `RenderOp`), 038 (campos aditivos al
  esquema 1), 065 (luces de forma), 085 (aspecto y sombra de imagen), 089
  (efectos de letras), 105 (copiar estilo), 106 (texto por tramos).
- Crates: `gafira-doc`, `gafira-edit`, `gafira-raster`, `gafira-render`,
  `gafira-render-cpu`, `gafira-ui`, `gafira-io-pdf`, `gafira-io-svg`,
  `gafira-io-pptx`.
- Decisión abierta D-132 (nombres de producto) si el titular quiere fijarlos
  antes de implementar.

## Modelo

### Dónde vive

```rust
// crates/gafira-doc/src/element.rs
pub struct ElementBase {
    // … campos actuales …
    /// Acabados de superficie y sombra. Aditivo al esquema 1.
    #[serde(default, skip_serializing_if = "FinishStack::is_empty")]
    pub finish: FinishStack,
}
```

`FinishStack` vive en `crates/gafira-doc/src/finish.rs` y se exporta desde
`lib.rs`. `ElementBase::new` lo inicializa vacío. No se sube
`SCHEMA_VERSION`: es un campo opcional y aditivo, como el contorno de la 038.

### El stack

```rust
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FinishStack {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relief: Option<ReliefFinish>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub texture: Option<TextureFinish>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artistic: Option<ArtisticFinish>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shadow: Option<ShadowFinish>,
}
```

El orden del pipeline es fijo: **textura → relieve → acabado artístico →
sombra**. La sombra se calcula al final, sobre la silueta ya acabada, para que
una sombra dibujada a mano siga el borde dibujado y no el vector original.

### Relieve

```rust
pub struct ReliefFinish {
    pub kind: ReliefKind,
    /// Grosor del borde en unidades del documento (px). 0–200.
    pub width: f64,
    /// Altura de la luz. 0–100.
    pub depth: f64,
    /// Dirección de la luz, grados en sentido horario desde la derecha. 0–360.
    pub light_azimuth_deg: f64,
    /// Inclinación de la luz sobre la superficie. 0–90.
    pub light_elevation_deg: f64,
    /// Mezcla del sombreado con el color base. 0–1.
    pub intensity: f64,
    /// Suavizado de la altura y de la normal. 0–1.
    pub softness: f64,
    /// Perfil de la pendiente.
    pub profile: ReliefProfile,
    /// Color de la luz especular; ninguno usa blanco.
    pub light_color: Option<Color>,
    /// Color de la zona en sombra; ninguno usa el color base oscurecido.
    pub shade_color: Option<Color>,
    pub blend: BlendMode,
    /// Invierte la altura (hundido).
    pub invert: bool,
    /// Ruido de la altura. 0–1.
    pub noise: f64,
    /// Semilla del ruido; 0 usa la del nodo.
    pub seed: u64,
}

pub enum ReliefKind {
    Rounded, Chamfered, Frame, Edge, ReliefOnly, SoftEdge, Sunken,
    InnerFrame, Sphere, Block, Bulged, Glass, Trail, Zoom, Backlight,
    Blur, GradientLight, Noise, TexturedRelief, SpotHighlight,
}

pub enum ReliefProfile { Rounded, Linear, Quadratic, Quartic, Hyperbolic, V }
```

`width`, `depth`, `intensity` y `softness` se limitan a los rangos indicados;
los tipos de movimiento usan `width` como longitud y `depth` como intensidad.
La spec 118 fija la fórmula de cada variante.

### Textura

```rust
pub struct TextureFinish {
    pub source: TextureSource,
    pub mode: TextureMode,
    /// Repeticiones sobre la caja del elemento. 1 = una vez; 0.05–20.
    pub scale: f64,
    /// Giro en grados. 0–360.
    pub rotation_deg: f64,
    /// Desplazamiento en unidades del documento. −1000–1000.
    pub offset_x: f64,
    pub offset_y: f64,
    /// Cuatro esquinas en el espacio local, de 0 a 1; ninguna usa la matriz
    /// identidad. El orden es superior izquierda, superior derecha, inferior
    /// derecha, inferior izquierda.
    pub perspective: Option<[TextureCorner; 4]>,
    /// Mezcla entre el color base y la textura. 0–1.
    pub mix: f64,
    /// Aclara en lugar de mezclar.
    pub screen: bool,
    pub light_azimuth_deg: f64,
    pub light_elevation_deg: f64,
    /// Altura del relieve en los modos de altura. 0–100.
    pub depth: f64,
    pub invert: bool,
    /// Invierte el canal verde de un mapa de normales.
    pub flip_y: bool,
    pub wrap: TextureWrap,
    pub blend: BlendMode,
}

pub enum TextureSource {
    /// Textura procedural original de Gafira; no se copia ningún asset.
    Builtin(BuiltinTexture),
    /// Imagen del usuario, embebida en el `.gaf` por hash de contenido.
    Asset(AssetRef),
}

pub enum BuiltinTexture {
    Paper, Canvas, Fabric, Stone, Wood, Metal, Clouds, Grain, Dots,
    Lines, Cracks, Noise,
}

pub enum TextureMode {
    Color, Relief, ReliefColor, ReliefSoft, Height, ImageRelief,
    ImageReliefSoft, Transparency,
}

pub enum TextureWrap { Repeat, Mirror, Clamp }

/// Una esquina de la textura en el espacio local, de 0 a 1.
pub struct TextureCorner {
    pub x: f64,
    pub y: f64,
}
```

### Acabado artístico

```rust
pub struct ArtisticFinish {
    pub medium: ArtisticMedium,
    /// Fuerza global. 0–1.
    pub intensity: f64,
    /// Grosor del contorno. 0–100.
    pub outline_width: f64,
    /// Dureza del contorno. 0–1.
    pub outline_hardness: f64,
    pub outline_color: OutlineColor,
    pub outline_brush: BrushSource,
    pub overlap: bool,
    pub use_layer_alpha: bool,
    /// El pincel crece con el tamaño del elemento.
    pub size_relative: bool,
    pub fill_brush: BrushSource,
    pub multisample: bool,
    /// Intensidad relativa del relleno. 0–1.
    pub fill_intensity: f64,
    pub paint: PaintKind,
    /// Disolvente de la pintura. 0–1.
    pub thinning: f64,
    /// Arrastre del color. 0–1.
    pub smear: f64,
    /// Onda del borde. 0–200.
    pub wave: f64,
    pub paper: PaperSource,
    /// Fuerza del papel. 0–1.
    pub paper_strength: f64,
    pub wave_strength: f64,
    pub shadow_wave: bool,
    pub shadow_clamp: bool,
    pub shadow_texturize: bool,
    pub apply_to_text: bool,
    pub apply_to_images: bool,
    pub small_text: bool,
    pub seed: u64,
}

pub enum ArtisticMedium {
    Pencil, Charcoal, Watercolor, Oil, Marker, Crayon, Ink, Engraving,
    Gouache, ColoredPencil, DryBrush, InkWater,
}

pub enum PaintKind {
    Wash, Marker, Watercolor, Acrylic, Chalk, Oil, Gouache, Pencil,
    ColoredPencil, Ink, InkWater,
}

pub enum OutlineColor { Fixed(Color), Object, Darker }

pub enum BrushSource {
    Builtin(BuiltinBrush),
    Asset(AssetRef),
}

pub enum BuiltinBrush { Round, Flat, Chalk, Crayon, Dry, Ink, Marker, Pencil }

pub enum PaperSource {
    Builtin(BuiltinPaper),
    Asset(AssetRef),
}

pub enum BuiltinPaper { Smooth, Grain, Canvas, Rough, Watercolor }
```

### Sombra

```rust
pub struct ShadowFinish {
    pub kind: ShadowKind,
    pub color: Color,
    /// 0–1.
    pub opacity: f64,
    /// Radio de la caída visible. 0–200.
    pub blur: f64,
    /// Separación del elemento. 0–500.
    pub distance: f64,
    /// Dilatación de la silueta. 0–200.
    pub spread: f64,
    /// Dirección, grados en sentido horario desde la derecha. −180–180.
    pub angle_deg: f64,
    /// Inclinación para sombra direccional y en perspectiva. 5–85.
    pub elevation_deg: f64,
    /// Curvatura de la sombra direccional: 0 recta, 1 muy curvada. 0–1.
    pub curve: f64,
    /// Capas de una sombra multicapa; máximo 3.
    pub layers: Vec<ShadowLayer>,
    pub blend: BlendMode,
    /// La sombra sigue la silueta del acabado artístico.
    pub follows_artistic: bool,
}

pub struct ShadowLayer {
    pub distance: f64,
    pub blur: f64,
    pub spread: f64,
    pub opacity: f64,
    pub angle_deg: f64,
}

pub enum ShadowKind {
    Soft, Directional, Glow, Halo, Outline, Inset, Cutout,
    InsetAndOuter, Knockout, Gradient, Contact, Perspective, Ambient,
    Layered,
}
```

La spec 121 fija las fórmulas y la migración de las sombras existentes.

## Espacio de coordenadas y unidades

- Los campos de longitud están en **unidades del documento** (px de la página),
  como el grosor de contorno de la 038. La UI los muestra en px.
- El render recibe `scale` = píxeles de dispositivo por unidad del documento.
  Todo cálculo interno pasa a px de dispositivo una sola vez, al entrar.
- El origen local de un nodo es su caja de colocación; el eje x crece a la
  derecha y el eje y hacia abajo.
- El ángulo 0 apunta a la derecha y crece en sentido horario. La luz por
  defecto es la superior izquierda: 225°.
- La máscara de alfa es la cobertura del elemento ya compuesto (relleno,
  degradado, texto o imagen), con antialias, en `0.0..=1.0`.

## Algoritmo común

### 1. Distancia con signo

La distancia con signo `d(x, y)` es la base del relieve, del borde suave, del
hundido y de la dilatación de la sombra.

1. Binarizar la máscara en `a >= 0.5`.
2. Calcular la distancia euclídea al píxel de fondo más cercano (`d_out`) y al
   píxel de primer plano más cercano (`d_in`) con la transformada de
   Felzenszwalb–Huttenlocher, separable por filas y columnas.
3. `d = sqrt(d_out) - sqrt(d_in)`: positiva dentro, negativa fuera, en px.
4. En una banda de 1.5 px alrededor del borde, mezclar con la corrección
   `(a - 0.5) / max(|∇a|, ε)` para conservar el antialias; fuera de la banda
   vale la distancia binaria.
5. Pasar a unidades del documento dividiendo por `scale`, o dejar en px si el
   consumidor trabaja en dispositivo.

Complejidad `O(W·H)`, memoria dos planos de `f32`. Se calcula una vez por
`FinishPlan` y se comparte entre relieve, textura y sombra.

### 2. Desenfoque

Se reutiliza `gafira_raster::effects::blur::blur_plane` y su `half_width`; no
se añade otro desenfoque.

- `blur` es la caída visible; `sigma = blur_px / 3`, `radio = ceil(3·sigma)`.
- Tres pasadas de caja aproximan la gaussiana; se conserva la energía y se
  tratan los bordes con clamp.
- Para `blur` grande (más de 64 px) se permite una pasada extra y muestreo a
  media resolución en vista previa, nunca en exportación.
- El desenfoque trabaja sobre alfa premultiplicado; un plano constante queda
  constante.

### 3. Luz

- `L = normalize(cos θ·cos φ, sin θ·cos φ, sin φ)`, con `θ` el acimut y `φ` la
  inclinación.
- Para una altura `h`, la normal es `N = normalize(-∂h/∂x, -∂h/∂y, 1)`.
- `difusa = max(dot(N, L), 0)`; `ambiente = 0.28`;
  `sombreado = ambiente + (1 - ambiente)·difusa`.
- `especular = pow(max(dot(N, normalize(L + (0,0,1))), 0), brillo)` con
  `brillo = 32` por defecto; se suma con el color de luz.
- El resultado se mezcla con el color base según `intensity`; el color de la
  zona en sombra se aplica con `shade_color` si existe.
- Todo en luz lineal; se recorta a `0..=1` antes de volver a sRGB.

La convención se prueba con una luz superior izquierda: el borde superior
izquierdo de un relieve debe ser más claro que el inferior derecho. Un test
falla si se invierte el signo de la normal.

### 4. Composición

- RGBA premultiplicado en lineal.
- `behind`: la sombra o el resplandor se dibujan primero, sobre transparente;
  el elemento se dibuja encima.
- `flattened`: el elemento completo, ya acabado, se dibuja en lugar del vector.
- El `blend` y la opacidad del nodo se aplican una sola vez, al final, como
  hoy; los `blend` internos de textura y relieve solo mezclan su capa.
- Ningún acabado cambia el alfa del elemento salvo `SoftEdge` (lo erosiona) y
  las sombras o resplandores (que añaden alfa fuera).

### 5. Semilla y determinismo

- La semilla efectiva es `hash(node_id, stack_hash, seed)`; si `seed == 0`, se
  usa la del nodo.
- El ruido es value noise/fBm en espacio del documento, no en píxeles de
  pantalla, para que la vista previa y la exportación coincidan a distintas
  resoluciones.
- Dos renderizados con la misma semilla, el mismo stack y la misma escala son
  bit a bit idénticos.
- No se usa el reloj, el orden de iteración de un `HashMap` ni estado global.

## Contrato de render

```rust
pub struct FinishSpec {
    pub stack: FinishStack,
    /// Píxeles de dispositivo por unidad del documento.
    pub scale: f32,
    /// Semilla estable del nodo.
    pub seed: u64,
}

pub struct FinishInput<'a> {
    /// RGBA premultiplicado en lineal, del tamaño de la caja más el bleed.
    pub rgba: ImageView<'a>,
    /// Cobertura 0–1 del elemento, mismo tamaño.
    pub mask: &'a [f32],
}

pub struct FinishPlan {
    /// Capa que va detrás del elemento (sombra o resplandor).
    pub behind: Option<ImageBuf>,
    /// Capa que va encima del elemento y recortada a su silueta (sombra
    /// interior o hundido).
    pub overlay: Option<ImageBuf>,
    /// Elemento aplanado con los acabados de superficie.
    pub flattened: Option<ImageBuf>,
    /// Margen que el plan necesita alrededor de la caja, en px de dispositivo.
    pub bleed: Margins,
}

pub fn plan_finish(
    input: &FinishInput<'_>,
    spec: &FinishSpec,
    quality: Quality,
) -> Result<FinishPlan, FinishError>;
```

- Si solo hay sombra y no hay acabado de superficie, `flattened` es `None` y
  `behind` lleva la sombra: el texto y los vectores siguen siendo vectores en
  PDF y SVG. Una sombra interior va en `overlay`, recortada a la silueta.
- Si hay relieve, textura o acabado artístico, `flattened` lleva el elemento
  completo y `behind` puede llevar la sombra.
- `bleed` se calcula con el alcance de cada acabado activo; nunca es menor que
  el de la sombra.
- `Quality::{Preview, Export}` cambia muestras y kernels, no la geometría.

### Grafo y backend

- Nuevo `RenderOp::ApplyFinish { spec: FinishSpec }` que se aplica a la capa
  actual y la hace crecer por `bleed`.
- El backend CPU llama a `plan_finish`; si hay `behind`, lo dibuja antes de la
  capa; si hay `overlay`, lo dibuja encima y recortado a la silueta; y si hay
  `flattened`, sustituye la capa.
- El backend PDF/SVG: si `flattened` existe, rasteriza la capa y la inserta
  como imagen PNG con alfa a la resolución de exportación; si solo hay
  `behind`, dibuja la sombra como imagen y el vector original encima.
- PPTX: usa sombra nativa para `ShadowKind::Soft` o `Glow` sin `spread` ni
  acabado artístico; en el resto, imagen.
- El lienzo llama a `plan_finish` sobre la capa cacheada del nodo y dibuja
  `behind` y `flattened` (o el vector si no hay `flattened`).

Una prueba de paridad compara el píxel del lienzo y el de exportación con
tolerancia 1/255 para el mismo `FinishSpec` y la misma escala.

## Panel compartido

Un solo componente, `finish_panel`, con estas secciones en orden:

1. **Relieve** (si el nodo lo admite).
2. **Textura**.
3. **Sombra**.
4. **Acabado artístico**.
5. **Efectos heredados**: luces de forma, efectos de letras y sombra de imagen
   antigua, en modo lectura con un botón que abre su panel actual.

Reglas:

- Cada sección tiene un interruptor de encendido, un botón «Quitar» y un
  acordeón; solo una sección abierta a la vez para no llenar el Inspector.
- El panel se muestra para forma, texto, imagen y línea. Para grupo, marco,
  QR, tabla, gráfico y 3D muestra «Este elemento no admite acabados todavía».
- Selección múltiple: los valores comunes se muestran; los distintos muestran
  «Varios». Un cambio se aplica a todos los nodos compatibles en **un solo paso
  de deshacer**.
- Los deslizadores se agrupan por gesto: arrastrar y soltar es un paso de
  deshacer, no uno por píxel. Se reutiliza la fusión de transacciones de
  `gafira-edit`.
- El panel no usa modales. La vista previa de cada sección es una baldosa
  canónica de 96 px (cuadrado redondeado + «Aa») renderizada por el mismo
  pipeline.
- Textos: la sección «Efectos de letras» sigue siendo la de la 089; los
  acabados se aplican después y no la sustituyen.
- Imágenes: la sección «Sombra» detecta la sombra antigua de `ImageLook` y
  muestra «Sombra antigua · Convertir»; la conversión es la spec 121.
- Formas con luz (`ShapeEffect`): las luces son un reemplazo del relleno, no un
  acabado; el panel muestra la sección heredada y desactiva relieve/textura
  mientras haya luz, con una explicación de una línea.

## Comandos y deshacer

- `gafira-edit` añade `Command::SetFinish { nodes: Vec<(NodeId, FinishStack)> }`
  y su inverso; la UI calcula el stack resultante por nodo antes de emitirlo.
- Cada gesto del panel produce un comando; un arrastre se fusiona en una
  transacción.
- Copiar estilo (`Part::Effects`) incluye el `FinishStack`. Pegar en un nodo
  incompatible omite las secciones incompatibles y muestra un aviso con la
  lista de lo omitido, sin fallar.
- Deshacer y rehacer restauran el stack anterior y la caché se invalida por
  hash.

## Validación y límites

`FinishProblem` distingue `NotFinite`, `OutOfRange`, `MissingAsset`,
`TooLarge` y `UnsupportedNode`. `ValidationError::InvalidFinish { node, problem }`
se añade a la validación del documento.

| Límite | Valor |
| --- | --- |
| Grosor de relieve | 200 px |
| Altura de relieve | 100 |
| Escala de textura | 0.05–20 |
| Perspectiva de textura | 4 esquinas finitas, área no nula |
| Imagen de textura | 8192 × 8192 px |
| Pincel o papel | 2048 × 2048 px |
| Capas de sombra | 3 |
| Bleed por lado | 4096 px |
| Raster de acabado | 16384 px por lado |
| Semilla | `u64`; 0 usa la del nodo |

- Un número no finito se rechaza; no se sanea en silencio.
- Un asset ausente se rechaza al cargar el documento; la UI puede ofrecer
  «quitar textura» o sustituirla por una procedural.
- Los acabados en nodos no compatibles se rechazan con `UnsupportedNode`.
- El documento antiguo sin `finish` carga sin error y sin cambios.

## Persistencia

- `ElementBase.finish` se serializa solo si no está vacío.
- Las texturas, pinceles y papeles del usuario se guardan en la tabla de
  assets del `.gaf` por hash de contenido; el JSON solo lleva `AssetRef`.
- Las texturas procedurales y los pinceles incorporados se identifican por
  enum y se regeneran en tiempo de ejecución; no se guardan píxeles.
- No se guardan miniaturas del acabado en el documento; se regeneran.
- Un `.gaf` con un asset de acabado ausente falla la validación con
  `MissingAsset`, no dibuja un acabado a medias.

## Rendimiento y caché

- `FinishCache` en `gafira-raster`: clave `(node_id, content_hash, stack_hash,
  scale_milli, quality)`, valores `ImageBuf` + último uso.
- Presupuesto 256 MB; expulsa el menos usado. `BTreeMap` para orden estable.
- La caché se invalida al cambiar cualquier campo del nodo, el stack, el asset
  o la escala de render.
- Vista previa: como máximo media resolución y 4 muestras; exportación: escala
  completa y 16 muestras si el medio lo pide.
- Un nodo visible en el lienzo se recalcula como máximo una vez por cambio,
  no en cada frame.
- Presupuesto orientativo: 1024 × 1024 px con relieve y sombra suave en menos
  de 16 ms en un CPU moderno; si se supera, la UI muestra el indicador de
  coste y permite bajar la calidad de vista previa.

## Accesibilidad e i18n

- Todas las etiquetas viven en `assets/i18n/es.toml` y `en.toml` con claves
  `finish.*`; no hay texto de interfaz incrustado.
- Cada control tiene nombre accesible, valor actual y unidad; los diales de luz
  se pueden mover con las flechas y anuncian el ángulo.
- El panel es navegable con teclado; los acordeones usan el patrón de botón y
  región expandible.
- Los colores de estado no son el único indicador de «activo»: hay texto.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S117-01 | Modelo aditivo | `ElementBase.finish` existe, un documento anterior carga con el stack vacío y un documento nuevo hace ida y vuelta sin perder campos |
| S117-02 | Pipeline único | `plan_finish` produce `behind`, `flattened` y `bleed`; el mismo stack da el mismo resultado en lienzo y exportación con tolerancia 1/255 |
| S117-03 | Distancia con signo | La SDF de un rectángulo de 7 × 7 da las distancias euclídeas conocidas dentro y fuera; el antialias se conserva en la banda |
| S117-04 | Panel compartido | Forma, texto, imagen y línea abren el mismo `finish_panel`; grupo y especializados muestran el aviso |
| S117-05 | Selección múltiple | Un cambio en tres nodos es un solo paso de deshacer y muestra «Varios» cuando los valores difieren |
| S117-06 | Herencia visible | Luces, efectos de letras y sombra de imagen aparecen en el panel sin cambiar sus datos |
| S117-07 | Copiar estilo | `Part::Effects` copia y pega el stack entre nodos compatibles; lo incompatible se omite con aviso |
| S117-08 | Exportación | PDF y SVG conservan vectores y texto si solo hay sombra; con acabado de superficie insertan una imagen con alfa; PPTX usa sombra nativa cuando puede |
| S117-09 | Validación | Valores no finitos, fuera de rango, assets ausentes y nodos no compatibles se rechazan con `InvalidFinish` |
| S117-10 | Caché | Cambiar un campo invalida la caché; el mismo nodo no se recalcula en cada frame |
| S117-11 | Determinismo | La misma semilla, stack y escala producen bytes idénticos; distinta semilla cambia el ruido |
| S117-12 | i18n | No hay texto de interfaz incrustado; las claves `finish.*` existen en español e inglés |

## TDD

Casos que deben fallar primero:

1. `s117_01_finish_round_trip` y `s117_01_old_document_without_finish_loads`
   en `gafira-doc/tests/finish.rs`.
2. `s117_02_sdf_of_a_rectangle` y `s117_02_blur_keeps_a_constant_field` en
   `gafira-raster/src/finish/`.
3. `s117_02_plan_shadow_only_keeps_vectors` en `gafira-render/tests/finish.rs`.
4. `s117_04_the_same_panel_for_shape_text_image_and_line` en `gafira-ui`.
5. `s117_05_three_nodes_one_undo` en `gafira-edit`.
6. `s117_07_copy_effects_carries_finish` en `gafira-ui/src/paint.rs`.
7. `s117_08_pdf_keeps_text_with_shadow_only` en `gafira-io-pdf`.
8. `s117_09_invalid_finish_is_rejected` en `gafira-doc/tests/finish.rs`.
9. `s117_10_cache_invalidates_on_edit` en `gafira-raster`.
10. `s117_11_same_seed_same_bytes` en `gafira-raster`.

## Evidencia para cerrar

- Pruebas anteriores en verde y los gates de `AGENTS.md`.
- Captura del panel con una forma, un texto y una imagen con el mismo acabado.
- Comparación lienzo/exportación del mismo nodo.
- Prueba manual del titular con un documento que ya tenga luces, efectos de
  letras y sombra de imagen, comprobando que no se pierde nada.

## Decisiones de implementación

Ajustes al código actual, sin cambiar el comportamiento pedido:

- **Comando:** `Command` es un trait de `gafira-edit`, no un enum. El acabado se escribe con `Property::Finish(FinishStack)` en `SetProperty`; si los nodos de una selección reciben stacks distintos, un `SetProperty` por nodo dentro de una `Transaction`. Fusión de gestos, deshacer y la prueba de propiedades de V14 son las de `SetProperty`.
- **Calidad:** `gafira_raster::Quality` ya existe (calidad de foto); la calidad del acabado es `FinishQuality::{Preview, Export}`.
- **Nombres:** `gafira_doc::ShadowKind` (085) y `gafira_doc::Margins` ya existen; los tipos nuevos son `FinishShadowKind` y `Bleed`.
- **Desenfoque:** se reutiliza `effects::blur::blur_plane` tal cual (gaussiana separable, σ = radio/2, transparente fuera); el campo `blur` es su radio en px de dispositivo. No se añade otro desenfoque.
- **Grafo:** `RenderOp` vive en `gafira-ports`; `ApplyFinish` se añade allí y lo atienden el planificador, el backend CPU y los exportadores.
- **Lienzo:** el lienzo no rasteriza cada nodo; un nodo con acabado se dibuja con el mismo grafo y el mismo backend CPU que la exportación, en una textura cacheada por la clave del acabado.
- **PDF/SVG:** hoy un efecto aplana la página entera; `ApplyFinish` se resuelve antes de llegar al exportador (`behind` y `flattened` como imágenes, el resto en vector).
- **Duplicar y pegar:** `NodeSpec` lleva el `finish`, para que duplicar, copiar y pegar lo conserven.
- **Asset ausente:** `MissingAsset` se comprueba en la pasada de fuentes de imagen, la única que ve la tabla de assets.
- **Ángulo de la sombra:** se valida en −360–360, no −180–180, para admitir los valores iniciales de la 121 (hundido a 225°).
- **Antialias de la SDF:** en la banda, un píxel parcialmente cubierto toma `(a − 0.5) / max(|∇a|, 1)`; el gradiente de un borde antialiasado de un píxel es como mucho 1.
- **Origen de la capa:** `FinishInput` lleva `origin` (posición en la página del píxel superior izquierdo), para que el ruido caiga en el mismo punto del documento en cada tesela.
- **Mientras ningún acabado dibuja:** `finish::is_drawn` es falso para todo stack en la 117; el grafo no emite `ApplyFinish` y PDF/SVG conservan sus vectores. Cada spec 118–121 lo activa para su acabado. Un `ApplyFinish` que llega a PDF/SVG usa por ahora el raster de página existente; la 121 conserva el vector cuando solo hay sombra.
- **Secciones activables (titular):** las cuatro secciones se encienden, se quitan y se guardan, y avisan «Se verá en el lienzo en una próxima versión» hasta su spec.
- **Iconos, no glifos:** cerrar el aviso usa `Icon::Close`; el nombre de la sección se resalta cuando está abierta.

## Evidencia

Pruebas (todas fallaron primero o no compilaban sin el código nuevo, salvo la del desenfoque, que reutiliza `blur_plane`):

| Requisito | Prueba | Estado |
| --- | --- | --- |
| S117-01 | `gafira-doc/tests/finish.rs`: `s117_01_finish_round_trip`, `s117_01_old_document_without_finish_loads` | hecho |
| S117-02 | `gafira-raster` `finish::tests`: `s117_02_plan_of_an_empty_stack_and_its_bleed`, `s117_02_blur_keeps_a_constant_field`, `s117_02_the_light_comes_from_the_upper_left`; `gafira-render-cpu` `finish::tests::s117_02_the_plan_layers_compose_in_order` | hecho; la paridad lienzo/exportación pasa a la 118 (S118-11) |
| S117-03 | `s117_02_sdf_of_a_rectangle` | hecho |
| S117-04 | `finish_panel::tests::s117_04_which_elements_take_finishes`; el Inspector dibuja el panel con uno y con varios (`s117_05_the_panel_sets_several_elements_in_one_step`) | hecho |
| S117-05 | `gafira-edit/tests/finish.rs` (`s117_05_three_nodes_one_undo`, `s117_05_the_command_refuses_invalid_finishes`), `finish_panel::tests::s117_05_mixed_state_and_one_change_for_all`, `editor::tests::s117_05_*` | hecho |
| S117-06 | `Legacy` en el panel: luz, efectos de letras («Abrir») y sombra antigua («Convertir» desactivado hasta la 121), sin tocar sus datos | hecho; revisado por el titular |
| S117-07 | `paint::tests::s117_07_copy_effects_carries_finish`, `finish_panel::tests::s117_07_paste_keeps_what_fits_and_names_the_rest` | hecho, con aviso de lo omitido |
| S117-08 | `gafira-io-pdf` `s117_08_pdf_keeps_text_with_shadow_only` | vectores y texto con sombra sola; la imagen con alfa del acabado de superficie llega con la 118 y la sombra nativa de PPTX con la 121 |
| S117-09 | `s117_09_invalid_finish_is_rejected` | hecho |
| S117-10 | `s117_10_cache_invalidates_on_edit`; el acabado entra en la clave de contenido del grafo | hecho; el «una vez por cambio» del lienzo pasa a la 118 |
| S117-11 | `s117_11_same_seed_same_bytes` | hecho |
| S117-12 | claves `finish.*` en `es.toml` y `en.toml`; `s17_03_every_key_the_shell_shows_exists_in_both_languages`, `s15_05` | hecho |

Comandos de cierre (2026-11-28): `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked --no-fail-fast`, los pasos `policy` de `ci.yml` (V5, V12, ARQ-107, V13, V14) y `python3 tools/sync_agents.py --check`, sin fallos.

Prueba del titular: compilación de la rama en modo release; panel en forma, texto, imagen y línea, «Varios», deshacer, aviso en grupos y formas con luz; aceptada.

## Riesgos y decisiones abiertas

- **Duplicación de renderizadores**: el lienzo no consume `RenderOp`; esta spec
  obliga a compartir `plan_finish` y la capa base, pero la unificación completa
  del dibujo del lienzo es un trabajo aparte. Si no se comparte la capa base,
  la paridad de píxeles no se puede garantizar.
- **Texto aplanado**: un acabado de superficie obliga a rasterizar el texto en
  PDF/SVG. Es una pérdida de texto seleccionable; la UI lo avisa y permite
  desactivar el acabado. La sombra sola no aplana.
- **Grupos y especializados**: quedan fuera en esta versión. El campo existe
  para no cerrar la puerta, pero la validación los rechaza.
- **Rendimiento**: el pipeline es CPU; un acabado artístico con 16 muestras
  sobre una imagen grande puede tardar. La caché y la calidad de vista previa
  son parte del alcance, no una optimización posterior.
- **Nombres**: «Acabados», «Relieve», «Textura», «Acabado artístico» y «Sombra»
  son la propuesta; el titular puede cambiarlos antes de implementar. Los
  identificadores de código no cambian.
- **D-132**: si el titular fija los nombres por decisión, esta spec se
  actualiza antes de empezar.
