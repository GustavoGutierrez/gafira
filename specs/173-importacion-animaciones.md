# 173 — Importación de imágenes y gráficos animados

> **Estado:** in-progress — 2026-12-25 — P0, P1 y P2 implementados y probados en Linux; falta la aceptación del titular y la prueba en macOS y Windows.

## 1. Decisión de producto

Una persona debe poder arrastrar un sticker animado al lienzo, colocarlo dentro de un marco, cambiar su tamaño y guardar el proyecto sin perder el movimiento ni la transparencia. Cada animación ocupa un solo elemento en el panel de capas. El archivo original permanece intacto.

| Entrega | Formatos | Condición de salida |
|---|---|---|
| P0 · Imágenes | GIF, APNG con extensión .png o .apng, WebP animado | Reproducción, pausa, búsqueda, composición y reapertura verificadas |
| P1 · Gráficos escalables | Lottie JSON (.json y .lot), dotLottie (.lottie) | Render local, selección de animación interna y pruebas visuales en los tres sistemas operativos |
| P2 · SVG animado | Perfil declarativo limitado de SVG | Cada propiedad admitida tiene pruebas. El resto produce un aviso antes de insertar |

**Sí vale la pena admitir Lottie** para stickers, iconos, ilustraciones y recursos de paquetes .gafpack. Un original vectorial permite volver a renderizar a la resolución de destino. Las imágenes de mapa de bits incrustadas conservan sus límites de resolución. La prioridad de Lottie sobre SVG animado se debe a la disponibilidad de reproductores y a que permite ofrecer un conjunto útil de animaciones sin implementar un navegador.

Se propone importar y reproducir. Quedan fuera la edición de las capas internas, la creación de fotogramas clave, el audio, la ejecución de código, la conexión con cuentas de servicios externos y los nuevos codificadores de exportación. Los nombres de módulos y límites de recursos son propuestas pendientes de contrastar con el repositorio y los equipos de prueba.

## 2. Formatos y decisiones

La extensión no basta para saber si un archivo se mueve: se decide por su contenido.

| Formato | Decisión para Gafira |
|---|---|
| GIF | Detectar por contenido y número de cuadros. Uno de un solo cuadro es una imagen fija. |
| PNG y APNG | Inspeccionar acTL incluso si termina en .png. |
| WebP | Reproducir la variante animada; la fija sigue la ruta de siempre. |
| SVG | Distinguir SVG estático de SVG con instrucciones temporales. |
| Lottie y dotLottie | Importar archivos locales sin exigir cuenta ni red, con los límites propios del editor de escritorio. |
| Video | Mantener su tratamiento separado del decodificador de imágenes. |
| Descarga | Diferenciar la salida fija de la temporal. |

### Lottie, dotLottie y SVG

- **Lottie** es un formato de animación basado en JSON con especificación abierta 1.0 de Lottie Animation Community. Tiene un tipo registrado, video/lottie+json, y extensión .lot. La compatibilidad de efectos varía entre reproductores. [1, 2]
- **dotLottie** es un contenedor ZIP con manifiesto, una o más animaciones y recursos. La versión 2 usa a/ para los JSON. No confundir .lot con .lottie. [3]
- **SVG animado** utiliza mecanismos como elementos declarativos SVG/SMIL, animaciones CSS o scripts. Lottie no es un estándar de animación SVG. Que un reproductor genere SVG al dibujar un Lottie no vuelve intercambiables ambos archivos. [4]

## 3. Experiencia en el editor

**RF-01 · Entrada.** Reutilizar el selector de imágenes, arrastrar y soltar y la inserción desde la biblioteca. En pegado, preferir los bytes originales si existen. Cuando el portapapeles solo ofrezca píxeles, insertar una imagen fija. Procesar lotes de forma independiente y mostrar el motivo de cada fallo.

**RF-02 · Inserción.** Mostrar una miniatura provisional durante el análisis. Insertar a la escala habitual de Gafira una vez validado el primer cuadro. Añadir a la miniatura un indicador de reproducción y la duración de una vuelta. En la biblioteca, reproducir solo al enfocar o pasar el cursor. Con movimiento reducido, esperar una acción explícita.

**RF-07 · Biblioteca.** Los archivos que se mueven tienen su propia pestaña, «Animaciones», aparte de «Imágenes». Cada miniatura muestra su formato (GIF, APNG, WebP, Lottie, .lottie o SVG) y la duración de una vuelta. El formato se decide por el contenido, no por la extensión.

**RF-03 · Controles.** Al seleccionar un elemento animado, incorporar al panel contextual existente los controles siguientes. Evitar un editor modal adicional.

| Control | Comportamiento |
|---|---|
| Reproducir, pausar y reiniciar | La pausa conserva el instante. Reiniciar vuelve al inicio del recorte. La pausa de vista previa no cambia la exportación. |
| Posición | Barra con tiempo actual y duración. Permitir arrastre y flechas. Avanzar al siguiente cambio real en imágenes de duración variable. |
| Velocidad | De 0,25× a 4×. Valor inicial 1×. Mantener el instante visible al modificarla. |
| Repetición | Original, una vez, número de vueltas completas o infinito. Para Lottie sin política explícita, repetir durante la página. |
| Recorte temporal | Inicio incluido y fin excluido, dentro del ciclo original. Rechazar rangos vacíos. No modificar los bytes. |
| Fijar fotograma | Congelar de forma reversible el instante seleccionado. Ofrecer también crear una copia fija independiente. |
| Animación interna | Solo para contenedores con varias entradas. Mostrar nombres o identificadores, previsualizar y recordar la selección. |

**RF-04 · Composición.** Conservar recorte espacial, proporciones, rotación, opacidad, máscaras, marcos, agrupación y orden de capas. Aplicar la máscara después de componer el cuadro completo. Un efecto destructivo que solo opere sobre imágenes fijas debe ofrecer crear una copia fija o cancelar. Duplicar comparte el recurso y permite tiempos independientes.

**RF-05 · Accesibilidad.** Controles con nombre accesible, foco visible, uso por teclado y estado expresado por icono y texto de ayuda. Permitir pausar todas las animaciones. No capturar la barra espaciadora cuando se edita texto o se desplaza el lienzo. Respetar movimiento reducido sin alterar la salida.

**RF-06 · Errores.** Si hay movimiento incompatible, mostrar «Este archivo contiene una animación que Gafira aún no puede reproducir». Ofrecer importar una vista fija segura cuando sea posible o cancelar. Un archivo corrupto, excesivo o inseguro se rechaza sin crear capas huérfanas. No presentar una imagen inmóvil como animación válida.

## 4. Implementación en Rust

### Detección y composición

Usar como primera opción la crate image con las características gif, png y webp. AnimationDecoder dispone de implementaciones para los tres formatos. Verificar las versiones fijadas en Cargo.lock y el comportamiento de cada una con el corpus antes de elegir adaptadores de menor nivel. [5–8]

| Entrada | Detección y tratamiento |
|---|---|
| GIF | Validar GIF87a o GIF89a y recorrer bloques con un lector acotado. Respetar paletas locales, píxel transparente, coordenadas, demoras en centésimas y eliminación conservar, fondo o anterior. Sin extensión de repetición, una reproducción. En la extensión Netscape, cero indica infinito y n positivo indica repeticiones adicionales. Conservar la distinción aunque el lector de alto nivel la pierda. |
| APNG | Usar PngDecoder::is_apng() y apng(). Validar acTL, fcTL y fdAT. Si el primer fcTL va detrás de IDAT, la portada se excluye de la secuencia. Respetar SOURCE, OVER, NONE, BACKGROUND y PREVIOUS. Denominador de retardo cero equivale a 100. num_plays positivo cuenta reproducciones totales y cero es infinito. |
| WebP | Verificar RIFF/WEBP, indicador de animación VP8X y bloques ANIM y ANMF. Respetar subrectángulos, tiempos en ms, mezcla, descarte y fondo. Validar variantes con y sin pérdida. Cero vueltas indica infinito. |
| Lottie | Analizar JSON acotado, comprobar w y h positivos, fr finito y positivo, op mayor que ip y layers válido. Duración en segundos igual a (op − ip) / fr. Rechazar JSON ajeno. |
| dotLottie | Comprobar ZIP, manifest.json, versión, IDs y entradas referenciadas. Resolver v1 y v2 con adaptadores específicos. En v2 usar initial.animation si es válido o la primera animación disponible. No activar máquinas de estados. |
| SVG | Analizar XML con espacios de nombres antes de simplificarlo. Detectar animate, set, animateTransform, animateMotion, estilos con animation y @keyframes. No ejecutar scripts ni eventos. |

Si el decodificador entrega cuadros completos ya compuestos, consumirlos directamente. Si entrega parches, guardar la zona previa cuando corresponda, mezclar, emitir la imagen visible y aplicar el descarte antes del cuadro siguiente. Reiniciar el lienzo al comenzar cada vuelta. Un GIF de un solo cuadro sigue la ruta estática. Un PNG con portada separada usa como inicio el primer cuadro real.

### Interfaz y tiempo

Separar el recurso inmutable de la instancia editable y del estado transitorio del reproductor. El siguiente contrato ilustrativo permite compartir el mismo muestreo entre lienzo y exportación.

```rust
enum Plays { Infinite, Total(std::num::NonZeroU32) }

struct AnimationInfo {
    size: [u32; 2],
    cycle_us: u64,
    plays: Plays,
    scalable: bool,
}

trait AnimationSource {
    fn info(&self) -> &AnimationInfo;
    fn render_at(&mut self, time_us: u64, target: [u32; 2])
        -> Result<image::RgbaImage, AnimationError>;
}
```

1. Usar el reloj de página, o uno monotónico de vista previa cuando no haya línea de tiempo. Antes del inicio de la instancia, ocultarla. No acumular desplazamiento sumando un valor fijo por repintado.
2. Calcular el tiempo transcurrido desde el inicio y multiplicarlo por la velocidad. Con velocidad racional usar aritmética comprobada de precisión ampliada. Para un segmento de longitud D, el instante de origen es inicio del recorte + tiempo escalado módulo D.
3. Antes del módulo, si se agotaron N vueltas, mantener el último instante válido del segmento hasta el final de la página. Nunca volver por error al primer cuadro en ese límite.
4. Para imágenes, indexar los finales acumulados y buscar el primero estrictamente mayor que el tiempo local. Redondear tiempos acumulados, conservando las fracciones originales. Política propuesta para demoras nulas de imágenes, 10 ms por cuadro. Mantener todo retardo positivo representable.
5. Para Lottie, muestrear ip + segundos locales × fr sin alcanzar op. Para SVG evaluar el tiempo declarativo. Al cambiar zoom o resolución, volver a dibujar el vector. Usar la resolución final en exportación.
6. Si un cuadro llega tarde, avanzar al instante actual en la vista previa. Reconstruir los parches necesarios. En exportación, esperar el resultado exacto. Ignorar respuestas de tareas anteriores al último cambio de posición o recurso.

### Reproductores vectoriales

**P1.** Probar primero dotlottie-rs con render por software, adaptado a un búfer RGBA. Su interfaz es Rust y compila ThorVG nativo. La documentación consultada indica Rust 1.89 o superior, clang y libclang, y expresiones habilitadas por defecto. Desactivar las características predeterminadas y habilitar solo las imprescindibles para la versión fijada. Verificar la compilación y el empaquetado en Windows, Linux y macOS. Comparar con Velato y Vello si se prioriza una ruta Rust sin ThorVG. Velato documenta funciones pendientes. [9, 10]

Perfil inicial de Lottie para garantizar formas 2D, rellenos, trazos, transformaciones, opacidad, interpolación y precomposiciones acotadas. Probar máscaras, degradados, texto y recursos embebidos por separado antes de anunciarlos. Detectar funciones incompatibles antes de renderizar. Excluir expresiones, 3D, audio y acciones externas. No cargar contenido remoto.

**P2.** resvg procesa SVG estático. Extraer las pistas antes de pasar el documento al motor estático. Admitir inicialmente animateTransform con translate, scale y rotate, animate para opacity y set para visibility. Limitar a un valor por propiedad en cada instante, begin y dur numéricos con unidades s o ms, interpolación lineal, repetición entera o indefinida y fill remove o freeze. Aplicar los cambios al árbol evaluado sin volver a analizar XML en cada cuadro. Si la simplificación borra un grupo animado, preservar su transformación en el árbol propio. CSS animado, eventos, rutas de movimiento y sincronización entre elementos quedan fuera de este perfil. [4, 11]

## 5. Rendimiento, seguridad y persistencia

- Decodificar fuera del hilo de egui. Mantener el reproductor en su trabajador si el motor no permite moverlo entre hilos. Reutilizar texturas, actualizar solo al cambiar la imagen y solicitar el siguiente repintado con request_repaint_after. Detener el trabajo de elementos ocultos y sincronizarlos al reaparecer.
- Una imagen RGBA8 de 1920 × 1080 ocupa unos 7,9 MiB. Guardar 300 cuadros completos consumiría unos 2,32 GiB. Usar decodificación progresiva, caché LRU global y puntos de recuperación con estado posterior al descarte. Si el códec no permite reanudar, reiniciar desde el origen. Evitar collect_frames() sin presupuesto.
- Presupuestos iniciales configurables para pruebas de escritorio, 256 MiB de caché CPU y 128 MiB de texturas animadas. Contabilizar aparte buffers temporales y memoria del motor. Reducir la resolución de vista previa antes de descartar recursos activos. Validar dimensiones y multiplicaciones antes de reservar memoria.
- Propuesta de admisión inicial por archivo, 64 MiB comprimidos, 16 megapíxeles de superficie, 5000 cuadros de imagen y 256 MiB descomprimidos por paquete. Acotar profundidad, entradas, referencias cíclicas y tiempo de trabajo. Recalibrar con mediciones. Aplicar límites a bytes realmente leídos, incluso dentro de .gafpack.
- Sin DTD, entidades externas, rutas absolutas, enlaces simbólicos, recorridos de directorios ni acceso a red. Validar cada recurso interno. No enviar al motor contenido activo. Rechazar estructuras ambiguas o dependencias externas obligatorias.
- Normalizar los canales y el alfa al entrar al compositor. Convertir entre alfa recto y premultiplicado solo cuando corresponda. Verificar bordes sobre blanco, negro y color saturado.
- Guardar en .gaf los bytes originales deduplicados y las propiedades por instancia. Usar el sistema de recursos y migraciones existente. Conservar el identificador interno, posición en página, recorte, velocidad, vueltas, instante fijo opcional y miniatura. No serializar cachés ni el reloj de previsualización. Al reabrir sin motor compatible, mostrar la miniatura con aviso y preservar el original.
- Tratar inserción, sustitución, recorte, cambio de velocidad y congelación como acciones reversibles. Deshacer una importación pendiente debe cancelar su tarea. Un gesto continuo produce una sola entrada de historial.

## 6. Salida y criterios de aceptación

En una salida fija, usar el instante fijado por el usuario o el instante visible al abrir la exportación. Mostrar la vista previa y permitir elegir el inicio. Para procesos sin interfaz usar el inicio del segmento si no existe instante guardado. En una salida temporal disponible, evaluar toda la página con un reloj común y una duración finita. Si la página carece de duración, proponer la vuelta más larga ajustada por velocidad y permitir cambiarla. No anunciar nuevos formatos de salida hasta contar con sus codificadores y pruebas.

### Pruebas incluidas en Gafira_Animaciones_QA.zip

Descomprimir e importar los archivos de animaciones/ individualmente. Comparar sobre fondo claro y oscuro. Los PNG de referencias/ son imágenes fijas, no deben reproducirse.

| Archivo | Resultado esperado |
|---|---|
| orbita.gif, orbita.png y orbita.webp | 320 × 320, fondo transparente, 48 cuadros, 2000 ms por vuelta, repetición infinita. El PNG es un APNG. GIF admite contornos con transparencia binaria. |
| orbita.json | Lottie de 24 fps, entrada 0 y salida exclusiva 48. Una vuelta horaria en 2 s. |
| sistema.lottie | dotLottie v2. Inicia en orbita. Al seleccionar inversa, el satélite pasa por la izquierda a los 500 ms. Guardar y reabrir conserva la selección. |
| orbita.svg | SVG con animateTransform de rotación continua alrededor de (160,160). Debe dar una vuelta horaria en 2 s. Antes de P2 debe avisar. |
| pausas.apng | 320 × 128. El indicador cambia de centro horizontal en 0, 100, 300 y 600 ms a x = 48, 123, 198 y 273. A 1000 ms vuelve al inicio. Desde 2000 ms permanece a la derecha. |
| restaurar.png | APNG de 192 × 64. Ignorar portada amarilla al reproducir. De 0 a 499 ms solo verde a la izquierda. De 500 a 999 ms añadir rojo al centro. De 1000 a 1499 ms desaparece el rojo y aparece azul a la derecha, con centro transparente. Reiniciar a los 1500 ms. |
| controles/estatica.png y estatica.webp | Imágenes fijas sin controles temporales. |
| controles/datos.json e incompleto.webp | JSON ajeno a Lottie y WebP truncado deliberadamente. Rechazar por separado, sin bloqueo. |

Para la órbita horaria comprobar arriba, derecha, abajo e izquierda a los 0, 500, 1000 y 1500 ms. Las referencias t0000, t0500, t1000 y t1500 siguen ese orden. Comparar el centro del satélite con tolerancia de 3 px. Permitir diferencias de suavizado, paleta y alfa en los contornos. A 2× debe completar una vuelta por segundo.

Validación del paquete durante su creación. Se decodificaron los rásteres con Pillow, se renderizó Lottie con rlottie y se comprobaron el manifiesto, los dos JSON internos y la estructura XML del SVG. Quedan pendientes la reproducción visual del SVG, la carga en el reproductor dotLottie elegido y las pruebas dentro de Gafira.

### Pruebas de integración adicionales

- **CA-01.** Insertar tres formatos juntos, pausar a 500 ms y desplazar el reloj hacia atrás. El satélite coincide entre ellos. Tras diez vueltas no hay deriva observable.
- **CA-02.** Recortar de 500 a 1500 ms y elegir 2×. Cada vuelta dura 500 ms y comienza a la derecha. Deshacer y rehacer restaura los mismos valores.
- **CA-03.** Duplicar, congelar una copia, enmascarar la otra y guardar. Mover los archivos originales y reabrir sin red. Se conservan movimiento, máscara, selección y copia fija.
- **CA-04.** Exportar una imagen fija a 1000 ms. La posición coincide con el lienzo. Si existe salida temporal, repetir dos veces con el mismo reloj y comparar los cuadros decodificados.
- **CA-05.** Importar un lote mixto, cancelar una carga y cerrar el documento mientras se decodifica. Ninguna respuesta tardía recrea elementos. Verificar que caché y texturas vuelven al presupuesto.
- **CA-06.** Ampliar la batería antes de liberar con GIF finito y sin extensión de bucle, APNG OVER, WebP con pérdida, dotLottie v1, SVG CSS fuera de perfil y archivos que sobrepasen los límites. Estas variantes no se incluyen en el ZIP.
- **CA-07.** Medir en compilación release el tiempo hasta el primer cuadro, memoria máxima y latencia del lienzo con diez instancias de 320 × 320 durante 60 s. Meta inicial de 30 fps con percentil 95 de tiempo de cuadro inferior a 33,4 ms. Registrar hardware, versión de motor y sistema operativo. Es una meta pendiente de medición.

## 7. Evidencia

Pruebas automáticas (`cargo test -p gafira-io-motion -p gafira-doc -p gafira-ui`), con los archivos del paquete de pruebas en `crates/gafira-io-motion/tests/files`:

- `gafira-io-motion/tests/formats.rs`: la órbita coincide en los seis formatos (CA-01), pausas y limpieza de APNG, selección de animación interna, archivos rotos o cortados, variantes de CA-06 y formato por contenido (RF-07).
- `gafira-doc/tests/motion.rs`: velocidad, recorte y vueltas (CA-02).
- `motion_tool.rs`, `motions.rs`, `present_motion.rs` y `library.rs`: lote mixto con dos rechazos, deshacer que cancela una importación, congelar y volver, copia fija para herramientas de píxeles, exportar el instante visible (CA-04), relojes juntos, pestaña propia.

Revisado en pantalla, compilación release en Linux: los ocho archivos de `animaciones/` a la vez en el lienzo y en la presentación; GIF en un marco circular; velocidad, recorte, congelar y copia fija; guardar, cerrar y reabrir; «Pausar animaciones» sin un solo píxel distinto en medio segundo; diálogos en español e inglés.

CA-07, parcial: `s173_ca07_ten_at_once` mide en release, en un solo hilo de un Intel Core i7-12700H con Linux, lo que tardan los cuadros de diez instancias de 320 × 320. Percentil 95: GIF 8,0 ms, APNG 1,8 ms, WebP 9,7 ms, Lottie 7,8 ms y SVG 8,5 ms, con el primer cuadro en 2,4 ms o menos. Memoria máxima del proceso con once animaciones en el lienzo y la biblioteca abierta, con dibujo por software: 605 MB. No se midieron los 60 s de lienzo con la tarjeta gráfica real.

### Diferencias con lo propuesto

- Lottie se evalúa con código propio en Rust: dotlottie-rs exige compilar C++ y rompe la regla de no depender de herramientas externas. No admite texto, efectos, expresiones ni 3D; esos archivos se rechazan con su motivo.
- Durante una transición entre páginas se ve la vista fija; la animación empieza al terminar. Una página donde algo se mezcla con una animación que tiene debajo, o con más de 24 animaciones, se presenta fija.
- La vista previa de impresión, la creación en lote y las miniaturas de página usan la vista fija.
- Al pegar, una animación se conserva si el portapapeles trae el archivo; con solo píxeles entra una imagen fija.
- Gafira Clip no se amplió. macOS y Windows no se han probado.

## 8. Fuentes primarias

1. [Lottie Animation Community · Especificación 1.0](https://lottie.github.io/news/announcing-lottie-specification-1.0/)
2. [Lottie Animation Community · Registro de tipo y extensión](https://lottie.github.io/news/announcing-lac-iana-mime-type/)
3. [dotLottie · Versiones y especificación del contenedor](https://dotlottie.io/spec/)
4. [W3C · Mecanismos de animación SVG](https://www.w3.org/TR/SVG2/animate.html)
5. [Rust image · AnimationDecoder](https://docs.rs/image/latest/image/trait.AnimationDecoder.html)
6. [Rust image · PngDecoder](https://docs.rs/image/latest/image/codecs/png/struct.PngDecoder.html)
7. [W3C · PNG tercera edición y APNG](https://www.w3.org/TR/png-3/)
8. [Google · Contenedor WebP](https://developers.google.com/speed/webp/docs/riff_container)
9. [dotlottie-rs · Documentación de la crate](https://docs.rs/dotlottie-rs/)
10. [Linebender · Velato y características pendientes](https://github.com/linebender/velato)
11. [Linebender · Alcance de resvg](https://github.com/linebender/resvg)
12. [Rust image · Tratamiento de repeticiones GIF](https://docs.rs/image/latest/src/image/codecs/gif.rs.html)
