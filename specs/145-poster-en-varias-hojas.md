# 145 — Póster en varias hojas

> **Estado:** in-progress — 2026-12-19 — implementada en `feat/145-poster-varias-hojas`: motor (`gafira_geom::poster`), PDF por hoja (`gafira_io_pdf::poster`, vectorial y aplanado sin costuras) y diálogo «Archivo → Póster en varias hojas…»; faltan las capturas y la aceptación del titular en la app.

## Objetivo

Una persona quiere colgar un diseño de 60 × 45 cm y solo tiene una impresora Carta. En Gafira elige **Exportar → Póster en varias hojas**, indica 60 cm de ancho y ve cómo quedará el diseño repartido en seis hojas. Descarga un PDF, imprime al 100 %, recorta y une las piezas. El proyecto conserva sus dimensiones, objetos y resolución originales.

**Principio de implementación.** Escalar el diseño completo una sola vez en coordenadas físicas. Cada hoja muestra una ventana distinta de esa misma composición. Si se escala cada fragmento para llenar su hoja, la última fila o columna se deforma y las uniones dejan de coincidir.

## Alcance / no alcance

Alcance, en tres entregas (§ Diseño, «Orden de implementación»):

1. **Primera entrega:** motor geométrico con pruebas, página o selección, recorte, Carta y A4, orientación manual, tamaño por hojas o por medida, márgenes, solape, vista previa y PDF multipágina.
2. **Ayudas de montaje:** marcas, códigos, mapa de montaje, selección de piezas para reimprimir, estimación de calidad y comparación automática de orientaciones.
3. **Compatibilidad avanzada:** calibración por impresora, modo sin bordes, papel personalizado y «Recortar para llenar» una cuadrícula fija.

No alcance: imprimir directamente (la primera versión delega en el visor del sistema), cambios en el formato `.gaf`, enviar imágenes a servidores, marcas de agua.

## Dependencias

- La acción «Exportar», el render de página y de selección, las unidades (`gafira-geom`), la gestión de tareas en segundo plano y el escritor PDF existentes: se reutilizan sus controles, estilos, traducciones y diálogos de guardado.
- `gafira-brand` para la interfaz; `egui-ui-design` para el diálogo.
- Supuesto: todo funciona sin conexión; cancelar o cerrar no toca el historial de deshacer.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S145-01 | Ejemplo de 60 × 45 cm | Seis páginas Carta verticales. La página 6 coincide con la tabla y no se amplía. |
| S145-02 | Carta del ejemplo, ancho 607,700 mm y luego 607,701 mm | Tres y cuatro columnas, respectivamente. Ninguna página adicional en el límite exacto. |
| S145-03 | A4 vertical, márgenes de 5 mm, sin guías ni solape, diseño de 400 × 574 mm | Dos columnas y dos filas de 200 × 287 mm útiles. |
| S145-04 | Imagen menor que el área útil, modo físico | Una página con la medida pedida, sin ampliación automática. |
| S145-05 | Activar marcas en el ejemplo vertical | Ocho páginas. Ninguna marca invade el arte. Al desactivarlas vuelve a seis. |
| S145-06 | Seleccionar únicamente F2-C3 | PDF de una página idéntica a la sexta original. |
| S145-07 | Foto con EXIF rotado, selección con máscara y texto | Orientación, encuadre y composición coinciden con la vista del editor. |
| S145-08 | Imprimir una diagonal, una regla y una sombra que atraviesen cuatro piezas | Al reconstruir digitalmente no aparecen huecos ni saltos mayores de un píxel a la resolución de prueba. |
| S145-09 | Márgenes asimétricos, orientación horizontal y última fila parcial | Las distancias al borde y el sentido vertical coinciden con el plan. |
| S145-10 | Cancelar durante la escritura o simular disco lleno | La interfaz responde, no queda PDF incompleto y el archivo previo permanece intacto. |
| S145-11 | Solape igual al ancho útil, valor negativo o recorte vacío | Se identifica el campo incorrecto y se bloquea la exportación. |
| S145-12 | Prueba física con dos hojas vecinas | Las reglas de 100 mm miden entre 99 y 101 mm y la franja repetida coincide al superponerla. |

## TDD

Lógica crítica (geometría, conteo de hojas, ventanas, conversión a puntos PDF): pruebas que deben fallar primero.

1. `s145_01`: el ejemplo de 60 × 45 cm en Carta vertical da 3 × 2 hojas con las ventanas de la tabla del ejemplo; horizontal da 3 × 3.
2. `s145_02`: el límite exacto 607,700 mm da tres columnas y 607,701 mm cuatro, sin hoja fantasma por coma flotante.
3. `s145_03`: A4 vertical, márgenes de 5 mm, sin guías ni solape, 400 × 574 mm da 2 × 2 hojas de 200 × 287 mm útiles.
4. `s145_04`: un origen menor que el área útil en modo físico da una hoja, sin ampliar.
5. `s145_05`: con guías de 4 mm el ejemplo pasa a ocho hojas; sin ellas vuelve a seis.
6. `s145_11`: solape igual al ancho útil, valores negativos, recorte vacío y área agotada son errores con el campo nombrado.
7. Propiedades: para dimensiones variadas, la unión de las ventanas cubre exactamente el póster, cada ventana está dentro de sus límites y cada par de vecinos comparte S en su eje.
8. Conversión: Carta vertical mide 612 × 792 pt; la Y del PDF se calcula una sola vez.

Integración (sin TDD estricto): el diálogo, la vista armada y por hojas, el PDF leído por un lector independiente y reconstruido con imágenes de prueba.

## Evidencia esperada

- Pruebas `s145_*` y de propiedades en verde; gates de `AGENTS.md`.
- PDF del ejemplo abierto en un lector independiente: seis páginas de 612 × 792 pt.
- Capturas del diálogo (vista armada y por hojas) en claro y oscuro.
- La prueba física (S145-12) necesita una impresora real: se registra el procedimiento y el resultado del titular; no se inventa.

## Riesgos y decisiones abiertas

- Preservar vectores y texto en el PDF depende de lo que permita el escritor PDF actual; si no, se rasteriza por hoja o por bandas a 300 ppp con la misma escala y fase de muestreo global.
- La calibración y el modo sin bordes dependen de cada impresora; se entregan en la tercera fase.
- Dónde vive el diálogo: dentro de «Exportar» como un formato más o como una entrada propia; se decide al leer el código de exportación.

## Diseño

### 3. Integración y flujo

Antes de implementar, localizar en el repositorio la acción de exportar, el render de página y selección, las unidades, la gestión de tareas y el escritor PDF. Reutilizar sus controles, estilos, traducciones y diálogos de guardado. Los nombres de módulos indicados aquí son orientativos.

1. **Origen.** Abrir la página activa o elegir la selección si existe. Para una foto externa utilizar el flujo habitual de abrir imagen y después exportar. La página incluye su fondo y respeta sus límites. La selección incluye solo los objetos elegidos, con transformaciones, máscaras, trazos y efectos visibles. Resolver orientación EXIF una sola vez.
2. **Encuadre.** Iniciar con todo el origen. Permitir recortar, desplazar el encuadre y restablecerlo sin editar el documento. Mostrar en gris el contenido excluido. Un cambio de recorte conserva el ancho elegido y recalcula la altura, salvo que el usuario haya fijado la altura.
3. **Papel.** Elegir Carta o A4, orientación y perfil de impresión. Mostrar dimensiones útiles y una advertencia si los márgenes son estimados.
4. **Tamaño.** Elegir el ancho en hojas o una medida física. Mantener la proporción. Actualizar el resumen y las líneas de unión al cambiar cualquier valor.
5. **Revisión.** Alternar entre póster armado y hojas separadas. Revisar calidad, zonas repetidas, márgenes y piezas parciales. Permitir ampliar una hoja o elegirla para reimpresión.
6. **Salida.** Pulsar **Exportar PDF**, elegir ubicación y ver progreso por hoja. Al terminar, ofrecer **Abrir PDF** y mostrar las instrucciones de impresión. La primera versión delega la impresión al visor del sistema.

Todo el proceso debe funcionar sin conexión. No enviar imágenes a servidores ni agregar marcas de agua. Cancelar o cerrar devuelve al editor sin modificar el historial de deshacer.

### 4. Controles y comportamiento

Panel de opciones junto a una vista previa amplia, dentro de la superficie de exportación existente. Resumen y acción principal siempre visibles. En ventanas estrechas, permitir desplazar las opciones sin perder el resumen.

| Control | Valor inicial propuesto | Regla |
|---|---|---|
| Papel | Carta, 215,9 × 279,4 mm | A4 mide 210 × 297 mm. Horizontal intercambia ancho y alto del papel, sin girar la obra. |
| Orientación | Vertical | Ofrecer horizontal. En modo físico, también automática, con el total de hojas de ambas alternativas. En empate conservar la actual. |
| Tamaño | 3 hojas de ancho | Entero positivo. Calcular filas y tamaño final. Al cambiar a cm, conservar el ancho calculado. |
| Medida física | Ancho o alto en cm, mm o pulgadas | La última dimensión editada gobierna. Aceptar coma o punto decimal. Al volver a hojas, avisar si cambia la medida. |
| Márgenes | 5 mm por lado como estimación inicial | Permitir vincular o editar los cuatro lados. Priorizar el perfil calibrado. |
| Solape | 5 mm | Una misma franja de imagen aparece en hojas contiguas. Cero permite unir a tope. |
| Marcas y códigos | Desactivados | Al activarlos reservar 4 mm adicionales por lado dentro de la zona imprimible. Recalcular y mostrar cualquier aumento de hojas. |
| Sin bordes | Desactivado | Requiere confirmar compatibilidad y prueba de escala. Sin marcas usa toda la hoja si la prueba lo permite. |
| Fondo | Blanco | Componer transparencia sobre el fondo de impresión. Conservar el fondo explícito de la página. |
| Páginas | Todas | Selección por clic o rango. Mantener los identificadores originales. |

**Diferencia entre llenar hojas y respetar medidas.** En modo por hojas se llena el ancho útil del conjunto. Puede sobrar papel abajo. En modo físico se respeta el tamaño final aunque sobre papel a la derecha o abajo. Si se desea llenar una cuadrícula exacta de C × F hojas, ofrecer como opción avanzada **Recortar para llenar**. Calcular la proporción de la cobertura total, mostrar el recorte y exigir que se aplique antes de exportar. Nunca estirar los ejes por separado.

**Vista armada.** Dibujar el contenido una vez, las uniones y las bandas de solape semitransparentes. Mostrar códigos F1-C1, F1-C2, etc. en pantalla aunque su impresión esté desactivada. La retícula es una superposición de interfaz. No incluirla en el arte.

**Vista por hojas.** Mostrar el papel blanco, margen no imprimible sombreado, marcas opcionales, imagen repetida y sobrante exterior con tramas distinguibles. Al seleccionar una hoja, indicar qué bordes cortar y qué franjas conservar. Ofrecer acceso por teclado y etiquetas accesibles. No depender solo del color.

### 5. Motor geométrico

Trabajar en milímetros con origen arriba a la izquierda, X hacia la derecha e Y hacia abajo. Usar f64 para transformaciones. Para cálculos de conteo se recomienda aritmética entera en micrómetros con redondeo único de las dimensiones físicas. Las cifras redondeadas de la interfaz nunca se reutilizan como entrada.

#### 5.1 Superficie disponible

Sean P y Q las dimensiones de la hoja orientada. L, R, T y B son márgenes físicos de izquierda, derecha, arriba y abajo. G es la reserva por lado para guías y S el solape. W y H representan el área útil de imagen por hoja.

```text
W = P - L - R - 2G
H = Q - T - B - 2G
dx = W - S
dy = H - S
cobertura_x(C) = W + (C - 1) × dx
cobertura_y(F) = H + (F - 1) × dy
```

Exigir valores finitos, márgenes y reservas no negativos, W y H positivos y 0 ≤ S < min(W,H). El solape se descuenta una sola vez por unión. Los bordes externos no necesitan solape adicional.

#### 5.2 Tamaño y cantidad de hojas

Sean a y b el ancho y alto del origen tras el recorte, en la misma unidad. Sean A y D el ancho y alto finales del póster.

```text
Por columnas C       A = cobertura_x(C)    D = A × b / a
Por ancho A          D = A × b / a
Por altura D         A = D × a / b

C = 1 + ceil(max(0, A - W) / dx)
F = 1 + ceil(max(0, D - H) / dy)
total = C × F
```

En modo por columnas conservar el entero solicitado. En Rust usar división entera hacia arriba sobre el exceso positivo y multiplicación comprobada para el total. Si se redondea la dimensión derivada a micrómetros, mantener la escala uniforme original para el dibujo. Evitar una hoja fantasma por error de coma flotante.

Para orientación automática calcular dos planes con idéntico tamaño final y sus márgenes correspondientes. Elegir el de menor total. Si solo existe calibración para una orientación, señalar la alternativa como estimada. En modo por hojas cambiar de orientación modifica el ancho físico, por lo que se muestra el nuevo tamaño antes de aplicar.

#### 5.3 Ventanas de impresión

Anclar el póster arriba a la izquierda. Para cada fila i y columna j desde cero, recorrer primero las columnas y después pasar a la siguiente fila.

```text
x = j × dx                         y = i × dy
fin_x = min(x + W, A)              fin_y = min(y + H, D)
ancho_impreso = fin_x - x          alto_impreso = fin_y - y
destino_en_hoja = (L + G, T + G)
pagina = i × C + j + 1
```

Para un recorte con origen (u,v) y dimensiones (a,b), la ventana en coordenadas originales va de (u + x·a/A, v + y·b/D) a (u + fin_x·a/A, v + fin_y·b/D). Conservar decimales hasta rasterizar. Aplicar recorte al destino de tamaño real. Dejar en blanco el sobrante de la hoja parcial.

El borde izquierdo de cada pieza interior coincide con el inicio de la franja repetida en la pieza anterior. Para simular el póster armado, colocar las piezas posteriores encima de las anteriores. El mismo punto global debe tener el mismo color en las copias del solape.

### 6. Ejemplo verificable en papel Carta

Imagen de 4000 × 3000 px, sin recorte. Ancho final de 600 mm, márgenes de 5 mm, solape de 5 mm y guías impresas desactivadas.

| Magnitud | Vertical | Horizontal |
|---|---:|---:|
| Superficie útil por hoja | 205,9 × 269,4 mm | 269,4 × 205,9 mm |
| Avance por hoja | 200,9 × 264,4 mm | 264,4 × 200,9 mm |
| Columnas × filas | 3 × 2 | 3 × 3 |
| Hojas | **6** | **9** |
| Póster terminado | 60 × 45 cm | 60 × 45 cm |

Distribución vertical en milímetros, medida desde el origen del póster.

| Página | Pieza | Intervalo X | Intervalo Y | Imagen en la hoja |
|---:|---|---|---|---|
| 1 | F1-C1 | 0–205,9 | 0–269,4 | 205,9 × 269,4 |
| 2 | F1-C2 | 200,9–406,8 | 0–269,4 | 205,9 × 269,4 |
| 3 | F1-C3 | 401,8–600 | 0–269,4 | 198,2 × 269,4 |
| 4 | F2-C1 | 0–205,9 | 264,4–450 | 205,9 × 185,6 |
| 5 | F2-C2 | 200,9–406,8 | 264,4–450 | 205,9 × 185,6 |
| 6 | F2-C3 | 401,8–600 | 264,4–450 | 198,2 × 185,6 |

La segunda hoja repite los últimos 5 mm de la primera. La sexta conserva su tamaño parcial. Si se eligen **3 hojas de ancho** en vez de 60 cm, el resultado mide 607,7 × 455,775 mm antes del redondeo. Si se activan guías de 4 mm por lado manteniendo 60 cm y orientación vertical, tres columnas cubren 583,7 mm y hacen falta cuatro columnas, es decir, ocho hojas.

### 7. PDF y calidad de imagen

- Crear un PDF multipágina con una hoja física completa por pieza, incluida la última. Convertir milímetros a puntos mediante mm × 72 / 25,4. Carta vertical debe medir 612 × 792 pt. Mantener MediaBox y CropBox del tamaño del papel. No rotar dos veces.
- Si el escritor usa origen inferior izquierdo, para un rectángulo de altura h colocado a distancia superior t usar y = (Q − t − h) × 72 / 25,4. Aplicar la conversión una sola vez.
- Guardar el estado gráfico, recortar a la ventana de destino, trasladar el origen global a (L + G − x, T + G − y) en coordenadas superiores, dibujar la composición escalada y restaurar el estado. Dibujar las guías solo después de restaurarlo.
- Si el exportador lo permite, reutilizar una imagen PDF compartida o un Form XObject para la composición. Preservar trazados y texto vectorial cuando el motor lo soporte. Si se requiere rasterización, generar por hoja o por bandas a 300 ppp configurables, con la misma escala y fase de muestreo global. Incluir píxeles vecinos para interpolación y el radio de efectos antes de recortar. Evitar costuras en sombras y desenfoques.
- Para mapas de bits calcular PPI efectivo = min(px_ancho × 25,4 / A, px_alto × 25,4 / D), usando solo los píxeles del recorte. El ejemplo da 169,3 ppp. Mostrar aviso orientativo por debajo de 150 y destacado por debajo de 100. Permitir continuar. Aumentar la resolución de salida no recupera detalle. Para objetos mixtos evaluar cada imagen a su tamaño final, excluyendo vectores.
- Si se activan guías, colocar pequeñas marcas alineadas con las cuatro esquinas de la imagen efectiva dentro de las bandas reservadas, código de pieza y flecha superior. No imprimir líneas sobre la imagen. Si no cabe el código, conservar las marcas y mostrar el código en el mapa de montaje.
- Ofrecer un mapa de montaje independiente con miniatura, numeración y orientación. No agregarlo al conteo ni al PDF de piezas por defecto. Al reimprimir, conservar rectángulos, tamaños y códigos del plan completo.

### 8. Impresión, calibración y armado

**Texto junto a Exportar PDF**

> Imprime a tamaño real (100 %), a una cara y con una página por hoja. Elige el mismo papel que en Gafira. Desactiva «Ajustar a página», la impresión en mosaico del visor y cualquier ampliación automática. Prueba primero dos hojas vecinas.

**Calibración propuesta.** Generar aparte una hoja del papel y orientación elegidos con reglas de 100 mm en ambos ejes, indicadores numerados desde cada borde hacia dentro y una flecha superior. El usuario mide las reglas y registra el primer indicador completamente visible en cada lado. Si alguna regla difiere más de 1 mm, recomendar corregir la escala del controlador y repetir antes de guardar. Si las reglas coinciden, usar los márgenes medidos y permitir añadir una holgura. Guardar el perfil local por impresora, papel, orientación y modo de borde. Invalidar la selección al cambiar alguno de esos datos.

El modo sin bordes puede ampliar y recortar el contenido incluso con el visor al 100 %. Si falla la calibración, ofrecer volver a márgenes seguros. Una salida hasta el borde del papel solo es viable cuando la impresora y el controlador la admiten. Para obtener un póster sin márgenes visibles con una impresora convencional, recortar el papel exterior.

**Montaje con solape**

1. Distribuir las hojas según el mapa, todas con la misma orientación. Identificar las piezas por detrás antes de cortar los códigos.
2. Recortar los márgenes blancos hasta el límite de la imagen, incluido el sobrante de las hojas parciales. Conservar la franja de imagen repetida.
3. Empezar por F1-C1. Colocar la pieza derecha sobre la izquierda y hacer coincidir los 5 mm repetidos. Fijar por detrás. Completar cada fila.
4. Superponer la fila inferior sobre la superior del mismo modo. Verificar la continuidad antes de pegar. Con solape cero, juntar los bordes recortados sin superponerlos.

### 9. Arquitectura sugerida para Rust y egui

Separar el cálculo puro de la interfaz y del backend PDF. Adaptar estos contratos al modelo existente.

```rust
enum SizeMode {
    Columns(u32),
    WidthUm(u64),
    HeightUm(u64),
}

struct Tile {
    row: u32,
    col: u32,
    page: u32,
    poster_rect: RectUm,
    paper_rect: RectUm,
}

struct PosterPlan {
    paper: SizeUm,
    poster: SizeUm,
    columns: u32,
    rows: u32,
    tiles: Vec<Tile>,
    warnings: Vec<PrintWarning>,
}

fn plan(source: &SourceBounds, options: &PosterOptions)
    -> Result<PosterPlan, PosterError>;
```

- **Modelo.** PosterOptions reúne origen, recorte, modo de tamaño, papel, orientación, márgenes, guías, solape y fondo. RectUm y SizeUm representan geometría física en micrómetros. Validar antes de convertir desde campos de texto. La selección de páginas filtra la salida después de crear el plan.
- **Interfaz.** Calcular geometría al modificar opciones. Usar una miniatura compartida y dibujar la retícula con egui. Renderizar el detalle bajo demanda. Descartar respuestas antiguas mediante un identificador de revisión. Si cambia la cuadrícula, restablecer la selección de impresión y avisar.
- **Exportación.** Capturar una versión inmutable del contenido y del plan. Usar el mismo plan en la vista previa, el mapa y el PDF. Procesar fuera del hilo de interfaz, limitar memoria a los recursos compartidos y la hoja o banda actual. Guardar en un archivo temporal junto al destino y finalizar solo tras cerrar correctamente el PDF.
- **Errores.** Bloquear origen vacío, recorte degenerado, dimensiones inválidas, área útil agotada, solape excesivo y selección vacía. Comprobar desbordamientos y memoria antes de reservar las piezas. Mostrar el total antes de generar trabajos grandes. Si faltan recursos, falla el disco o se cancela, eliminar el temporal, conservar cualquier archivo anterior y mantener los ajustes para reintentar.
- **Preferencias.** Recordar papel, unidades y último perfil en los ajustes locales. No persistir la imagen ni el recorte como preferencias globales. La primera versión no requiere cambios en el formato .gaf.

### 11. Orden de implementación

1. **Primera entrega.** Motor geométrico con pruebas, página o selección, recorte, Carta y A4, orientación manual, tamaño por hojas o medida, márgenes, solape, vista previa y PDF multipágina.
2. **Ayudas de montaje.** Marcas, códigos, mapa, selección de piezas, estimación de calidad y comparación automática de orientaciones.
3. **Compatibilidad avanzada.** Calibración por impresora, modo sin bordes, papel personalizado y llenado por recorte de una cuadrícula fija.
