# 125 — Contorno de personas en fotografías

> **Estado:** in-progress — 2026-11-30 — primera versión en `feat/125-contorno-personas`: detección con RF-DETR Seg Nano en CPU, máscara guardada en el `.gaf`, trazos de «Contorno» con ocho texturas, página «Contorno de personas» en «Editar imagen» con progreso por etapas y selección sobre la foto; falta la prueba del titular en la app y el pincel «Refinar selección» (§9).

## 1. Objetivo

Permitir que una persona seleccione una foto en el lienzo, abra **Editar imagen → Efectos → Contorno de personas** y obtenga un trazo decorativo que siga la silueta visible de una o varias personas. El efecto conserva la fotografía completa, incluido su fondo, y añade el trazo encima como parte de la edición de esa foto. Debe servir para recrear contornos tipo tiza, líneas de color separadas del cuerpo, contornos dobles, puntos, guiones y, cuando se implemente el estilo, bordes irregulares tipo papel rasgado.

La función se ofrece en **Editar imagen** para elementos de fotografía rasterizada. La IA se usa para detectar las personas y producir sus máscaras. El motor de Gafira genera los trazos de forma determinista en Rust. El estilo, el grosor, la separación y el color se pueden cambiar con la misma detección. La inferencia se ejecuta localmente en CPU. La conexión se usa para descargar el modelo cuando corresponda. Las fotografías se procesan en el equipo.

## 2. Referencias visuales y resultado esperado

| Referencia | Qué se observa | Qué debe producir Gafira |
| --- | --- | --- |
| Retrato en el jardín | Un trazo blanco de aspecto calcáreo rodea el cabello, los hombros y el cuerpo. Hay una franja visible de fondo entre la persona y la línea. El trazo tiene grano y pequeñas variaciones de grosor. | Un estilo **Tiza** con separación y grosor independientes. Debe seguir la forma general del cabello y la ropa, redondear irregularidades pequeñas según el estilo y conservar detalles importantes como hombros, brazos y piernas. |
| Retrato con borde rosa y blanco | Un trazo rosa grueso y granulado acompaña el borde de la persona. Un segundo trazo blanco, delgado y más alejado, deja ver el fondo entre ambos en varios tramos. | Un estilo **Doble** con dos trazos que comparten silueta. Cada trazo permite ajustar su propio color, grosor, separación y acabado. El blanco sigue una curva exterior aunque la distancia visual varíe según la forma de la silueta. |
| Collage de parejas | Hay contornos blancos, rugosos y separados del cuerpo alrededor de parejas. Las siluetas se tocan o superponen en algunas escenas. Varias figuras llegan al borde de su foto. | Ofrecer **Individual** y **Grupo**. Individual genera un perímetro por persona seleccionada. Grupo une las máscaras que se tocan y recorre el perímetro resultante. Cada efecto respeta el marco de su foto. Si el collage se compone con varias fotos en Gafira, detectar cada foto por separado. Si llega como una sola imagen plana, ofrecer selección sobre las detecciones obtenidas y evaluar un área de análisis acotada cuando la composición lo requiera. |

Las estrellas, corazones, frases, ondas y otros garabatos de las referencias corresponden a elementos decorativos independientes que pueden colocarse sobre el lienzo. El resultado automático de este efecto es el contorno de las personas seleccionadas.

## 3. Experiencia de usuario

1. Seleccionar la foto y abrir **Editar imagen → Efectos → Contorno de personas**.
2. Pulsar **Detectar personas** o elegir un estilo que requiera una detección inicial. Si el modelo se distribuye por separado y aún no está disponible, mostrar el tamaño real de la descarga, las acciones **Descargar** y **Cancelar**, y el progreso. Al terminar la instalación, continuar con la detección iniciada desde ese panel.
3. Mostrar las regiones detectadas con una superposición temporal. Permitir elegir directamente en la foto o mediante miniaturas. Con una sola persona válida se puede seleccionarla automáticamente. Con varias, permitir elegir una, varias o todas. Las miniaturas también permiten escoger personas cuyas regiones se superponen.
4. Elegir **Individual** o **Grupo** y aplicar un estilo. Los controles principales son **Color**, **Grosor** y **Separación**. Mostrar **Espaciado** para puntos y guiones, **Textura** para estilos de pincel y parámetros por trazo en **Doble**. Evaluar **Suavizado**, **Contornear huecos** y **Unir figuras cercanas** como controles avanzados.
5. Previsualizar los cambios inmediatamente sobre la foto. Ofrecer **Refinar selección** con pinceles **Agregar** y **Quitar** para corregir pelo, ropa, manos, objetos adyacentes y detecciones incompletas. Evaluar un refinamiento asistido por clics más adelante.
6. Aplicar el efecto y permitir reabrirlo, desactivarlo, quitarlo y usar deshacer y rehacer con el sistema del editor. Si no se detectan personas, mostrar el estado y ofrecer reintento. Durante el desarrollo se decidirá entre permitir dibujar una máscara inicial o acotar manualmente el área a analizar como recuperación adicional.

El panel debe distinguir descarga, preparación del modelo, detección, ausencia de personas y error recuperable. Si la operación falla o se cancela, conservar el estado previo del documento. Mientras trabaja, el lienzo y el resto del editor siguen disponibles. Los textos se integran con la localización ES/EN de Gafira.

## 4. Patrones de interacción

| Patrón | Aplicación en Gafira |
| --- | --- |
| Selección de personas por instancia, con miniaturas o directamente sobre la foto. | Elegir una, varias o todas las personas detectadas, y apilar trazos sobre la misma máscara. |
| Ampliar una selección y trazar su perímetro con color, patrón, guiones o una textura de pincel. | Convertir la ampliación en el parámetro **Separación** y aplicar los estilos de trazo sobre el perímetro. |
| Estilos de contorno de un clic en el panel de efectos. | Ofrecer estilos de un clic antes de mostrar los ajustes finos. |

La segmentación y el trazado que se proponen para Gafira se basan en modelos públicos y geometría implementable en Rust.

## 5. Estrategia de IA y candidatos

Para una foto con varias personas, la salida requerida es **segmentación por instancia**. Cada persona debe tener su propia máscara y puntuación, y, si el modelo la entrega, su caja. Una máscara semántica de persona/fondo puede servir para un modo de grupo o retrato simple. Los modelos de *matting* son candidatos para refinar alfa en un retrato cuando el detalle del pelo lo justifique. La elección de cada persona de forma independiente requiere instancias identificables.

| Candidato | Papel en la evaluación | Evidencia y decisiones |
| --- | --- | --- |
| **RF-DETR Seg Nano** | Primera integración propuesta. Exportación ONNX, ejecución en CPU con **ONNX Runtime** mediante el crate **ort** y filtrado de la clase `person`. | Entrada de 312 × 312 y 33,6 millones de parámetros. Roboflow publica 40,3 de AP de máscaras en COCO y 3,4 ms con NVIDIA T4, TensorRT y FP16. Medir latencia y tamaño reales en CPU. Validar el preprocesamiento, el identificador de clase del checkpoint y la reconstrucción de máscaras usando el código oficial como referencia. La licencia Apache 2.0 cubre sus checkpoints públicos de segmentación. [Benchmarks](https://rfdetr.roboflow.com/latest/learn/benchmarks/) · [ONNX](https://rfdetr.roboflow.com/latest/exports/onnx/) · [Pesos y licencia](https://rfdetr.roboflow.com/latest/learn/pretrained/) |
| **OpenVINO `instance-segmentation-person-0007`** | Comparación orientada a CPU y a un paquete más ligero. Probar el artefacto IR mediante el crate **openvino** y medir el runtime junto con el modelo. | Especializado en personas. Entrada BGR de 320 × 544, 7,3 millones de parámetros, salida de máscaras de 224 × 224 por caja y máximo documentado de 10 detecciones. Intel reporta 30,9 de AP de máscara para la clase persona en COCO. La cifra de RF-DETR es agregada entre clases. Verificar licencia, disponibilidad y bytes del artefacto exacto antes de distribuirlo. [Modelo](https://docs.openvino.ai/2023.3/omz_models_model_instance_segmentation_person_0007.html) · [Licencias del Model Zoo](https://docs.openvino.ai/2023.3/model_zoo.html) · [Crate openvino](https://docs.rs/openvino/latest/openvino/) |
| **RTMDet-Ins Tiny** | Tercer candidato si hace falta recuperar detalles de personas pequeñas o mejorar la separación en grupos. | Entrada documentada de 640 × 640 y 35,4 de AP de máscara agregado en COCO. MMDetection documenta la exportación con MMDeploy a ONNX Runtime. Probar los artefactos exportados y verificar si necesitan operadores adicionales, la disponibilidad de estos en cada plataforma y la licencia de los pesos. [MMDetection y despliegue](https://github.com/open-mmlab/mmdetection/tree/main/configs/rtmdet) |
| **MobileSAM** | Refinamiento opcional de una máscara mediante clics de inclusión y exclusión. | Evaluar exportación ONNX del codificador y decodificador, latencia de codificación inicial y de cada clic, y reutilización de la representación de la imagen. Para la primera versión, el pincel de máscara cubre la corrección manual. [MobileSAM](https://github.com/ChaoningZhang/MobileSAM) |
| **MODNet / MediaPipe Selfie Segmentation** | Opciones complementarias para retrato o sujeto/fondo. | Considerar MODNet si se necesita alfa fino. Los candidatos principales siguen siendo los que entregan máscaras por persona para el flujo individual. [MODNet](https://github.com/ZHKKKe/MODNet) · [MediaPipe Image Segmenter](https://developers.google.com/edge/mediapipe/solutions/vision/image_segmenter) |

Empezar con FP32 y una sesión reutilizable por modelo. Medir INT8 si hay una necesidad real de reducir el paquete, la latencia o la memoria. Para cuantización estática, calibrar con fotos representativas y repetir las pruebas de contorno. Exportar el modelo durante la preparación de la distribución. Ejecutarlo desde Rust en equipos de usuario. Mantener el código del efecto independiente del runtime de inferencia para poder comparar motores y sustituir el modelo con cambios acotados. [Bindings ort](https://docs.rs/ort/latest/ort/) · [Hilos de ONNX Runtime](https://onnxruntime.ai/docs/performance/tune-performance/threading.html) · [Cuantización](https://onnxruntime.ai/docs/performance/model-optimizations/quantization.html)

Para Gafira, conservar los avisos de terceros según corresponda y registrar el origen, versión, licencia y hash del artefacto. Apache 2.0 es compatible con GPLv3. Documentar por separado la licencia del runtime, del código y de los pesos que se distribuirán. [Compatibilidad Apache 2.0 y GPLv3](https://www.apache.org/licenses/GPL-compatibility.html)

## 6. Mecanismo de generación del contorno

### 6.1 Detección y coordenadas

- Resolver la orientación EXIF con el mismo criterio del editor y preparar el tamaño, canales, normalización y escala que espera el modelo. Registrar la transformación inversa, incluidos recorte o relleno cuando corresponda.
- Proyectar la máscara probabilística de cada detección a coordenadas de la foto y umbralizarla en el espacio elegido para el efecto. Cuando la salida venga asociada a una caja, reproyectarla al rectángulo correcto de la foto. Probar con fotos verticales, horizontales, reflejadas y de varias resoluciones.
- Limpiar componentes pequeños con un umbral acorde al tamaño de la silueta y suavizar de forma moderada. Conservar brazos, manos y otros componentes visibles aunque estén separados por una oclusión real. Tratar los huecos interiores según el preset o control.
- Evaluar cuál es el área de análisis por defecto. Analizar el original permite reaprovechar las detecciones al cambiar el recorte. Analizar una región acotada puede ayudar cuando una persona ocupa pocos píxeles de la foto o el collage está aplanado. Mantener las máscaras alineadas a la foto en ambos casos.

### 6.2 Separación y grosor

Calcular la **distancia euclidiana** exterior a la máscara con resolución suficiente. Si `d` es la distancia al sujeto, `s` la separación y `g` el grosor, la banda exterior se obtiene donde `s ≤ d ≤ s + g`. Aplicar antialiasing en los límites. Con separación de 12 px y grosor de 6 px, la banda cubre el intervalo de 12 a 18 px. Varios trazos pueden muestrear el mismo campo de distancias. Para limitar memoria, procesar la región de interés más un margen para el trazo de mayor alcance. [Transformada de distancia en imageproc](https://docs.rs/imageproc/latest/imageproc/distance_transform/index.html) · [Algoritmo de distancia euclidiana](https://cs.brown.edu/people/pfelzens/papers/dt-final.pdf)

En **Individual**, calcular un contorno por cada máscara seleccionada. Evaluar el recorte de trazos al cruzar otra persona para que el resultado sea legible en sujetos superpuestos. En **Grupo**, unir primero las máscaras y calcular el perímetro de la unión. Los sujetos separados conservan sus componentes. Evaluar un umbral opcional de unión para grupos cercanos. Al llegar al límite de una foto o del marco, cortar el trazo con el *clip* del elemento y evitar dibujar un segmento de cierre artificial sobre ese borde.

### 6.3 Estilos de renderizado

| Estilo | Implementación propuesta |
| --- | --- |
| **Sólido** | Pintar la banda con color y opacidad. Una separación de cero permite un borde inmediatamente adyacente a la silueta. |
| **Puntos y guiones** | Extraer por *marching squares* la curva a distancia `s + g/2` y recorrerla por longitud de arco. Estampar círculos a intervalo fijo o alternar longitud de trazo y espacio. Ajustar el cierre de la secuencia en curvas cerradas para evitar un salto visible. [Crate contour](https://docs.rs/contour/latest/contour/) |
| **Tiza, carboncillo, pincel seco y otras texturas** | Reutilizar puntas o texturas de pincel del editor si el motor admite estampado por trayectoria. Variar presión, grosor, densidad y opacidad de forma controlada. Guardar una semilla y evaluar la textura en coordenadas estables para que el grano coincida al guardar, reabrir y exportar. |
| **Doble** | Componer dos trazos configurables a partir de la misma máscara. Incluir un preset de rosa grueso con textura y blanco fino separado. |
| **Papel rasgado** | Variar suavemente la separación y el grosor sobre la curva, combinar ondulación amplia y grano fino. Evaluar un antialiasing que conserve el detalle del borde irregular. |

Como alternativa geométrica, se puede extraer un trazado base y generar *offsets* vectoriales con uniones redondeadas, por ejemplo con Clipper2. Evaluar este enfoque si el renderizador actual ya reutiliza trazados para pinceles o si se necesita exportar contornos limpios como vectores. Para la vista previa inicial, la banda por distancia euclidiana también resuelve bordes sólidos y dobles con pocas operaciones. [Clipper2 · tipos de unión](https://docs.rs/clipper2/latest/clipper2/enum.JoinType.html)

### 6.4 Rendimiento, persistencia y exportación

- Ejecutar la inferencia fuera del hilo de UI. Reutilizar resultados de una misma foto y modelo cuando cambien los parámetros de estilo. Descartar resultados tardíos si la foto cambió o se cerró el documento.
- Guardar en el `.gaf` la versión del efecto, referencia a foto, máscaras necesarias, selección, modo, parámetros de trazos, semilla y referencia a la textura cuando el preset la requiera. Decidir durante el desarrollo el formato de compresión y cuándo es necesario conservar una copia de la textura para garantizar portabilidad.
- Una foto que se mueve, escala, gira, refleja o recorta debe arrastrar consigo el efecto. Usar la misma transformación y recorte en lienzo y exportación. Decidir si grosor y separación se miden en píxeles fuente o unidades del documento y documentar el comportamiento al escalar.
- Abrir y exportar un proyecto ya procesado sin necesitar descargar el modelo en el nuevo equipo. La máscara guardada es la entrada del renderizador. Repetir inferencia cuando se solicite redetectar o cuando cambien los píxeles fuente y haga falta regenerar la máscara. La vista previa puede trabajar a resolución reducida y el render final debe reconstruir el trazo a la resolución de salida.

## 7. Distribución del modelo

La decisión se toma con el **tamaño final comprimido del instalador**, el tamaño instalado, el peso del runtime y sus dependencias, el tiempo de primer uso y la calidad medida del modelo. Definir el presupuesto durante el desarrollo con los artefactos por plataforma.

| Modalidad | Cuándo elegirla | Comportamiento esperado |
| --- | --- | --- |
| **Incluido en Gafira** | Si el modelo y sus dependencias son suficientemente ligeros para el canal de distribución y su licencia permite redistribuirlos. | Detectar desde el primer uso, incluso sin conexión. Empaquetar el artefacto y cargarlo cuando se use el efecto. |
| **Descarga en el primer uso** | Si el artefacto incrementa de forma significativa el instalador o si se distribuye un modelo de calidad opcional. | Descargar cuando se solicita detectar y falta el modelo. Mostrar tamaño, estado, progreso, cancelar y reintentar. Guardar localmente la versión verificada para detectar sin conexión en usos posteriores. |

Usar una versión y una URL controladas por el proyecto, con tamaño esperado, licencia y SHA-256 en un manifiesto. Descargar a un archivo temporal, verificarlo y promoverlo a la ubicación definitiva de manera atómica. Compartir una descarga en curso si varios documentos solicitan el mismo modelo. Si el usuario cancela, falla la red, falta espacio o el archivo no coincide con el hash, mantener cualquier versión instalada que siga siendo válida y habilitar un nuevo intento. Cualquier efecto ya guardado debe seguir visible y exportable en esos casos.

## 8. Validación y decisiones pendientes

Preparar fotos limpias equivalentes a las referencias y usar también las tres imágenes adjuntas como comparación visual. Incluir retratos, cuerpo entero, pelo rizado, brazos levantados, bordes de foto, sujetos parcialmente tapados, varias personas juntas, figuras pequeñas y fondos de bajo contraste. Comparar RF-DETR Seg Nano y OpenVINO 0007 en el i7-12700H con inferencia en CPU, y repetir en un equipo de gama baja. Registrar tamaño real por plataforma, uso máximo de RAM, carga inicial, tiempo a primera vista previa, latencia p50/p95 con el modelo cargado y frecuencia de corrección manual. Evaluar nitidez y continuidad del borde mediante revisión visual y **Boundary IoU** sobre un conjunto anotado. [Método Boundary IoU](https://openaccess.thecvf.com/content/CVPR2021/html/Cheng_Boundary_IoU_Improving_Object-Centric_Image_Segmentation_Evaluation_CVPR_2021_paper.html)

| Decisión | Qué la resuelve |
| --- | --- |
| Modelo, runtime y precisión numérica | Comparación local de calidad por persona, latencia, memoria y complejidad de empaquetado. |
| Inclusión o descarga | Peso comprimido real del instalador y sus dependencias, experiencia de primer uso y portabilidad. |
| Área de análisis, resolución y umbrales | Pruebas de retratos, oclusiones, personas pequeñas y collages aplanados. |
| Motor de trazo y textura | Compatibilidad con el renderizador y los pinceles existentes, rendimiento al editar y fidelidad al exportar. |
| Persistencia, unidades y caché | Pruebas de reapertura, transformaciones, deshacer, exportación y proyectos abiertos en otro equipo. |

### Criterios de aceptación de la primera versión

- El efecto se ofrece desde **Editar imagen → Efectos** al seleccionar una foto. Se puede aplicar, desactivar, reabrir y deshacer.
- En una foto con dos detecciones válidas, se puede contornear solo a una persona, a ambas por separado o como grupo.
- Los presets iniciales propuestos son **Sólido, Punteado, Tiza y Doble**. La edición de color, grosor y separación reutiliza la máscara. El estilo Doble puede reproducir la combinación rosa y blanca.
- El fondo original se conserva. Una persona recortada contra el marco no genera una línea artificial en el borde de corte. Mover, girar, reflejar o recortar una foto mantiene alineado el efecto.
- Refinar la selección modifica el trazado visible. El documento reabierto reproduce el contorno y su textura, incluida la exportación sin conexión a partir de la máscara guardada.
- La modalidad de distribución elegida supera sus pruebas de primer uso. Si el modelo se incluye, el primer uso funciona sin conexión. Si se descarga, hay progreso, cancelación, reintento y reutilización local del modelo validado.

La comparación de candidatos es documental. Los benchmarks con Gafira y el hardware objetivo, la selección final del modelo y la modalidad de distribución se resuelven durante el desarrollo.

## 9. Implementación de la primera versión

Decisiones tomadas durante el desarrollo (§8), con la evidencia que las respalda.

| Decisión | Resultado |
| --- | --- |
| Modelo | **RF-DETR Seg Nano** (Apache-2.0), exportación ONNX FP32 de 122,6 MB, fijada por commit y BLAKE3 en `gafira-vision/src/catalog.rs`. Entrada 312 × 312, normalización ImageNet, 100 consultas, 91 clases COCO (persona = 1), máscaras de 78 × 78. Las salidas se reconocen por su tamaño, no por su nombre. |
| Runtime | El motor de Rust puro (`tract`) lo ejecuta: no hace falta instalar ONNX Runtime. Con el runtime de ONNX instalado se cronometran ambos y se usa el más rápido, como en la spec 084. Medido en el equipo de desarrollo: carga 1,1 s, detección ≈ 300 ms por foto (build release, `tract`). |
| Distribución | **Descarga en el primer uso**: el modelo pesa 122,6 MB. El panel pide confirmación con el tamaño real, descarga, verifica y continúa con la detección iniciada. La descarga reutiliza la tienda de modelos de la spec 084 (archivo temporal, BLAKE3, renombrado atómico). |
| Máscara | Un PNG gris del tamaño de la foto completa (lado mayor ≤ 1024 px), anterior a cualquier recorte; cada píxel vale el número de la persona (1–255) o 0. Cada píxel pertenece a la persona con mayor logit positivo. Se descartan detecciones con puntuación < 0,5 y regiones de menos del 0,05 % de la foto. Se guarda como asset del documento: abrir y exportar no necesitan el modelo. |
| Modelo de documento | `FinishStack.people: Option<PeopleOutline>` (aditivo, sin cambio de esquema): máscara, número de personas, elegidas, `together` (Grupo) y uno o dos trazos. Cada trazo es un `OutlineFinish` de la spec 123 (tipo, color, grosor, separación, espaciado, opacidad), una textura opcional y su tamaño. Solo se admite en imágenes (`FinishStack::fits`). |
| Unidades | Grosor, separación y tamaño de textura están en unidades del documento: no cambian al escalar la foto. La silueta y el recorte sí acompañan a la foto (mover, escalar, girar, reflejar, recortar). |
| Trazado | Campo de distancias con signo (Felzenszwalb) y curvas de nivel de la spec 123 sobre una rejilla de ≤ 2048 px por silueta; Individual calcula una silueta por persona, Grupo la unión. Los trazos se recortan al rectángulo de la foto, así que una persona cortada por el borde no recibe una línea artificial. Los trazos lisos son vectores; los texturizados son la textura teñida recortada al trazo (`ClipPath`). |
| Texturas | Ocho texturas del titular (tiza, crayola, lana, algodón, pincel seco, tinta moteada, tiza fina, tiza quebrada) convertidas a grises, sin costuras al repetirse, 512 px, WebP: 808 KB en total frente a 7,6 MB de los originales. Vienen con la app y se siembran en la tienda de contenido como los materiales de la spec 119; el `.gaf` solo guarda su nombre. |
| Estilos | Tiza, Doble (rosa con crayola y blanco fino con tiza fina), Papel rasgado, Hilo de lana, Sólido, Punteado, Guiones y uno por textura. |
| Papel rasgado e hilo | Acabados del trazo (`StrokeLook`) que Gafira dibuja en `gafira-raster/src/people.rs`. Papel rasgado: dos capas, el núcleo gris y la cara blanca, con bordes rasgados por ruido fractal anclado a la foto, grano de papel, fibras sueltas y una sombra suave. Hilo de lana: la foto de un cordón de lana del titular (`assets/textures/stroke_yarn.webp`, tira gris sin costura, 35 KB) se coloca a lo largo de la curva central de la banda: a lo largo sigue la longitud de arco, con un número entero de repeticiones por curva para cerrar sin salto; a lo ancho, la distancia a la silueta. Se tiñe con el color del trazo. Sin esa imagen, un cordón trenzado procedural. Toman el color, el grosor y la separación del trazo. |
| Experiencia | La página dice en cada momento qué ocurre: «Descargando el modelo…», «Detectando personas…», «Preparando el contorno…» con barra, porcentaje y «Cancelar», y «Generando el contorno…» mientras el lienzo dibuja. Las personas se ven coloreadas sobre la foto mientras la página está abierta; un clic en una persona o en su número la incluye o la quita. «Quitar» y deshacer usan el historial del editor. |

### Marcos de papel (petición del titular)

«Elementos → Marcos → Marcos de papel»: ocho marcos de papel rasgado del titular (ovalado, corazón, arco, flor, marfil, kraft, orgánico e irregular), recortados, reducidos a 1000 px y en WebP con transparencia (744 KB en total). Cada uno es un grupo: debajo, un marco (spec 066) recortado con la forma del hueco, trazada desde la transparencia de la imagen y ampliada un poco bajo el papel; encima, la imagen del papel. Al ponerlo en la página, la imagen entra en el almacén y en la tabla de assets del proyecto en el mismo paso de deshacer. Una foto arrastrada sobre el marco entra en el hueco aunque el papel esté encima. Evidencia: `cargo test -p gafira-ui frame` (`a_picture_frame_holds_a_photo_in_each_hole`, `frames_of_marcos_come_in`, `the_hashes_name_the_pictures`) y prueba manual en la app.

### Vintage kawaii y grupos sellados (petición del titular)

«Elementos → Marcos → Vintage kawaii»: 22 páginas de scrapbook y cámaras del titular, cada una con 1 a 5 huecos. Antes de incluirlas se quitaron las marcas registradas (el nombre de un carrete, el logo y el texto del objetivo de una cámara instantánea) y se cambió la paleta de la franja de otra cámara. Están en WebP calidad 90 con alfa sin pérdida, recortadas al dibujo (7,2 MB en total). Cada una es un grupo con un marco por hueco, en orden de lectura, debajo de la imagen; los tintes semitransparentes que quedaban dentro de algunos huecos se borraron.

Los marcos de imagen (papel y vintage) y los collages de «Foto collage» son **grupos sellados** (`GroupNode.sealed`, escrito solo cuando vale `true`, así que los documentos anteriores no cambian): son un solo elemento y «Desagrupar» no los separa. El menú del botón derecho ofrece **«Separar imagen»** en un marco con foto (o en el hueco con foto bajo el puntero, dentro de un grupo): la foto sale como imagen donde se ve, encima de la página y seleccionada, y el marco queda vacío, en un solo paso de deshacer. Una foto soltada desde la biblioteca o desde un archivo sobre un marco de imagen entra en el hueco aunque la imagen del marco esté encima. Evidencia: `cargo test -p gafira-ui` (`a_sealed_group_is_not_ungrouped`, `a_picture_frame_is_sealed_and_its_photo_comes_out`, `a_picture_frame_holds_a_photo_in_each_hole`).

### Evidencia

- Modelo de documento: `cargo test -p gafira-doc --test people` (S125-01 a S125-06) y `cargo test -p gafira-assets` (hashes de las texturas).
- Comandos: la estrategia de `Property::Finish` de `gafira-edit/tests/prop_commands.rs` incluye un contorno de personas; encontró y quedó corregido que `SetProperty` lo aceptaba en una forma.
- Render: `cargo test -p gafira-render people` (S125-07 a S125-11) y `cargo test -p gafira-render-cpu --test people` (recorte al marco por toda la ruta de exportación).
- Detección: `cargo test -p gafira-vision people` (S125-12) y, con el modelo real, `GAFIRA_PEOPLE_MODEL=… GAFIRA_PEOPLE_PHOTOS=… cargo test -p gafira-vision --release --test people_model` (S125-13): 1, 1 y 10 personas en las tres fotos de prueba.
- Papel rasgado e hilo: `cargo test -p gafira-doc --test people` (S125-19, S125-23), `cargo test -p gafira-raster people` (S125-24, hilo desde la foto), `cargo test -p gafira-raster people` (S125-20, S125-21) y `cargo test -p gafira-render people` (S125-22).
- Interfaz: `cargo test -p gafira-ui s125` (S125-14 a S125-17).
- Prueba manual en la app (build release, Linux, entorno aislado): «Tiza» desde «Editar imagen» pidió confirmación con el tamaño real, descargó con barra y porcentaje, detectó y dibujó el contorno; «Doble» detectó y aplicó directamente; un clic sobre la persona en la foto la quitó. Los gates completos pasan: `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (4039 tests) y los pasos de política de `ci.yml`.

### Pendiente

- Prueba del titular en la app (Linux) y en un equipo de gama baja.
- «Refinar selección» con pinceles Agregar y Quitar (§3.5) y refinamiento por clics (MobileSAM).
- Recorte de los trazos de una persona al cruzar a otra en Individual, y recorte a formas de recorte no rectangulares.
- Suavizado, «Contornear huecos» y «Unir figuras cercanas».
- Comparación con OpenVINO 0007 y medición de INT8 (§5).

