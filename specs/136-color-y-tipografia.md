# 136 — Temas de color y tipografía

> **Estado:** in-progress — 2026-12-02 — primera entrega implementada (§12): modelo de roles y tema por página, catálogo de 54 paletas, 6 variantes y 8 juegos de fuentes, pestaña «Temas» en la barra lateral, asignación de roles sugeridos y comandos reversibles; pruebas `s136_*` en verde. Falta la prueba del titular y lo que §12.4 deja para después.

**Plataforma** · Editor de escritorio en Rust y egui  
**Objetivo** · Cambiar en un clic el aspecto de un diseño editable mediante una paleta, un juego tipográfico o un tema completo, manteniendo su composición y jerarquía.

## 1. Métodos públicos, licencias y decisión técnica

| Fuente | Hallazgo y uso en Gafira | Condiciones |
|---|---|---|
| **Heckbert, 1980/1982 · Color Image Quantization for Frame Buffer Display** | Describe el corte mediano para resumir colores de una imagen. Usar una implementación propia en Rust de la técnica clásica, acotada a sugerir muestras de una foto. | La publicación histórica permite estudiar la técnica. El texto, las figuras y el código ajeno tienen sus propias condiciones. [Tesis pública en MIT](https://dspace.mit.edu/entities/publication/5b06f680-ef27-4b63-8753-453a693629c5) · [Ficha del artículo en CMU](https://publications.ri.cmu.edu/color-image-quantization-for-frame-buffer-display) |
| **Design Tokens Community Group · Format Module 2025.10** | Separa valores de referencias y permite que un valor semántico apunte a una muestra. Ese patrón sirve para vincular rellenos y tipografía. Gafira conserva su propio esquema y puede añadir interoperabilidad más adelante. | El informe comunitario se publica bajo el acuerdo final del grupo. Los compromisos sin regalías alcanzan las reivindicaciones esenciales cubiertas por ese acuerdo y sus participantes. [Formato y referencias](https://www.w3.org/community/reports/design-tokens/CG-FINAL-format-20251028/) · [Compromisos](https://www.w3.org/community/design-tokens/spec/292/commitments) |
| **Ottosson, 2020 · OKLab** | Usar distancia en OKLab para sugerir muestras visualmente próximas y distinguir similitud de contraste. La comparación es auxiliar. Los valores editados siguen siendo exactos. | El autor ofrece el código de ejemplo en dominio público o bajo MIT. El proyecto Rust `palette` es una opción dual MIT/Apache-2.0 si Gafira necesita una dependencia. Preferir la utilidad equivalente ya existente. [Método y licencia del ejemplo](https://bottosson.github.io/posts/oklab/) · [Licencia de palette](https://github.com/Ogeon/palette/#license) |
| **W3C · WCAG 2.2** | Usar la razón de luminancia relativa para verificar contraste en el diseño aplicado. Implementar la fórmula con el motor de color actual. | Se usa como referencia de criterios y cálculos, sin incorporar el texto ni afirmar certificación integral del diseño. [WCAG 2.2](https://www.w3.org/TR/WCAG22/) |
| **Çelebi, 2011 · Improving the Performance of K-Means for Color Quantization** | Evalúa agrupamiento de colores y el impacto de inicialización y costo. Usar como referencia para comparar resultados de extracción en fotos si el corte mediano resulta insuficiente. | La prepublicación es pública. La adopción de código exigiría verificar su licencia específica. [Prepublicación](https://arxiv.org/abs/1101.0395) |
| **Chang et al., 2015 · Palette-Based Photo Recoloring** | Estudia extracción y modificación de píxeles mediante paletas. Sirve para distinguir una paleta sugerida de una herramienta de recoloración de fotos. | Se cita como investigación conexa. El alcance aprobado extrae muestras y conserva la foto. [Publicación y preprint](https://pixl.cs.princeton.edu/pubs/chang_2015_ppr/index.php) |

### 1.1 Alcance de la revisión de patentes

La reivindicación independiente 1 de **US12412320B2** reúne procesamiento de fragmentos, agrupación, generación de varias soluciones de recoloración, puntuación de cada solución, selección y aplicación. La reivindicación 1 publicada en la continuación **US20250371757A1** está formulada de manera más amplia. Describe identificar fragmentos, determinar sus nuevos colores y sustituir los originales. Esa reivindicación publicada prescinde de una puntuación de varias soluciones. La existencia de esta publicación motivó un cambio de arquitectura en Gafira. **Cambiar tema sustituye la referencia de estilo del ámbito y sus valores de respaldo como unidad. Las propiedades de cada objeto conservan sus referencias o valores fijos. El renderizador resuelve el estilo al dibujar.** El comando de cambio de tema no identifica fragmentos para reescribir sus colores. El inventario se consulta en una acción separada. Las asociaciones nuevas se crean al insertar objetos temáticos o cuando la persona edita explícitamente sus vínculos. El corte mediano opera exclusivamente sobre muestras de una foto y produce una lista de colores. [Patente concedida](https://patents.google.com/patent/US12412320B2/en#claims) · [Continuación publicada](https://patents.google.com/patent/US20250371757A1/en#claims)

El método histórico de corte mediano ya estaba divulgado décadas antes de esta familia y aparece citado como técnica previa en otras publicaciones de patentes. La antigüedad del método y la ausencia de código propietario respaldan la elección del núcleo clásico. Pueden existir derechos sobre mejoras, combinaciones o implementaciones específicas. El alcance efectivo depende de reivindicaciones, estado y territorios. La revisión es documental y acotada a las fuentes identificadas. La autorización de uso del código y una conclusión de libertad de operación son comprobaciones diferentes. [Antecedente citado en US5049986A](https://patents.google.com/patent/US5049986A/en) · [OMPI sobre software](https://www.wipo.int/en/web/copyright/activities/software) · [USPTO sobre alcance de reivindicaciones](https://www.uspto.gov/patents/basics/manage)

### 1.2 Material distribuible

- **Código.** Implementación propia en Rust, reutilizando la infraestructura de Gafira. Para dependencias añadidas, registrar URL, versión, licencia aplicable y avisos. MIT y Apache-2.0 son opciones con condiciones. Apache-2.0 concede derechos de patente delimitados a las contribuciones cubiertas y es compatible con combinar código en un proyecto GPLv3 según la ASF. [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0.html) · [Compatibilidad](https://www.apache.org/licenses/GPL-compatibility.html)
- **Catálogo.** Incluir combinaciones propias y composiciones de Gafira elaboradas con muestras de fuentes cuyas licencias autoricen adaptación y redistribución. Open Color y Radix Colors se verificaron en las versiones de §7. Conservar los avisos íntegros al incorporarlas. Una URL introducida por la persona se interpreta localmente como dato para su documento. Las importaciones personales quedan fuera del catálogo distribuido. [Open Color 1.9.1](https://www.npmjs.com/package/open-color/v/1.9.1) · [Radix Colors 3.0.0](https://www.npmjs.com/package/@radix-ui/colors/v/3.0.0)
- **Fuentes.** Conservar los avisos y la licencia exacta del archivo que se distribuya. Inter y Lora tienen referencias OFL verificadas. El resto de perfiles propone familias candidatas y exige verificar el archivo y la revisión concreta antes de empaquetarlos. OFL permite incluir fuentes en aplicaciones, con sus condiciones sobre redistribución y nombres reservados al modificar. [Inter](https://github.com/google/fonts/blob/main/ofl/inter/METADATA.pb) · [Lora](https://github.com/google/fonts/blob/main/ofl/lora/OFL.txt) · [SIL](https://software.sil.org/fonts/faq/)

## 2. Integración con Gafira

Auditar el selector de color, muestras del documento, panel de página o diseño, edición de texto, estilos de plantilla, catálogo de fuentes, degradados, activos vectoriales, bloqueos, historial, serialización de `.gaf` y exportación. Registrar el comportamiento actual, el punto de entrada, la representación de cada propiedad y el cambio necesario. La capacidad existente debe verificarse en el repositorio.

Reutilizar estilos, menús, miniaturas, controles de color, fuentes, renderizado y flujos de confirmación de Gafira. Usar el panel existente de página o diseño como entrada principal y enlazar desde el selector de color cuando corresponda. Reusar el Kit de Marca como origen de paletas y fuentes si ya está disponible. Implementar el análisis y la planificación en Rust, con egui para controles, vista previa y navegación. Mantener las convenciones de ventanas y páginas existentes.

**Terminología del modelo**

| Concepto | Contrato |
|---|---|
| Paleta | Lista ordenada de muestras con identificadores estables y valores en un perfil declarado. Cada muestra puede tener un nombre. |
| Tema | Paleta más una asignación de roles, un juego de fuentes opcional y variantes explícitas. Puede resultar de un preajuste, archivo, plantilla, Kit de Marca o diseño. |
| Rol de color | Función visual estable como fondo, superficie, texto principal o acento. Una propiedad almacena `Fijo(valor)` o `Vinculado(rol, respaldo)`. Elegir tema actualiza el ámbito, sin escribir estas propiedades. |
| Rol tipográfico | Título 1, subtítulo, párrafo y, si el modelo admite jerarquía adicional, H3–H5, pie y cita. La función del texto puede existir independientemente de color y fuente. |
| Tema actual | Identidad y versión almacenadas cuando existen, más estado de las vinculaciones, los ajustes manuales y los ámbitos. En un archivo histórico se muestra una paleta detectada con roles sugeridos y una acción para confirmarlos. |
| Variante | Tabla de roles predefinida y versionada. Mantiene la semántica de los roles e intercambia únicamente los valores declarados en la variante. |

## 3. Requerimientos funcionales

| ID | Requerimiento | Resultado esperado |
|---|---|---|
| RF-01 | Mostrar el tema actual y las muestras del documento. | Mostrar procedencia, rol, HEX y usos. Identificar ajustes manuales, ámbitos con temas mixtos y diseños con paleta detectada. |
| RF-02 | Explorar el catálogo local. | Tarjetas con muestras y ejemplo tipográfico. Buscar por nombre y filtrar por uso o estilo claro y oscuro. La ficha de catálogo muestra la procedencia. Mostrar qué ofrece la tarjeta, ya sea color, fuentes o tema completo. |
| RF-03 | Aplicar en un clic. | Un clic en la tarjeta aplica en el alcance visible el modo **Solo colores**, **Solo tipografía** o **Tema completo**. Mostrar **Vista previa** como acción independiente para comparar antes de confirmar. Deshacer está disponible inmediatamente tras aplicar. |
| RF-04 | Elegir alcance. | Página actual por defecto. Permitir páginas seleccionadas y diseño completo mediante la selección existente. Mostrar cuántas páginas se verán afectadas. Con alcance mixto, mantener consistencia por rol y reportar excepciones locales. |
| RF-05 | Ver variantes y comparar. | **Variaciones** recorre en orden declarado las variantes de la tarjeta. La misma variante produce la misma asignación con el mismo estado de origen. Ninguna variante se elige por puntuación automática. Cada vista previa parte de la revisión de origen, incluso al alternar paletas. |
| RF-06 | Crear, editar e importar paletas y temas. | Crear desde muestras manuales, Kit de Marca, diseño actual o una foto. Pegar HEX o una URL compatible de paleta. Leer la secuencia HEX localmente y guardar el resultado en el ámbito personal o en el diseño. Revisar roles y familias antes de guardar. |
| RF-07 | Editar una muestra compartida. | Elegir la muestra por ID desde el selector existente. Actualizar su valor en el ámbito y reflejarlo en los usos ya vinculados. Para colores fijos, permitir editar o vincular explícitamente los objetos seleccionados desde el inspector. |
| RF-08 | Proteger la intención visual. | Admitir exclusión de tema o color fijo por propiedad en el inspector. Conservar bloqueos, logos protegidos, fotografías, posición, máscaras, capas, enlaces de activos y editabilidad. |
| RF-09 | Aplicar colores por función. | Actualizar fondo, superficies, rellenos, trazos, acentos y texto mediante los roles confirmados o ya explícitos. Mantener editable la geometría de los degradados. Conservar la distinción entre estados o series cuando haya colores aptos. |
| RF-10 | Aplicar fuentes por jerarquía. | Actualizar H1, subtítulo y párrafo con las familias y estilos del tema, mantener énfasis por tramo y advertir sobre sustitución o desbordamiento. Asignar roles desde el inspector cuando una inferencia sea incorrecta. |
| RF-11 | Examinar y corregir incidencias. | Mostrar texto con contraste bajo o no verificable, fuente o glifo ausente, colisión tipográfica, gamut y elementos omitidos. Ofrecer acceso al objeto afectado y a sus controles actuales. |
| RF-12 | Persistir y revertir. | Un comando reversible por alcance y aplicación. Guardar identidad, versión y valores resueltos para abrir sin depender del catálogo remoto. Usar las mismas propiedades y renderizado al exportar. |
| RF-13 | Reutilizar un tema en nuevas páginas y objetos. | Si el documento ya usa estilos vinculados, insertar desde los preajustes actuales con sus roles. Cambiar una página no modifica por efecto colateral una muestra global vinculada a páginas fuera del alcance. |
| RF-14 | Exponer mapa de cambios. | Agrupar en el resumen muestras por uso, indicar antes y después, roles asignados y excepciones. Permitir resolver ambigüedades desde controles existentes. |

### 3.1 Reglas de edición

- Diferenciar **color temático**, **heredado** y **fijo**. Si la persona edita un valor local desde el inspector, conservarlo como ajuste manual según las reglas de herencia del editor. Ofrecer **Restablecer al tema**.
- Para archivos históricos, aplicar el tema a propiedades que ya tengan vínculo nativo. Mostrar **Asignar roles** para valores fijos, incluso si su tipo sugiere una asociación obvia. Separar las sugerencias de los vínculos confirmados y permitir aceptarlas por lote. Si se omite ese paso, se conservan los valores pendientes. Explorar el panel no migra el diseño.
- En tema completo, resolver en la tabla el nuevo color de fondo y las fuentes, componer el texto con sus nuevas métricas y comprobar contraste y desbordamiento en la geometría final. En **Solo tipografía**, conservar los colores y verificar el contraste sobre la composición existente. En **Solo colores**, conservar las familias, tamaños, cajas y métricas tipográficas.
- Editar varias páginas resuelve un estilo nominal común. Las excepciones de texto se representan como roles de primer plano distintos o ajustes explícitos. Los avisos identifican los casos que necesitan revisión. Si una página contiene objetos protegidos, la tarjeta mantiene el alcance y respeta las excepciones.
- La vista previa y un clic directo comparten planificador y validaciones. Las incidencias recuperables acompañan el resultado. Un fallo estructural cancela el comando completo. Una página vacía conserva su estructura y no recibe contenido ficticio.

## 4. Detección de la paleta y el tema actual

### 4.1 Diseños editables y diseños históricos

1. **Identidad exacta.** Resolver `theme_id`, versión, variante, ámbito y asociaciones persistidas. Si existe sobrescritura mostrar **Tema personalizado** junto a su tema base. Si las páginas del ámbito difieren, mostrar **Temas mixtos**. Usar valores resueltos incluso si desaparece el catálogo.
2. **Inventario de propiedades.** Recorrer páginas, grupos y objetos en orden estable. Registrar ID de página, objeto y ruta de propiedad, tipo, color original, perfil, alfa, visibilidad, límites y procedencia. Leer fondos, pinturas sólidas, paradas de degradado, trazos, atributos de texto, ranuras de SVG y series editables soportadas. Las fotos se excluyen del inventario editable. Guardar ocurrencias y mostrar las de capas ocultas o bloqueadas con su estado.
3. **Muestras exactas.** Reutilizar IDs de muestras existentes. Normalizar a un espacio común para comparar y conservar el color fuente con su perfil. Para mostrar colores cercanos, usar distancia euclídea en OKLab (ΔEOK) y representantes estables, con umbral configurable y calibrado. Mantener visibles o expandibles los valores exactos. Los colores cercanos siguen separados para edición exacta e inspección. Alfa y modo de mezcla se registran aparte. El blanco de papel implícito se distingue de un relleno blanco editable.
4. **Roles inferidos.** Primero mostrar vínculos explícitos y señales de tipo. Después sugerir roles en este orden fondo real de página, texto según su superficie, fondos editables de bloques, rellenos/contornos por categoría y acentos. Un rectángulo inferior que cubre casi toda la página puede sugerirse como superficie dominante, con señales adicionales de orden y cobertura. Usar área visible recortada, número de páginas, recurrencia y jerarquía. Mostrar el motivo por el que se sugirió un rol. Los grupos visuales del selector nunca se convierten automáticamente en grupos de propiedades para aplicar un tema. La frecuencia sola favorece iconos repetidos y puede confundir acentos con fondos.
5. **Resumen legible.** Ordenar por rol y, dentro de él, por área visible aproximada, número de ocurrencias y desempate estable. Informar el número de colores extra y permitir expandir. Si no hay identidad persistida, usar **Paleta detectada**. Una similitud con un preajuste se puede mostrar como sugerencia, sin identificarlo como tema aplicado.

### 4.2 Fotos como fuente de inspiración

La acción **Extraer paleta** recibe una foto y devuelve de una a diez muestras. El número pedido es un máximo. Los recursos originales conservan sus píxeles.

1. Tomar una cuadrícula determinista del recorte visible o de toda la imagen, con hasta 16 384 muestras, en orden fila–columna. Convertir al espacio sRGB de trabajo con el motor existente, ignorar alfa cero y ponderar cada muestra por su alfa de 8 bits. Si no hay muestras válidas, ofrecer volver al selector con un aviso.
2. Construir un histograma exacto de RGB de 8 bits y pesos enteros. Empezar con una caja que contiene los colores distintos. Repetir hasta el máximo solicitado mientras existan cajas divisibles. Elegir la caja por mayor peso, luego por mayor rango de canal y finalmente por orden estable de creación.
3. Dividir por el canal de mayor rango con prioridad R, G, B en empate. Ordenar por ese canal y la tupla RGB completa. Cortar en el primer punto cuya suma acumulada alcance la mitad del peso total. Limitar el índice para que ambas mitades contengan al menos un color. Las cajas de un solo color quedan cerradas.
4. Representar cada caja mediante la media ponderada de los canales y redondeo explícito al entero más próximo, con empate hacia arriba. Unificar representantes idénticos sumando su peso. Ordenar por peso descendente y RGB ascendente. Devolver menos muestras si la entrada tiene pocos colores.
5. Ofrecer las muestras en el selector con procedencia **Foto**. La elección, el ajuste de roles y el guardado son acciones de la persona. El resultado del extractor no se usa para aplicar un tema sin selección explícita.

Probar fotos opacas, recortes, transparencias, paletas con pocos valores, empates y ejecución repetida. Si el muestreo o la representación del color cambian entre versiones, fijar la versión del extractor en el diagnóstico. La comparación futura con otro método se hace sobre la calidad de las muestras de fotos, fuera de la aplicación de temas.

## 5. Aplicación determinista de temas

### 5.1 Roles de colores

| Rol | Uso |
|---|---|
| `canvas` | Fondo editable de página. |
| `surface` | Tarjetas, paneles, placas y superficies de texto. |
| `text_primary`, `text_secondary` | Títulos y cuerpo principal, textos de apoyo y pies según el contexto. |
| `text_on_surface`, `text_on_accent` | Primer plano sobre una superficie o acento concretos. Elegir por contraste y presencia de vínculo explícito. |
| `accent_1`, `accent_2` | Elementos de jerarquía y decoraciones controladas por el tema. |
| `border` | Contornos o separadores cuyo color está vinculado. |
| `series[n]`, `semantic[estado]` | Series y estados explícitos. Conservar identificadores, leyendas y codificación alternativa cuando exista. |

Un tema puede asignar varias funciones a la misma muestra. Un color exacto de origen puede aparecer como fondo, texto o icono. El tema usa la función del vínculo. La edición de muestra usa su identidad y alcance.

### 5.2 Procedimiento

1. **Resolver el alcance.** Capturar la revisión, las páginas, el modo y la variante elegida. Resolver la tabla de roles del tema, sus alias, valores de respaldo y fuentes. Validar ciclos, tipos y roles requeridos al cargar el tema.
2. **Cambiar el ámbito.** Guardar en un solo comando el estado anterior y posterior del tema efectivo por página o documento, según el alcance. **Solo colores** sustituye la referencia cromática. **Solo tipografía** sustituye la tipográfica. **Tema completo** cambia ambas. El comando consume IDs de página y una tabla prevalidada.
3. **Dibujar y exportar desde el ámbito.** Cuando el renderizador lee una propiedad vinculada, hace una consulta a la tabla efectiva. Un fondo y el texto sobre un botón pueden usar roles diferentes aunque coincidieran sus HEX anteriores. Los valores fijos y los respaldos conservan su función. Las fuentes aquí resueltas alimentan el motor tipográfico. El exportador utiliza la misma resolución.
4. **Validar en una lectura independiente.** Comparar la vista previa o el render final con los criterios de contraste, legibilidad y estructura. Si hay una incidencia, mostrarla para corregir desde el inspector. El resultado del validador solo alimenta diagnósticos.
5. **Persistir y revertir.** Guardar la variante, los valores de la tabla y sus IDs. Deshacer restaura el ámbito elegido. Rehacer usa el estado confirmado. El cambio de tema conserva los datos serializados de cada objeto. La vinculación manual y la edición de una muestra son comandos independientes.
6. **Proteger elementos.** Al proteger un objeto vinculado, guardar su apariencia resuelta como ajuste fijo o captura de estilo por el mecanismo de bloqueo. Antes de reactivar la herencia, ofrecer volver a vincular explícitamente. La acción de protección ocurre al marcar el objeto, fuera del comando de tema.

```text
cambiar_tema(alcance, tema, variante, modo)
    estado_nuevo = validar_y_resolver_tabla(tema, variante, modo)
    confirmar_cambio_de_ambito(alcance, estado_nuevo)

pintura_efectiva(propiedad, estilo_de_pagina)
    para Fijo(valor), devolver valor
    para Vinculado(rol, respaldo), consultar rol y usar respaldo si falta
```

Ejemplo con **Gala de Bronce**. Si el original usa `#FFFFFF` en el fondo y en un texto sobre un botón oscuro, pueden tomar valores diferentes. Al aplicar el tema base, el fondo usa `#141A26`. El relleno del botón puede pasar a `#DBA253`, y su texto a `#111827` por el rol de texto sobre acento. Un fondo, un botón y sus letras conservan sus respectivos objetos y el texto sigue editable.

### 5.3 Contraste y materiales

- Usar luminancia relativa del color final convertido a sRGB para objetivos de pantalla. Razón = (L más clara + 0,05) / (L más oscura + 0,05). Usar **4,5:1** para texto normal y **3:1** para texto grande cuando su tamaño efectivo de salida cumpla el criterio WCAG. Ante duda de tamaño efectivo, aplicar 4,5:1. Para gráficos informativos, usar 3:1 donde corresponda y mantener etiquetas, patrones o símbolos. Son criterios de evaluación del diseño, sin certificación automática del documento completo. [WCAG 2.2](https://www.w3.org/TR/WCAG22/)
- Estimar el fondo efectivo detrás de los glifos usando capas, clip, alfa y composición del renderizador. Para un sólido usar su color compuesto. Para foto o degradado muestrear áreas bajo el texto con límites de trabajo, verificar el peor contraste medido y marcar como estimado. Si el fondo es transparente y se desconoce el destino, mostrar contraste indeterminado y permitir probar sobre blanco u oscuro. Considerar primero la superficie del documento. No insertar placas ni modificar la foto automáticamente.
- Mantener perfiles de origen y gestión de color en vista previa y salida. Usar OKLab para distancia y OKLCH cuando sea necesario derivar tintas o adaptar croma. Limitar gamut con la infraestructura de color existente. Separar semejanza perceptual de contraste de luminancia. Evitar redondear RGB repetidamente entre aplicaciones. [W3C CSS Color 4](https://www.w3.org/TR/css-color-4/)
- Un degradado puede tener roles en cada parada o ajuste fijo. Conservar orden, posiciones, ángulos, focos, geometría, alfa e interpolación. Comprobar la progresión clara–oscura cuando represente relieve o lectura. Avisar si las paradas pierden su diferenciación y permitir ajustar sus asociaciones. Dejar fijo un degradado sin vínculos confirmados.
- Editar rellenos y bordes por propiedad. Las fotos, videos y texturas rasterizadas conservan sus píxeles. Los logos con protección de marca y SVG sin ranuras editables quedan fijos. Los colores de sombras y efectos solo cambian cuando están asociados al tema. Para 3D, conservar cámara, geometría y materiales sin vínculos.
- Para gráficos editables, usar vínculos por ID estable de serie y paleta categórica, secuencial o divergente acorde a su semántica. Si no hay suficientes colores distinguibles, mantener series existentes con aviso. No reemplazar el significado de colores de seguridad, señalización, mapas de calor o códigos de marca de forma inferida.

## 6. Tipografía por rol

| Rol | Detección y aplicación |
|---|---|
| **Título 1** | Usar rol o estilo explícito. En histórico, inferir a partir del tamaño efectivo respecto al cuerpo, posición destacada, peso, brevedad y separación. Un número, una letra decorativa o un logo textual grande no bastan como señal. |
| **Subtítulo** | Usar el rol existente o buscar un texto cercano al título, con relación de alineación, menor peso o tamaño y separación coherentes. Conservar títulos alternativos que tengan función independiente. |
| **Párrafo** | Usar estilo explícito o la combinación de fuente y tamaño más representativa del cuerpo, considerando varios textos de lectura. Conservar listas, enlaces y jerarquía entre cuerpos. |
| **H3–H5, pie, cita** | Respetar roles ya definidos. Si el tema no declara estos niveles, seguir solo el alias explícito que indique. En los demás casos, conservar la familia y permitir asignación manual. |

**Orden de señales.** Asignación manual, rol declarado por plantilla o estilo guardado y sugerencia para archivos históricos. Para inferencia inicial se puede usar tamaño relativo al cuerpo, posición, peso y longitud con dos señales independientes como mínimo. Ejemplo calibrable para H1, tamaño al menos 1,45 veces el del cuerpo más evidencia estructural. La heurística propone un rol que la persona puede confirmar. La familia o el tamaño por sí solos no activan cambios de texto.

**Conservación.** Mantener contenido, negritas, cursivas, subrayado, estilos por tramo, saltos manuales, interlineado relativo, dirección de escritura, alineación, transformaciones, caja y anclaje. El modo normal cambia familia y cara base y mantiene tamaño de documento. La opción explícita **Aplicar tamaños del tema** usa las proporciones del perfil tipográfico o las medidas que haya definido la plantilla. El color del texto sigue sus propios roles.

**Fuentes y ajuste.** Resolver familia y cara localmente, con fallbacks de cobertura comprobada para idioma y escritura. Conservar pesos relativos y cursiva mediante caras reales o los fallbacks existentes. Volver a componer texto con el motor de Gafira. Si cambia el reparto de líneas, revisar recorte y nuevas colisiones. Ajuste por defecto, conservar la caja y avisar si hay desbordamiento. Como corrección se puede elegir la cara de respaldo o un ajuste de tamaño acotado que use el mecanismo existente. Nunca perder contenido, convertirlo a curvas al aplicar ni reubicar capas para compensar una fuente. El aviso se enlaza al objeto afectado.

## 7. Catálogo inicial de temas

El catálogo incluye **54 paletas base**. Conserva 30 paletas propias y añade 24 composiciones creadas para Gafira con colores de Open Color y Radix Colors. Incluye además 6 variantes para un total de **60 combinaciones seleccionables**. Los valores sRGB están en orden fijo **F/S/T/A/B** y representan fondo, superficie, texto sobre fondo, acento 1 y acento 2. Conservar la tabla en el catálogo local versionado. Definir los roles de texto sobre superficie y acento para cada tarjeta al cargar su registro. En este catálogo se eligen una vez al preparar el tema, con la pareja explícita de tintas `#111827` y `#FFFFFF` y negro puro como último recurso para contrastes de texto en fondos sólidos. Al aplicar se consultan esos valores ya materializados.

Para compilar los datos del catálogo, evaluar la tinta oscura en primer lugar, luego blanco y finalmente negro puro. Fijar como valor del rol la primera tinta con contraste de al menos 4,5:1. La regla se usa sobre muestras fijas del catálogo, fuera de la aplicación al documento. Validar también la combinación F–T y conservar el color T seleccionado para el fondo. Cuando alfa o una imagen alteren la superficie real, aplicar la validación del documento de §5.3.

| Perfil | Título 1 | Subtítulo | Párrafo |
|---|---|---|---|
| P1 · Institucional | Inter Bold | Inter SemiBold | Inter Regular |
| P2 · Editorial | Playfair Display Bold | Source Sans 3 SemiBold | Source Sans 3 Regular |
| P3 · Natural | Lora Bold | DM Sans SemiBold | DM Sans Regular |
| P4 · Lúdico | Nunito ExtraBold | Nunito Bold | Nunito Regular |
| P5 · Contemporáneo | Bricolage Grotesque Bold | Inter Medium | Inter Regular |
| P6 · Técnico | Space Grotesk Bold | IBM Plex Sans Medium | IBM Plex Sans Regular |
| P7 · Retro | Archivo Black Regular | Archivo SemiBold | Archivo Regular |
| P8 · Ceremonial | Cormorant Garamond Bold | Lora Medium | Lora Regular |

Usar primero las familias del catálogo local. Empaquetar solo las familias y archivos cuyos términos se hayan verificado, conservar los avisos de licencia y proporcionar un fallback instalable o local. Para cada fuente comprobar cobertura de caracteres en español e inglés, pesos requeridos y métricas de las caras seleccionadas. [Google Fonts](https://developers.google.com/fonts/)

### 7.1 Paletas propias de Gafira

| Tema | F / S / T / A / B | Perfil | Uso propuesto |
|---|---|---|---|
| Gala de Bronce | #141A26 · #252D39 · #F3E9DA · #DBA253 · #A86753 | P2 | Premios, invitaciones formales y fotografía de producto. |
| Brisa de Sal | #F1F7F5 · #DCEAEC · #183740 · #247C89 · #DC875D | P1 | Turismo costero, hoteles y actividades acuáticas. |
| Jardín de Romero | #F6F5E8 · #E8EDD9 · #263929 · #517953 · #B77946 | P3 | Botánica, huertas y bienestar natural. |
| Mercado de Guayaba | #FFF3EC · #FCE1D6 · #51282D · #DB6470 · #548873 | P5 | Mercados locales, gastronomía y promociones frescas. |
| Leche de Lavanda | #F7F2FA · #ECE0F3 · #382D4E · #9276AA · #E19CA8 | P4 | Papelería infantil, manualidades y álbumes kawaii. |
| Carbón y Lino | #F8F6F0 · #E8E4DC · #27292C · #5F7180 · #A98061 | P6 | Portafolios, currículos y catálogos minimalistas. |
| Taller de Terracota | #FBF1E7 · #ECD8C9 · #432821 · #B45742 · #5C7771 | P3 | Cerámica, artesanía y oficios. |
| Archivo Niebla | #F2F4F7 · #E1E8ED · #253440 · #416582 · #728E87 | P1 | Documentos institucionales e informes. |
| Trópico de Tarde | #FFF8DF · #F3E8B0 · #253B3A · #168B82 · #E78C4F | P5 | Verano, festivales y turismo tropical. |
| Ventana Polar | #121D32 · #24334D · #E9F4FC · #70B6E4 · #B3D5C2 | P6 | Astronomía, tecnología y conferencias. |
| Rosa de Arcilla | #FAF0EC · #F0DDD5 · #512F38 · #AC5E73 · #7C7E65 | P8 | Floristería, cosmética y bodas. |
| Cosecha Dorada | #FFF7DB · #F4E5B5 · #493521 · #BA7934 · #687749 | P3 | Gastronomía rural, café y empaques artesanales. |
| Café de Patio | #F5EADF · #E8D0BA · #412B22 · #936044 · #618178 | P3 | Cafeterías, menús y fotografía de interiores. |
| Tinta de Librería | #F7F4EF · #EEE6D9 · #252740 · #586394 · #AD6F51 | P2 | Revistas, editoriales y boletines culturales. |
| Verde de Montaña | #ECF3ED · #D7E8DC · #17362E · #3B7D62 · #BA8851 | P3 | Senderismo, educación ambiental y ecoturismo. |
| Azul de Ingeniería | #EEF4FF · #DCE7F8 · #1C3457 · #3470A8 · #B97447 | P6 | Presentaciones técnicas, industria y consultoría. |
| Melón Suave | #FFF3EA · #FCE3CE · #47343D · #DA8574 · #789899 | P4 | Piezas familiares, repostería y recordatorios. |
| Pizarra Cobalto | #182340 · #283653 · #ECEDF8 · #7F9BE8 · #EE9D72 | P6 | Lanzamientos digitales, software y eventos nocturnos. |
| Bosque de Niebla | #182C28 · #2A4239 · #F1F1E1 · #A6BE85 · #D6A76F | P3 | Paisajismo, deportes de naturaleza e identidad ecológica. |
| Papel de Algodón | #FDFAF0 · #EEE7D8 · #3B3430 · #8A7565 · #788F83 | P8 | Diplomas, invitaciones y papelería editorial. |
| Granate de Gala | #2B1825 · #462536 · #FAF0EE · #D899A4 · #C59B67 | P8 | Teatro, moda, vino y celebraciones nocturnas. |
| Menta de Estudio | #F1F9F3 · #DDF0E7 · #27433D · #388579 · #9A71A7 | P5 | Creadores digitales, bienestar y talleres. |
| Mostaza Impresa | #FAF2D9 · #ECDFB9 · #372D24 · #B17D29 · #556E77 | P7 | Carteles retro, cafeterías y empaques. |
| Cometa de Coral | #FFF7F4 · #FCE4DD · #502C34 · #E57161 · #4D80AE | P7 | Carruseles, promociones y eventos culturales. |
| Ciruela de Medianoche | #231F38 · #36314E · #EFE9F7 · #A799DA · #E199B4 | P2 | Portadas, música, editorial y videojuegos. |
| Arena de Taller | #F3EEE5 · #E6D8C4 · #35403A · #89765E · #4F7F79 | P3 | Arquitectura, materiales y decoración. |
| Azul de Biblioteca | #EEF2F7 · #DAE4ED · #24394E · #4D739C · #B08764 | P2 | Educación, reflexión y presentaciones editoriales. |
| Durazno de Papel | #FFF7EB · #FBE6D1 · #493444 · #C97570 · #729A71 | P4 | Invitaciones infantiles, pegatinas y álbumes. |
| Marea de Jade | #112F33 · #214548 · #E8F4ED · #79C3B4 · #F0B17C | P5 | Turismo, sostenibilidad y marcas marinas. |
| Feria Violeta | #FBF3FA · #F2E0EF · #422B4E · #9D5BA4 · #537F87 | P7 | Festivales, artes escénicas y campañas creativas. |

### 7.2 Fuentes públicas y paletas adaptadas

| Fuente pública | Perfil y licencia | Qué incorporar |
|---|---|---|
| **Open Color 1.9.1** | Escalas sRGB de diez pasos para diseño de interfaz. El paquete incluye MIT con aviso de **heeyeun, 2016**. Permite copiar, adaptar, distribuir y vender con el aviso correspondiente. | 12 temas claros con fondos y superficies de baja intensidad, tinta gris y acentos cromáticos. [Muestrario](https://yeun.github.io/open-color/) · [Datos fijados a 1.9.1](https://raw.githubusercontent.com/yeun/open-color/v1.9.1/open-color.json) · [Licencia](https://unpkg.com/open-color@1.9.1/LICENSE) |
| **Radix Colors 3.0.0** | Escalas profesionales de doce pasos con versiones clara y oscura. El paquete 3.0.0 incluye MIT con aviso de **Radix, 2021**. Permite copiar, adaptar, distribuir y vender con el aviso correspondiente. | 12 temas, siete claros y cinco oscuros, con escalas cromáticas y neutros. Para mantener equivalencia con los HEX de este documento, usar las declaraciones sRGB de los CSS, antes de los bloques Display P3. [Escalas](https://www.radix-ui.com/colors/docs/palette-composition/understanding-the-scale) · [Paquete 3.0.0](https://www.npmjs.com/package/@radix-ui/colors/v/3.0.0) · [Licencia del paquete](https://unpkg.com/@radix-ui/colors@3.0.0/LICENSE) |

Los nombres, combinaciones, usos y perfiles tipográficos de las filas siguientes son de Gafira. Las cinco referencias por fila identifican las muestras exactas de la fuente. Los números de Open Color comienzan en 0. En Radix comienzan en 1 y el sufijo `-dark` identifica la escala oscura. Conservar un identificador estable de cada tema, la fuente, versión, referencias y aviso en los metadatos del catálogo. Los valores se incorporan como datos locales. Trazabilidad y actualizaciones se gestionan por versión.

**Al distribuir.** Incluir copias íntegras de los archivos `LICENSE` de los paquetes fijados en los avisos de terceros del código y de la distribución que contenga el catálogo. Esos textos se verificaron dentro de ambos paquetes. Los nombres de los proyectos se usan para acreditar la procedencia. Los perfiles tipográficos siguen las licencias de cada fuente listadas en §1.2.

#### Composiciones de Open Color

| Tema de Gafira | F / S / T / A / B | Perfil | Uso propuesto | Escalas y pasos en el mismo orden |
|---|---|---|---|---|
| Índigo de Dirección | #EDF2FF · #BAC8FF · #212529 · #4263EB · #12B886 | P1 | Institucional y consultoría. | `indigo-0 / indigo-2 / gray-9 / indigo-7 / teal-6` |
| Cian de Expedición | #E3FAFC · #99E9F2 · #212529 · #0C8599 · #FCC419 | P6 | Viajes científicos y educación. | `cyan-0 / cyan-2 / gray-9 / cyan-8 / yellow-5` |
| Menta de Laboratorio | #E6FCF5 · #96F2D7 · #212529 · #099268 · #228BE6 | P6 | Ciencia, salud y bienestar. | `teal-0 / teal-2 / gray-9 / teal-8 / blue-6` |
| Oliva de Mercado | #F4FCE3 · #D8F5A2 · #212529 · #66A80F · #FD7E14 | P3 | Alimentos vegetales y comercios locales. | `lime-0 / lime-2 / gray-9 / lime-8 / orange-6` |
| Naranja Tipográfica | #FFF4E6 · #FFD8A8 · #212529 · #E8590C · #AE3EC9 | P7 | Afiches retro y talleres creativos. | `orange-0 / orange-2 / gray-9 / orange-8 / grape-7` |
| Frambuesa de Estudio | #FFF0F6 · #FCC2D7 · #212529 · #C2255C · #7950F2 | P5 | Moda, belleza y portafolios. | `pink-0 / pink-2 / gray-9 / pink-8 / violet-6` |
| Violeta de Escena | #F3F0FF · #D0BFFF · #212529 · #6741D9 · #E64980 | P5 | Artes escénicas y promociones culturales. | `violet-0 / violet-2 / gray-9 / violet-8 / pink-6` |
| Papel de Azafrán | #FFF9DB · #FFEC99 · #212529 · #F08C00 · #4C6EF5 | P2 | Menús editoriales, libros y carteles. | `yellow-0 / yellow-2 / gray-9 / yellow-8 / indigo-6` |
| Zafiro y Ladrillo | #E7F5FF · #A5D8FF · #212529 · #1971C2 · #F03E3E | P1 | Informes, convocatorias y presentaciones. | `blue-0 / blue-2 / gray-9 / blue-8 / red-7` |
| Lápiz Digital | #F8F9FA · #E9ECEF · #212529 · #1C7ED6 · #BE4BDB | P6 | Currículos técnicos y documentación. | `gray-0 / gray-2 / gray-9 / blue-7 / grape-6` |
| Brote y Flor | #EBFBEE · #B2F2BB · #212529 · #2F9E44 · #F06595 | P4 | Papelería infantil y proyectos escolares. | `green-0 / green-2 / gray-9 / green-8 / pink-5` |
| Neblina de Uva | #F8F0FC · #EEBEFA · #212529 · #9C36B5 · #15AABF | P8 | Papelería ceremonial y fotografía. | `grape-0 / grape-2 / gray-9 / grape-8 / cyan-6` |

#### Composiciones de Radix Colors

| Tema de Gafira | F / S / T / A / B | Perfil | Uso propuesto | Escalas y pasos en el mismo orden |
|---|---|---|---|---|
| Jade Arquitectónico | #FBFEFD · #E6E9E8 · #1A211E · #29A383 · #A18072 | P3 | Arquitectura, paisajismo e interiores. | `jade-1 / sage-4 / sage-12 / jade-9 / bronze-9` |
| Tinta Índigo | #111113 · #272A2D · #EDEEF0 · #3E63DD · #23AFD0 | P6 | Tecnología, conferencias y presentaciones oscuras. | `slate-dark-1 / slate-dark-4 / slate-dark-12 / indigo-dark-9 / cyan-dark-10` |
| Iris de Galería | #FDFDFF · #E6E7FF · #272962 · #5B5BD6 · #AB4ABA | P2 | Galerías, portadas y editoriales contemporáneas. | `iris-1 / iris-4 / iris-12 / iris-9 / plum-9` |
| Carmesí de Pasarela | #FFFCFD · #EAE7EC · #211F26 · #E93D82 · #E54666 | P2 | Moda, belleza y promoción editorial. | `crimson-1 / mauve-4 / mauve-12 / crimson-9 / ruby-9` |
| Bronce de Autor | #FDFDFC · #E9E8E6 · #21201C · #A18072 · #AD7F58 | P8 | Arte, invitaciones y fotografía de producto. | `sand-1 / sand-4 / sand-12 / bronze-9 / brown-9` |
| Tomate y Trigo | #FEFDFB · #E9E8E6 · #21201C · #E54D2E · #FFC53D | P7 | Gastronomía, alimentos y afiches de mercado. | `amber-1 / sand-4 / sand-12 / tomato-9 / amber-9` |
| Petróleo Escénico | #0D1514 · #023B37 · #ADF0DD · #12A594 · #FFC53D | P5 | Conciertos, teatros y lanzamientos. | `teal-dark-1 / teal-dark-4 / teal-dark-12 / teal-dark-9 / amber-dark-9` |
| Ciruela de Club | #181118 · #451D47 · #F4D4F4 · #AB4ABA · #DE51A8 | P5 | Entretenimiento, moda y redes sociales. | `plum-dark-1 / plum-dark-4 / plum-dark-12 / plum-dark-9 / pink-dark-10` |
| Oro Mineral | #111110 · #2A2A28 · #EEEEEC · #978365 · #FFD60A | P8 | Premios, productos premium y galas. | `sand-dark-1 / sand-dark-4 / sand-dark-12 / gold-dark-9 / amber-dark-10` |
| Citrino de Primavera | #FCFDFA · #E7E9E7 · #1D211C · #BDEE63 · #3E9B4F | P4 | Infantil, jardinería y campañas de primavera. | `lime-1 / olive-4 / olive-12 / lime-9 / grass-10` |
| Cielo Cívico | #F9FEFF · #E8E8EC · #1C2024 · #7CE2FE · #0588F0 | P1 | Servicios públicos, formación y divulgación. | `sky-1 / slate-4 / slate-12 / sky-9 / blue-10` |
| Noche de Neón | #111111 · #2A2A2A · #EEEEEE · #BDEE63 · #7D66D9 | P6 | Videojuegos, cultura digital y eventos nocturnos. | `gray-dark-1 / gray-dark-4 / gray-dark-12 / lime-dark-9 / violet-dark-10` |

### 7.3 Variantes listas para cargar

Cada fila declara una segunda tabla completa. Es posible compartir muestras entre variantes mediante referencias en el catálogo.

| Tema | Variante | F / S / T / A / B |
|---|---|---|
| Gala de Bronce | Papel cálido | #F3E9DA · #E8D9C3 · #141A26 · #A86753 · #DBA253 |
| Brisa de Sal | Azul nocturno | #183740 · #254C56 · #F1F7F5 · #80BBBC · #DC875D |
| Jardín de Romero | Invernadero | #263929 · #394F3E · #F6F5E8 · #B4C68E · #C9935A |
| Leche de Lavanda | Lavanda nocturna | #382D4E · #514365 · #F7F2FA · #BBA2D1 · #E19CA8 |
| Carbón y Lino | Carbón | #27292C · #3F4348 · #F8F6F0 · #B3C2CF · #BF9D7A |
| Marea de Jade | Mar en calma | #E8F4ED · #D4E8DF · #112F33 · #3D827B · #C47F4F |

## 8. Arquitectura y funciones

Mantener el modelo de estilo, fuentes y pintura existente. Mapear estas responsabilidades al código antes de añadir tipos. El motor local trabaja sobre datos y genera cambios reversibles. La interfaz opera sobre resultados y avisos.

| Función conceptual | Contrato |
|---|---|
| `collect_color_uses` | Inventario de propiedades editables, sus roles, perfiles, persistencia, ubicación y exclusiones. |
| `detect_document_palette` | Identidad registrada, usos exactos y resumen de muestras. La detección de imagen se delega a `extract_image_palette`. |
| `resolve_color_role` | Resolver vínculo explícito o confirmado. La sugerencia de roles vive en una operación independiente que no cambia el documento. |
| `resolve_text_role` y `resolve_theme_font` | Jerarquía, fuente apta y fallback local por estilo y cobertura. |
| `parse_palette_input` y `validate_theme` | Normalizar HEX, reconocer URL de datos, validar tamaños de catálogo, IDs, roles, variantes y familias. |
| `plan_theme_application` | Revisión, alcance, modo y variante explícita generan un cambio de ámbito. Sus entradas no incluyen el inventario de objetos. |
| `update_linked_swatch` | Editar por ID una muestra en el ámbito elegido. Las propiedades ya vinculadas reflejan el nuevo valor al renderizar. |
| `measure_theme_result` | Contraste, gamut, fuentes, texto desbordado, referencias, objetos omitidos y degradados. Solo genera diagnósticos. |
| `render_theme_preview` y `apply_theme_plan` | Usar el mismo plan para previsualizar y confirmar, con estado transitorio y comando reversible. |

- Guardar ID, versión de tema, variante, tabla efectiva y asignaciones de rol existentes. Mantener los estados previos y nuevos del ámbito en el historial. Las ediciones de catálogo se versionan y un archivo abierto conserva su versión hasta la actualización explícita.
- Reutilizar recursos enlazados o embebidos. Si la edición de una muestra compartida afectaría páginas fuera del alcance, crear un valor local u otro vínculo. En archivos históricos conservar apertura y renderizado previos hasta aplicar.
- Invalidar el plan cuando cambie el documento, alcance, tema o estado de fuentes. Asociar cálculo con revisión, sesión y solicitud para descartar vistas obsoletas. Cancelar sin escribir al disco ni llenar el historial. Confirmar un solo comando de ámbito e invalidar las cachés de render, texto y miniaturas afectadas.
- Un error de estructura o integridad invalida todo el plan. Un objeto no compatible se omite con aviso local. Guardar en `.gaf` según el esquema versionado y probar exportación SVG, PDF y raster en los formatos que ya ofrece Gafira.

## 9. Requerimientos no funcionales

| ID | Requisito verificable |
|---|---|
| RNF-01 | **Determinismo.** Mismo documento, revisión, catálogo, fuentes, modo, alcance y variante producen el mismo plan y orden de avisos. Rehacer usa el plan confirmado. |
| RNF-02 | **Rendimiento.** Medir p50 y p95 de análisis, cálculo y vista previa por separado. Objetivo inicial para calibrar en el equipo de referencia, p95 ≤ 300 ms para una página de 100 objetos con fuentes y recursos calientes. En 20 páginas de 100 objetos, p95 ≤ 3 s para planificar con caché caliente. Mostrar estado y cancelar en trabajos largos. |
| RNF-03 | **Portabilidad.** Aplicación base, catálogo y lectura de archivos disponibles sin conexión. Reusar familias locales y resolución de fuentes de Gafira. |
| RNF-04 | **Fidelidad.** Preservar composición, efectos geométricos, recursos, IDs, máscaras, grupos, capas y contenido editable. Comprobar equivalencia entre vista previa, documento reabierto y exportación dentro de tolerancias publicadas. |
| RNF-05 | **Accesibilidad.** Tarjetas navegables por teclado, muestras con nombres y HEX accesibles, estados con texto además de color, foco visible y avisos navegables. Usar es/en y controles de Gafira. |
| RNF-06 | **Memoria y recuperación.** Limitar tamaño de imagen muestreada, cachés y miniaturas en cola. Referenciar activos originales. Una cancelación o fallo de render, fuente o guardado deja el documento coherente. |
| RNF-07 | **Compatibilidad de entrada.** Validar datos de temas importados y URLs con esquema y host esperados. Extraer solo el segmento de colores de la URL. Rechazar formatos, longitudes y valores inválidos de forma clara. |
| RNF-08 | **Trazabilidad.** Registrar versión del catálogo, origen y pasos de muestras de terceros, procedencia de paletas importadas, licencias y avisos de datos, fuentes y dependencias, versión del extractor y de las reglas de sugerencia. Medir cambios visuales respecto a diseños de referencia. |

## 10. Validaciones y criterios de aceptación

| ID | Escenario | Resultado esperado |
|---|---|---|
| CA-01 | Aplicar un tema completo a una página. | Cambia el tema del ámbito. El estilo renderizado cambia según los roles existentes. Verificar que los datos serializados de cada objeto sean idénticos antes y después, y que deshacer restaure el ámbito anterior. |
| CA-02 | Mismo HEX en fondo, cuerpo y acento. | Cada propiedad usa su rol. Editar una muestra actualiza los usos ya vinculados en el ámbito. Dos propiedades fijas de igual HEX conservan sus valores. |
| CA-03 | Documento histórico con muchos tonos similares. | Se detectan las muestras reales y se ofrecen agrupaciones de presentación. Los grupos visuales no cambian ninguna propiedad. Aplicar respeta los colores protegidos y los roles pendientes de confirmar. |
| CA-04 | Dos páginas con temas distintos, color vinculado globalmente y alcance de una sola página. | Se muestra estado mixto y solo cambia la página elegida. Probar también toda la selección y documento entero. |
| CA-05 | Texto sobre sólido, foto, degradado y fondo transparente. | Verificaciones correctas para cada fondo, reglas de alfa y advertencia cuando el contraste sea estimado o indeterminado. Comprobar casos exactamente en 4,5:1 y 3:1. |
| CA-06 | SVG multicolor, logo con bloqueo, raster y gráfico de datos. | Las ranuras ya vinculadas se renderizan con la tabla elegida. Logo y raster conservan identidad. Las series continúan distinguibles o se emite aviso. |
| CA-07 | Degradado en texto y forma, con paradas de opacidad. | Se conservan geometría, orden y alfa. La edición sigue disponible y la exportación refleja el resultado. |
| CA-08 | H1, subtítulo, párrafo, H3, enlace y énfasis por tramo. | Se aplica la familia apropiada por rol. Se mantienen contenido, estilos relativos y vínculos. |
| CA-09 | Nueva familia con glifos faltantes, caracteres acentuados y texto largo. | Fallback coherente, sin caracteres perdidos. Se informan desbordamientos o sustituciones. Probar PDF y reapertura. |
| CA-10 | Cambiar de variante varias veces en vista previa y luego aplicar una. | Cada vista parte del mismo origen. Variante seleccionada, reproducción y exportación coinciden. Repetición sin cambios no agrega historial. |
| CA-11 | Página vacía, multiselección, cambios durante vista previa y cancelación. | No se crean objetos ficticios. El plan obsoleto queda descartado y el historial conserva su estado. |
| CA-12 | Fotografías grandes, elementos ocultos e imágenes bloqueadas. | La extracción de muestras es acotada y reproducible. Los recursos permanecen íntegros y no intervienen como colores editables. |
| CA-13 | Importar HEX y una URL de paleta válida e inválida. | Validar cantidad y formato, permitir edición de roles y confirmar una sola definición. Un tema importado funciona sin conexión. |
| CA-14 | Reabrir `.gaf` con tema aplicado y sin catálogo original. | Los valores guardados conservan la apariencia. Si falta una fuente, la aplicación avisa y usa el fallback definido. |
| CA-15 | Validar 54 paletas base, 6 variantes y sus perfiles tipográficos. | Verificar nombres e IDs únicos, cinco colores por tabla, perfiles válidos, HEX exactos contrastados con las versiones fijadas y presencia de los avisos MIT en la distribución. El texto sobre fondo, superficie y cada acento debe alcanzar al menos 4,5:1 con las tintas nominales del catálogo. La validación sobre fotos, transparencias y degradados usa las reglas de §5.3. |

Añadir pruebas de arquitectura que confirmen que el inventario, el extractor de fotos y el planificador de temas se pueden ejecutar por separado. El planificador recibe solo alcance, modo y tabla prevalidada. Verificar que el cambio de tema conserva los datos de los objetos y que la salida del inventario se consume únicamente para sugerencias del inspector. Probar ciclo de alias, rol ausente, alcance parcial y un cambio de variante por acción de la persona.

Agregar pruebas unitarias para conversión de color, contraste, composición alfa, normalización de HEX, selección de roles y asignación de fuentes. Cubrir con pruebas de integración alcance, archivo histórico, exportación, undo/redo y recursos protegidos. Comparar fixtures de una presentación editorial, un currículo, un carrusel, un cartel y una invitación con y sin nueva tipografía. Medir textos con contraste bajo, colores semánticos perdidos, discrepancias de exportación y número de correcciones por diseño. Registrar qué roles permanecieron vinculados, explícitos o inferidos.

## 11. Secuencia de implementación

1. Auditar representación de pintura, texto y estilos. Fijar fixtures del editor actual.
2. Construir roles y catálogo local. Implementar aplicación directa en color, variaciones explícitas, vista previa, edición de muestras vinculadas y comando reversible de ámbito.
3. Incorporar paleta detectada, confirmación de roles, validaciones de contraste, degradados y extracción desde foto por corte mediano.
4. Integrar perfiles tipográficos, avisos de ajuste, exportación, persistencia multipágina y verificación de los preajustes.

## 12. Primera entrega (2026-12-02)

### 12.1 Arquitectura, como quedó

La regla de §1.1 se cumple así: **cambiar de tema escribe la tabla de la página y nada de sus elementos**.

| Pieza | Dónde | Qué hace |
|---|---|---|
| Tabla del ámbito | `gafira-doc`, `Page::theme` (`PageTheme`) | Identidad, versión, variante y los colores y familias por rol, ya resueltos: el archivo se abre igual sin el catálogo. |
| Vínculo por propiedad | `ElementBase::theme` (`ThemeLinks`), `Page::ground_link` | `Vinculado(rol, respaldo)`: la pintura (relleno, contorno, letras, letras dentro de una forma, línea) o la familia sigue un rol; `at` es el valor que tenía al vincularse y su valor sin tema. Sin vínculo, la propiedad es fija. |
| Resolución al dibujar | `Page::themed`, `Document::themed` | El lienzo, la exportación y la miniatura leen el documento «como lo muestra su tema». Guardar escribe el documento tal cual. Un vínculo vale mientras la pintura conserve su valor de respaldo: un color puesto a mano se queda. |
| Cambio de tema | `gafira-edit`, `SetPageThemes` | Recibe ids de página y tablas. No lee ni escribe elementos (prueba `s136_10`). |
| Asignar roles | `AssignRoles` | Comando aparte y explícito: vincula elementos; no cambia ningún color (prueba `s136_11`). |
| Ediciones posteriores | `Relinked` | El editor trabaja sobre la página ya resuelta; si una edición escribe de vuelta el color mostrado, la pintura sigue en su rol; si escribe otro color, pasa a ser ajuste manual. Va en el mismo paso de deshacer (prueba `s136_12`). |
| Catálogo y planificador | `gafira-ui/src/design_themes.rs`, `theme_of` | De una tarjeta, variante y modo sale una tabla. Sus entradas no incluyen el inventario de objetos. |
| Sugerencia de roles | `design_themes::suggest` | Operación independiente que lee la página y no la cambia; la persona la confirma con «Asignar roles sugeridos». |
| Diagnóstico | `design_themes::low_contrast` | Contraste WCAG por rol, solo para avisar. |

### 12.2 Lo implementado

| Requisito | Estado |
|---|---|
| RF-01 | Parcial: tema actual, variante y número de elementos vinculados. Sin inventario de muestras con HEX y usos. |
| RF-02 | Hecho: tarjetas con fondo, superficie, texto y acentos; búsqueda por nombre, estilo o familia; filtro claros y oscuros; procedencia y pasos de la fuente al pasar el puntero. |
| RF-03 | Hecho sin vista previa aparte: un clic aplica «Tema completo», «Solo colores» o «Solo tipografía»; deshacer inmediato. |
| RF-04 | Parcial: esta página o todas, con su número. Sin selección de varias páginas. |
| RF-05 | Hecho: «Variaciones» recorre las variantes en su orden; ninguna se elige sola. |
| RF-06, RF-07, RF-14 | No hechos. |
| RF-08 | Parcial: un color puesto a mano queda fijo; fotos, marcos, degradados y elementos sin vínculo no cambian. Sin «Restablecer al tema» en el inspector. |
| RF-09 | Hecho para fondo de página, rellenos sólidos, contornos, líneas y texto. Los degradados quedan fijos. |
| RF-10 | Parcial: título, subtítulo y párrafo cambian de familia y conservan tamaño, negritas y cursivas. La caja de texto no se vuelve a medir. |
| RF-11 | Parcial: cuenta de textos con poco contraste. Sin ir al elemento. |
| RF-12 | Hecho: un comando por aplicación, tabla guardada en `.gaf`, misma resolución al exportar. |
| RF-13 | No hecho: un elemento insertado, pegado o duplicado nace con colores fijos. |

Catálogo (§7): las 54 paletas y las 6 variantes tal como están en las tablas, generadas desde esta spec. Los 120 colores de las composiciones se contrastaron con `open-color` 1.9.1 y `@radix-ui/colors` 3.0.0: coinciden todos. Los avisos MIT de ambos paquetes están en `THIRD_PARTY_NOTICES.md`.

Sugerencia de roles, como quedó: el fondo sólido de la página y la forma que la cubre son `canvas`; una forma de 12 % o más de la página es `surface`; de los demás colores de formas, el que más área cubre es `accent_1` y el siguiente `accent_2`; un texto toma el rol de aquello sobre lo que está (fondo, superficie o acento) y, sobre el fondo, las letras con color de acento siguen ese acento; un texto sobre una foto se queda fijo; el cuerpo es el tamaño con más letras, y los textos mayores son subtítulo (más de 1,15 veces) y título (1,45 veces o más).

### 12.3 Decisiones

- **La entrada está en la barra lateral.** El titular pidió «Temas» junto a Elementos, Texto y Biblioteca, con sus tarjetas en el panel lateral, en dos columnas.
- **Familias del catálogo local.** No se empaquetan fuentes nuevas. Donde §7 nombra una familia que Gafira no trae, entra la más cercana de su biblioteca: Editorial usa DM Serif Display y Open Sans; Natural, Source Serif 4 y DM Sans; Lúdico, Poppins; Contemporáneo, Manrope e Inter; Técnico, League Spartan y Roboto; Retro, Archivo Black y Arimo; Ceremonial, Cormorant Garamond y EB Garamond. Pendiente de que el titular lo confirme o pida empaquetar las originales.
- **Los pesos no cambian.** El tema cambia la familia; cada tramo conserva su negrita y su cursiva.
- **Un vínculo de texto cubre las letras del color de las primeras.** Los tramos de otro color quedan fijos.
- **Todo texto sobre el fondo sigue al tema.** El color de la mayoría de las letras es el texto principal; cualquier otro, aunque coincida con el de una banda o superficie, es texto secundario. Solo las letras de un color de acento siguen a ese acento. Antes un título del color de una banda quedaba sin rol y, con un tema oscuro, oscuro sobre oscuro (pruebas `s136_14`).
- **«Asignar roles» completa lo que falta.** Un elemento con algún vínculo (por ejemplo, solo la familia) recibe los que no tiene; los ya hechos no se tocan (prueba `s136_15`).

### 12.4 Para después

- Inventario de muestras, paleta detectada, mapa de cambios (RF-01, RF-14, §4.1).
- Crear, editar e importar paletas; extraer de una foto por corte mediano (RF-06, §4.2); editar una muestra compartida (RF-07).
- Controles en el inspector: rol de cada propiedad, «Restablecer al tema», asignar rol tipográfico a mano.
- Vista previa antes de aplicar; ir al elemento desde un aviso.
- Volver a medir las cajas de texto al cambiar de familia y avisar de desbordamiento.
- Roles en paradas de degradado, series de gráficos y ranuras de SVG.
- Que lo insertado, pegado o duplicado conserve o reciba sus roles (RF-13).
- «Aplicar tamaños del tema», H3–H5, pie y cita.
- Plantillas de Gafira con roles ya asignados.

### 12.5 Evidencia

- `cargo test -p gafira-doc --lib s136`: resolución por rol, color puesto a mano, guardado y lectura.
- `cargo test -p gafira-edit s136` y `--test prop_commands`: los tres comandos y sus leyes (V14).
- `cargo test -p gafira-ui --lib s136`: catálogo completo (CA-15: 54 + 6, ids y nombres únicos, familias presentes, contraste de 4,5:1 del texto sobre fondo, superficie y cada acento), tema por modo, sugerencia de roles, contraste y flujo del editor (CA-01, CA-02, CA-10).
- Probado en la app sobre una plantilla real: asignar roles, aplicar un tema oscuro y uno claro, deshacer.

### 12.6 La marca como tema (2026-12-02)

El titular pidió aplicar una marca al diseño como tema, desde el panel «Marca».

- **Dónde.** Sección «Tema de la marca» del panel «Marca», bajo el selector de kit. Cada paleta con colores da dos tarjetas, «Claro» y «Oscuro». Con más de una página se elige «Esta página» o «Todas las páginas».
- **Un clic, un paso.** Aplicar asigna los roles que falten y pone la tabla de la marca en una sola transacción; deshacer quita ambos (prueba `s136_18`).
- **De paleta a tabla** (`brand_table`, prueba `s136_16`). El fondo es el color más claro de la paleta (el más oscuro en «Oscuro») si lo es bastante, o un neutro. El texto es el color de la paleta que mejor lee sobre el fondo si alcanza 7:1, o la tinta que lea. Los acentos son los demás colores que se distinguen del fondo, en el orden de la paleta; con uno, vale por los dos; sin ninguno, el texto. La superficie es un color de la paleta cercano al fondo, o el fondo con un 10 % del primer acento.
- **Fuentes** (`brand_theme`, prueba `s136_17`). El primer estilo de texto del kit es el título, el segundo el subtítulo y el último el cuerpo.
- **Identidad.** El tema lleva `id` `brand:<kit>` y variante `<paleta>:light|dark`; «Temas» lo nombra «Tema de marca». La tabla se copia a la página: cambiar luego la marca no cambia el diseño hasta volver a aplicarla.
- La tira de colores del panel «Marca» lleva un borde gris para que una paleta blanca muestre su forma.
- **Las plantillas traen su tema.** Al poner una plantilla sobre una página, la página toma el tema y el fondo vinculado de la primera página de la plantilla, y cada página añadida los suyos; una plantilla sin tema no deja ninguno. Antes solo llegaban los elementos y el fondo, y un diseño guardado con tema se veía con sus colores originales (prueba `s136_19`).
