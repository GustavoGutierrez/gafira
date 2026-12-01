# 129 — Degradados editables, desenfoques y vidrio líquido

> **Estado:** in-progress — 2026-12-01 — D1 (degradado editable), D2 (desenfoques) y D3 (vidrio líquido) implementados y probados en la app; D4 parcial (desenfoque de movimiento, giro y zoom). Pendiente de la prueba del titular. Propuesta del titular.

## Objetivo

Que cualquiera pueda colorear una forma o un título con un degradado y colocarlo a mano sobre el lienzo: arrastrar sus extremos, añadir y mover paradas, y cambiar su color y opacidad desde ahí mismo. Que pueda desenfocar un elemento por igual o solo en una parte, y convertir una forma en un vidrio que deja ver, curvado y difuminado, lo que hay debajo.

## Alcance / no alcance

Alcance:

- **Degradado editable (D1)**:
  - Tipos: lineal con eje libre y radial con elipse libre (centro, dos radios y giro), en formas y textos.
  - Tiradores en el lienzo: extremos, radios y paradas. Se elige una parada pulsando sobre ella; un clic en la línea añade otra.
  - Barra flotante junto a la parada elegida: su color y su opacidad (titular).
  - Barra de contexto: lineal o radial, «Invertir colores», «Girar 90°», «Circular», «Restablecer», la posición de la parada (%) y «Quitar parada».
  - «Desvanecer» y «Ajustar degradado» en el relleno de «Propiedades».
- **Desenfoque (D2)** en «Efectos»:
  - Tipos: uniforme, progresivo lineal y progresivo radial.
  - Opciones: bordes «Extender» o «Recortar a la forma», e «Invertir».
  - Las zonas nítida y suave del progresivo se mueven en el lienzo con «Ajustar desenfoque».
- **Vidrio líquido (D3)** en «Efectos»:
  - Ajustes de inicio: «Cristal claro», «Vidrio esmerilado», «Vidrio tintado», «Gota de agua» y «Vidrio ahumado».
  - Controles: distorsión, difusión del fondo, brillo de borde y tinte. En «Avanzado», ancho del borde y dirección de la luz.
  - Se ve lo que ya está dibujado debajo, en el lienzo y en toda exportación.
- **Desenfoque de movimiento, giro y zoom (D4 parcial).**

No alcance (pendiente):

- **Degradados:**
  - El degradado por puntos.
  - El foco desplazado del radial.
  - Repetir o reflejar fuera de los extremos.
  - Interpolar en sRGB lineal u Oklab: sigue en sRGB, como los degradados existentes.
  - «Guardar como degradado».
  - Un degradado en el contorno.
- **Desenfoques:** desenfoque por zonas pintadas con pincel, y «Conservar alfa».
- **Vidrio:** luz direccional con relieve.
- **Rendimiento:**
  - Medidas de rendimiento por percentiles.
  - Mallas y niveles en caché por revisión.
  - Composición en GPU: el render es en CPU y comparte la imagen del lienzo con la exportación.
- **Validación con personas** sin experiencia previa.

## Modelo

- **`GradientKind` gana `Axis`:** `from` y `to` en la caja unidad del elemento.
- **`GradientKind` gana `Ellipse`:** `center` en la caja unidad, `radii` en fracciones del ancho y del alto, y `angle_deg`.
- **Compatibilidad de los degradados:** `Linear` y `Radial` se leen y se escriben como antes. Al editarlos en el lienzo pasan a `Axis` o `Ellipse` con el mismo aspecto (`placed`).
- **Desenfoque:** `FinishStack` gana `blur: Option<BlurFinish>`, con tipo, intensidad, `from`/`to`, `center`/`radii`/`angle_deg`, `invert` y borde.
- **Vidrio:** `FinishStack` gana `glass: Option<GlassFinish>`, con distorsión, difusión, ancho y brillo de borde, ángulo de luz y tinte.
- **Compatibilidad del efecto:** una pila sin ellos conserva sus bytes.
- **Edición:** cada arrastre en el lienzo es un solo paso de deshacer, porque los cambios se agrupan en un gesto. La vista previa se dibuja aparte y no entra en el historial.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S129-01 | Degradados colocados a mano. | `position` de `Axis` y `Ellipse` es exacta en extremos, mitad, giro y radios. Una geometría degenerada da el último color. Un valor no finito se rechaza. El lienzo, el render en CPU, SVG, PDF y PowerPoint dibujan los dos tipos. El lienzo da los mismos colores que el documento (`s129_01_*`). |
| S129-02 | Editar el degradado en el lienzo. | **Arrastres:** un extremo mueve el eje y Mayús lo gira de 45° en 45°. Un radio gira y estira la elipse. Una parada se desliza entre sus vecinas. **Prioridad del clic:** un extremo gana a la parada que tiene encima y la elige. **Paradas:** un clic en la línea añade una parada del color que se ve ahí, sin cambiar el aspecto; Supr la quita, siempre que queden dos. **Acciones de la barra:** «Invertir colores» refleja las posiciones y conserva los saltos. «Girar 90°» y «Restablecer» actúan sobre la geometría y «Circular» iguala los radios. **Desvanecer:** un color entero que acaba transparente (`s129_02_*`). |
| S129-03 | Color y opacidad en la parada (titular, 2026-12-01). | Junto a la parada elegida, en el lienzo, una barra con su color (selector) y «Opacidad» con deslizador y %. Bajar la opacidad no deja bordes grises. |
| S129-04 | Desenfoque. | **Uniforme:** suaviza el borde y conserva la cantidad. **Recortar a la forma:** no pasa de la silueta. **Progresivo:** da exactamente el píxel original donde es nítido y mezcla niveles por varianza donde no. **Invertir:** cambia de lado la zona nítida. **Radial:** mantiene nítido el centro. **Movimiento:** arrastra solo en su dirección. **Márgenes:** el margen y el alcance crecen con la intensidad. **Interfaz:** tarjetas con muestras, ajustes y «Ajustar desenfoque» en la barra para el lineal y el radial (`s129_04_*`, `s129_06_*`). |
| S129-05 | Vidrio líquido. | **Fondo:** el vidrio claro muestra exactamente lo que tiene debajo, solo dentro de la silueta. **Distorsión:** curva el borde. **Sin nada debajo:** solo se ven el tinte y el brillo. **Composición:** el resultado sobre el fondo es `mix(fondo, vidrio, cobertura)`, sin fondo duplicado. **Render en CPU:** lee la capa de debajo o la tesela. **Lienzo:** lo dibuja en su sitio con lo que hay debajo y lo rehace cuando eso cambia. **Tarjetas:** muestran franjas de color bajo el vidrio (`s129_05_*`). |

| S129-06 | Vidrio líquido creíble (titular, 2026-12-01). | **Refracción:** un bisel redondeado curva hacia dentro lo que rodea al vidrio, más cuanto más cerca del canto; cada color se curva un poco distinto. **Reflejo:** el canto refleja el interior según el ángulo. **Luz:** una línea de luz en el canto, más viva hacia la luz, y una sombra interior en el lado opuesto. **Preajustes:** cinco: «Cristal claro», «Vidrio esmerilado», «Vidrio tintado», «Gota de agua» y «Vidrio ahumado». **Varios elementos:** el vidrio funciona con elementos encima, con varios vidrios a la vez y con otros efectos. **Fotos:** muestra las fotos que tiene debajo. **Vista previa:** se recorta a la silueta del elemento (`s129_05_*`). |
| S129-07 | Más control del desenfoque (titular, 2026-12-01). | **Controles nuevos:** «Zona nítida» (0–95 % del radio) en el radial, «Desenfoque mínimo» y «Desvanecer» en los progresivos. **Tiradores en el lienzo:** el eje de «Movimiento» da su dirección y distancia; «Giro» y «Zoom» mueven su centro (`s129_07_*`). |

## TDD

Lógica crítica con pruebas primero:

- **Modelo y JSON:** `crates/gafira-doc/tests/s129_gradient_geometry.rs` y `s129_finish.rs`.
- **Geometría de edición:** `gafira-ui`, `gradient_edit::tests`.
- **Paridad lienzo y documento:** `canvas::tests::s129_01_*`.
- **Desenfoque y vidrio:** `gafira-raster`, `finish::soften::tests`.
- **Tarjetas válidas:** `soften_panel::tests`.

El resto se probó a mano en la app: tiradores, parada nueva, opacidad, radial, vidrio sobre una plantilla y desenfoque progresivo.
