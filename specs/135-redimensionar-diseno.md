# 135 — Redimensionar diseños y páginas

> **Estado:** in-progress — 2026-12-02 — auditoría hecha y primera entrega implementada (§11): modos «Adaptar», «Escalar» y «Solo página», anclaje, vista previa con avisos, «Ajustar la página a la selección» y escalado de tablas, marcos y acabados; pruebas `s135_*` en verde. Falta la prueba del titular en la app y lo que §11.4 deja para después.

**Alcance** · Editor de escritorio en Rust y egui, documentos editables de Gafira y formatos de exportación compatibles. Amplía la spec 108 (cerrada), que queda como estaba.

## 1. Objetivo

Mejorar el comando **Redimensionar** para que una persona pueda adaptar una página, una selección de páginas o un diseño entero a otras dimensiones y orientaciones. La adaptación debe mantener el contenido editable, respetar la intención de la composición y dejar visibles los problemas que requieran intervención. Un cambio de proporción puede exigir mover y volver a dimensionar bloques, recomponer texto o ajustar el encuadre de una foto. Cada decisión se aplica por página y se puede revisar antes de confirmar.

La auditoría de la implementación actual es el primer paso de desarrollo. Esta especificación define el comportamiento objetivo. Las capacidades de la versión instalada, el modelo multipágina, las firmas del código y los límites vigentes se deben comprobar en el repositorio. Las referencias a nombres de funciones en este documento describen responsabilidades.

## 2. Auditoría del flujo existente

Registrar para cada fila la ruta de código, tipo o comando responsable, comportamiento observado, caso reproducible y cambio requerido. Ejecutar la matriz de §9 sobre la versión actual para contar con un resultado de referencia.

| Área | Revisar en Gafira |
|---|---|
| Entrada y estado | Menús, inspector de página, miniaturas, atajos, alcance real de la selección y componentes reutilizables de medidas, proporción y avisos. |
| Modelo de documento | Origen del ancho y alto, unidades, conversión a píxeles, DPI, límites de dimensión y de área, tamaños por página, fondos, márgenes, guías, sangrado y datos de impresión. |
| Geometría | Transformaciones padre/hijo, origen y pivote, selección rotada, escalas reflejadas, límites de dibujo, límites de efectos y comportamiento de objetos fuera de página. |
| Texto y objetos | Composición y medición tipográfica, estilos por tramo, recursos faltantes, formas deformables, geometría vectorial, grupos, bloqueos, jerarquía y orden de capas. |
| Recursos y efectos | Activos enlazados o embebidos, recortes y máscaras, degradados, efectos, video o animaciones cuando existan, objetos 3D y representaciones de tipos importados. |
| Transacciones | Comando actual, historial, estado de edición, autosave, guardar como, duplicación, regeneración de miniaturas y conservación de página activa y selección. |
| Exportación | Contrato por formato para tamaño por página, páginas mixtas, DPI, sangrado, transparencia y recursos faltantes. |
| Rendimiento | Línea base de vista previa, confirmación, renderizado y memoria. Localizar mediciones repetidas, copias de activos y reconstrucciones innecesarias. |

Integrar la mejora en la entrada **Redimensionar** que ya use Gafira. Reutilizar controles, estilos, flujos, traducciones, miniaturas, edición de recorte, historial y renderizador. Resolver la ubicación de cualquier control nuevo donde ya se editan las páginas o el documento. Mantener el flujo de ventanas y documentos existente. Usar Rust para la geometría, validación y planificación, y egui para la interacción.

## 3. Requerimientos funcionales

| ID | Requerimiento | Resultado verificable |
|---|---|---|
| RF-01 | Elegir el alcance a partir de la página actual, las páginas seleccionadas o todas. | Se indican el alcance y el número de páginas. La entrada desde el menú de página toma la página actual. La selección múltiple conserva el orden documental. Al aplicar, solo se escriben cambios de las páginas elegidas. |
| RF-02 | Elegir un tamaño predefinido o ingresar ancho, alto y unidad. | Reusar los preajustes y unidades vigentes. Mostrar dimensiones de origen y destino, bloqueo de proporción y acción para intercambiar ancho y alto. Introducir valores con el separador decimal del idioma. |
| RF-03 | Elegir cómo ajustar el contenido. | Ofrecer **Solo página**, **Escalar contenido** y **Adaptar composición**, con el comportamiento de §4. Recordar el último modo por sesión si coincide con las convenciones del editor. La acción iniciada desde una ruta existente conserva su comportamiento por defecto hasta decidir explícitamente su migración con la auditoría. |
| RF-04 | Elegir el anclaje cuando la operación lo utilice. | Usar las nueve posiciones habituales de una cuadrícula 3 × 3, con centro como valor inicial para una entrada nueva. Reusar el selector del editor si existe. Un cambio de anclaje actualiza la vista previa. |
| RF-05 | Previsualizar una o varias páginas. | Reusar lienzo y miniaturas. Poder inspeccionar cada página afectada y comparar origen y destino. Mostrar tamaño, estado de cálculo y avisos accionables por página. Las páginas sin problemas se reconocen de un vistazo. |
| RF-06 | Aplicar al documento o crear una copia editable. | Aplicar usa un único comando para el alcance completo. Copiar usa el flujo de duplicación o **Guardar como** existente, deriva un archivo independiente y conserva las otras páginas de la copia. Mantener recursos y referencias válidas. |
| RF-07 | Generar varios tamaños cuando el flujo de copias lo permita. | Crear una copia editable independiente por tamaño a partir de la misma revisión de origen. Mostrar tamaños repetidos, nombres propuestos y resultados. Los fallos de una copia se reportan por separado y se puede reintentar esa salida. |
| RF-08 | Ajustar una página al contenido seleccionado. | Desde la selección, calcular la unión de límites renderizados según §5, aceptar relleno opcional con valor inicial cero y convertir al nuevo origen. Una selección vacía o sin límites utilizables inhabilita la acción. |
| RF-09 | Restaurar y cancelar. | Cancelar descarta la vista previa. Deshacer repone dimensiones, origen, propiedades transformadas y selección cuando corresponda. Rehacer aplica el plan confirmado, con el mismo resultado aunque existan nuevas sugerencias de composición. |
| RF-10 | Tratar tamaños por página de acuerdo con el modelo real. | Si el modelo soporta tamaño individual, admitir páginas de tamaños distintos y calcular cada transformación desde su propio origen. Si usa tamaño global, completar el soporte por página en modelo, formato y exportación para habilitar ese alcance dentro del mismo documento. Mientras tanto, explicar la limitación y habilitar el alcance global y las copias que el modelo soporte. |
| RF-11 | Comunicar resultados y permitir corregirlos. | Seleccionar la página y el objeto desde un aviso cuando sea posible. Usar una acción existente para revisar encuadre, texto o posición. Un ajuste manual dentro de la vista previa, si el editor ya lo admite, pasa por las mismas validaciones antes de aplicar. |
| RF-12 | Exportar con las medidas resultantes. | Los formatos compatibles respetan la geometría de cada página y sus atributos de exportación. Para una salida que requiera tamaño homogéneo, identificar las páginas incompatibles y ofrecer la selección de páginas o la exportación por tamaño conforme al flujo actual. |

**Flujo habitual.** Abrir Redimensionar, elegir alcance y tamaño, escoger cómo tratar el contenido, revisar la vista previa y aplicar o guardar una copia. Agrupar el anclaje y cualquier ajuste fino en la sección avanzada existente o equivalente. Mantener visibles el nombre del modo, el tamaño de destino y la acción principal. En caso de error de una página al aplicar al archivo actual, conservar el documento completo y mostrar dónde falló.

### 3.1 Formatos, unidades y orientación

- Usar el catálogo local de Gafira con categorías de pantalla, redes y papel donde existan. Incorporar los faltantes a ese catálogo. Incluir cuadrado, proporción vertical 9:16, horizontal 16:9 y papel A4 y Carta en el conjunto mínimo a verificar.
- El bloqueo parte de la última proporción válida de las medidas mostradas. Editar un eje recalcula el otro con la precisión interna del documento. Cambiar la unidad convierte el valor. Intercambiar ancho y alto invierte la proporción bloqueada y vuelve a validar.
- Para páginas de tamaños mixtos, el campo de destino es explícito y cada página se evalúa desde su tamaño propio. Mostrar «Varios tamaños» en el resumen del origen cuando corresponda.
- Aplicar los límites de documento y backend vigentes. Diferenciar el tamaño lógico de la página, el tamaño físico de impresión, el DPI y la resolución de salida. Verificar la conversión y el tamaño rasterizado consultando el backend de exportación cuando se elija una salida.

## 4. Contrato de los modos

| Modo | Semántica |
|---|---|
| **Solo página** | Cambia las dimensiones y desplaza el origen según el anclaje elegido. Las capas conservan el tamaño y sus relaciones. El contenido que exceda el nuevo borde queda disponible para editar y se comporta según el recorte normal de página. El fondo de página se ajusta como propiedad de la nueva página. |
| **Escalar contenido** | Aplica escala uniforme al contenido libre y lo coloca según el anclaje. Si cambia la proporción, usa el factor que permite encajar la extensión de la página de origen. El fondo tiene una política propia y los bloqueos prevalecen. Se informa si el original ya tenía contenido fuera de página. |
| **Adaptar composición** | Con proporciones equivalentes, usa la transformación uniforme y aplica las reglas de fondo y bloqueos. Con proporciones distintas, recalcula posición y tamaños permitidos de los bloques, recompone texto cuando cambia el ancho y adapta marcos o fondos con sus reglas de encuadre. |
| **Ajustar página a la selección** | Calcula un nuevo lienzo alrededor de la selección. Aplica una traslación común a todas las capas según el nuevo origen y conserva sus relaciones mutuas. Los objetos ajenos a la selección permanecen disponibles, aunque parte de ellos puede quedar fuera de la nueva página. |

### 4.1 Política por tipo de contenido

| Tipo | Regla de adaptación y conservación |
|---|---|
| Fondo sólido o transparente | Actualizar su extensión para cubrir la página. Respetar color, opacidad y transparencia. Mantener la diferencia entre un fondo de página y un rectángulo de usuario a página completa. |
| Foto, video o patrón de fondo | Si el fondo tiene comportamiento de cobertura, ajustar al área de destino con escala proporcional y el punto focal o encuadre existente. Respetar repetición y unidades de los patrones. Mantener temporalidad y referencias del video. |
| Foto, ilustración, logo, sticker | Conservar proporción, orientación, transparencia y fuente de datos. Para una foto libre, escalar el objeto y preservar su recorte previo. Un logo junto a un texto puede moverse como bloque cuando exista evidencia de asociación. |
| Marco, collage, foto o video en máscara | Resolver primero el contenedor y su forma. Aplicar después el encuadre del medio en el espacio local de la máscara. Conservar celdas, asignación de activos, foco y ajuste manual en lo posible. Si se pierde parte del motivo, avisar y dar acceso al editor de recorte. |
| Texto | Conservar contenido, saltos manuales, estilos por tramo, fuentes, alineación interna, sentido de escritura y metadatos. Usar el motor tipográfico del editor para calcular saltos automáticos, altura real y efectos. Ajustar primero la caja y luego la tipografía dentro de límites definidos por el formato. Escalar tamaños, interlineado y otros valores según sus unidades en modo uniforme. Mantener editabilidad. |
| Formas y vectores | Mantener nodos, tiradores, regla de relleno, huecos, trazo, guiones y terminaciones. Aplicar transformaciones existentes. Solo las formas con contrato explícito de deformación pueden cambiar de ancho y alto independientemente en **Adaptar composición**. Respetar los contratos de trazo escalable o fijo ya implementados. |
| Líneas y conectores | Transformar extremos y resolver después las referencias a objetos unidos, cuando existan. Conservar flechas, dirección, guiones y relaciones de conexión. |
| Grupos, capas y orden de pintado | Mover los grupos explícitos como unidades salvo que el modelo permita reglas internas independientes. Preservar parentesco, agrupación, IDs en el documento actual y orden de pintado. Los grupos inferidos son temporales. Respetar solapes deliberados, como texto sobre una etiqueta. |
| Objetos bloqueados u ocultos | En **Escalar contenido** y **Adaptar composición**, un objeto bloqueado conserva su tamaño y sus coordenadas de documento. Si un ancestro se transforma, respetar el bloqueo con las reglas de §5. En **Solo página** y **Ajustar página a la selección**, la traslación común es un cambio de origen. Las capas ocultas conservan su estado, se transforman de forma coherente y quedan fuera de la detección de colisiones visibles. |
| Degradados y efectos | Respetar si sus parámetros se expresan en espacio local, relativo al objeto o referido a la página. Transformar cada valor una sola vez. Reutilizar las reglas de muestreo y límites visuales vigentes para sombras, desenfoques y degradados. |
| Tablas, gráficos y componentes estructurados | Conservar datos, celdas, etiquetas y vínculos. Usar el método nativo de ajuste si existe. En el resto de casos aplicar una transformación conservadora del bloque y reportar texto, leyendas o celdas ilegibles. |
| QR y elementos de precisión | Mantener la proporción y su zona de silencio, y comprobar legibilidad al tamaño de salida. Aplicar límites por tipo cuando el editor ya tenga un validador. |
| Objetos 3D, animaciones, contenido importado y tipos especiales | Aplicar el cambio al contenedor de página que el objeto exponga. Mantener cámara, pose, recursos, tiempos y datos propios. Al encontrar un tipo sin ajuste especializado, conservar su representación y usar una transformación soportada o dejarlo fijo con aviso. |
| Guías, márgenes y sangrado | Preservar unidades y contrato de cada atributo. Guías relativas conservan su porcentaje. Guías absolutas siguen su referencia de origen y las atadas a un borde mantienen su margen. Para guías legadas usar la semántica actual del editor. El sangrado en medidas físicas conserva su medida y se recalcula el área de salida. |

## 5. Algoritmos de redimensionamiento

### 5.1 Geometría base

Trabajar en unidades del documento, con precisión de cálculo suficiente para cadenas de transformaciones. Zoom, DPI de pantalla y escala de egui se usan al presentar. Resolver unidades, matrices y tolerancias con las utilidades existentes. Conservar valores subpíxel en el modelo cuando los admita.

Para página de origen (W₀, H₀), destino (W₁, H₁) y anclaje (aₓ, aᵧ) con valores 0, 0,5 o 1 por eje:

- **Solo página:** s = 1.
- **Escalar contenido** y base de **Adaptar composición:** s = min(W₁ / W₀, H₁ / H₀).
- Traslación de anclaje: tₓ = aₓ × (W₁ − s × W₀), tᵧ = aᵧ × (H₁ − s × H₀).
- Transformación global de un punto de origen (x, y): (s × x + tₓ, s × y + tᵧ).
- Componer la transformación sobre la raíz correspondiente y resolver descendientes con las matrices padre/hijo. Evitar aplicar la misma escala al grupo y otra vez a sus hijos. Las excepciones de fondo y bloqueo se procesan según su propio contrato.
- Comparar proporciones mediante un error relativo estable. Usar la precisión del documento para decidir la equivalencia y probar casos de unidades convertidas. Comparar tamaño, metadatos pertinentes y resultado de operación para detectar un cambio nulo real.
- Para **Ajustar página a la selección**, usar la unión de límites de los objetos seleccionados en espacio de página, incluyendo rotación y trazo. Usar los límites visuales del renderizador para efectos cuando estén disponibles. Si un efecto renderizado tiene extensión teóricamente infinita, usar su extensión efectiva de render. Con relleno p, el origen nuevo es (mínX − p, mínY − p) y se traslada el conjunto por el vector opuesto. Preservar el contenido fuera de página y avisar si los límites son aproximados.

### 5.2 Adaptación al cambiar de proporción

1. **Analizar el origen.** Obtener cajas geométricas y visuales, alineaciones, relaciones de borde, grupos, orden, fondos, bloqueos y colisiones ya presentes. Titular y subtítulo alineados con separación pequeña, icono y texto en una forma, o elementos con distancias repetidas son señales de relación. Usar tamaños relativos al documento y exigir más de una señal antes de tratar objetos sueltos como bloque. Mantener la decisión fuera de la estructura persistida.
2. **Determinar restricciones.** Priorizar jerarquía y bloqueos explícitos. Después, conservar relaciones de grupo, recortes, alineaciones y márgenes de alta confianza. Los objetos bloqueados participan como obstáculos. Si transformar un ancestro movería un descendiente bloqueado, preservar su transformación global mediante la inversa del nuevo padre cuando sea representable. Si la compensación rompe la integridad de un grupo o la transformación es singular, mantener fijo el grupo y avisar.
3. **Generar propuestas acotadas.** Probar la base uniforme, la recolocación por anclas y, con señales suficientes, la redistribución de filas y columnas en el eje más amplio. Mantener el orden de lectura. Usar anclas cercanas a bordes, ejes centrales o alineaciones compartidas. Los objetos flotantes pueden partir del centro normalizado de su caja. Para conjuntos que actúan como unidad, calcular el candidato a partir de sus límites conjuntos.
4. **Recomponer y medir.** Al cambiar ancho de una caja, volver a medir el texto real antes de aceptar la posición. Mantener los límites mínimos definidos por el objeto y el destino. Resolver encuadres de marco y fondo con las reglas de imagen. Volver a obtener límites incluyendo efectos y trazos relevantes.
5. **Evaluar el resultado.** Descartar candidatos que incumplan restricciones del modelo. Comparar el resto con un orden de criterios estable. Primero penalizar texto ilegible o cortado, elementos relevantes fuera de página y nuevos solapes que oculten contenido. Luego penalizar pérdida de foco, cambios de orden de lectura, desalineaciones, deformación y desplazamientos innecesarios. Medir cambios respecto del origen para diferenciar problemas nuevos de decisiones de diseño deliberadas. Ante empate usar el candidato que conserva más relaciones y, después, el orden estable de generación.
6. **Resolver casos ambiguos.** Si las señales de agrupación son débiles o la redistribución empeora el resultado, presentar la base uniforme o la mejor propuesta válida y emitir avisos localizados. Limitar el número de candidatos por página y el trabajo de reparación de colisiones. Ordenar los ajustes por impacto, distancia e ID estable antes de cada intento.

### 5.3 Encuadre proporcional de fotos y video

- Separar la transformación del contenedor, la del medio y su máscara. Mantener rotación, reflejo y transformaciones locales del medio según el contrato de recorte existente.
- Para cobertura de un área (w, h) con una fuente (I_w, I_h), usar max(w / I_w, h / I_h) como escala mínima. Si se requiere encajar la fuente completa, usar min(w / I_w, h / I_h), con el comportamiento de espacio libre del formato. Para marcos con forma, calcular en su espacio local y aplicar la máscara al renderizar.
- Conservar zoom de recorte y posición focal parametrizados respecto del medio. Para un encuadre preexistente sin punto focal explícito, derivar el centro visible del recorte en coordenadas normalizadas de la fuente. Colocar la zona de interés en la posición relativa previa cuando sea posible y limitar el desplazamiento al rango permitido por la cobertura. Si el foco queda fuera o el recorte cambia materialmente, avisar.
- Conservar las fuentes de media. El ajuste geométrico opera sobre parámetros editables y reutiliza el motor de recorte. La detección automática de sujetos queda como mejora opcional después de validar el flujo base, siempre con el punto focal manual como referencia prioritaria.

## 6. Funciones a implementar o reforzar

Mapear estas responsabilidades al código existente antes de añadir tipos. Un plan contiene revisión de origen, páginas, dimensiones, cambios de objeto y avisos. La vista previa y la aplicación consumen el mismo plan.

| Función conceptual | Entrada y resultado |
|---|---|
| `resolve_resize_scope` | Documento y selección → IDs válidos de páginas en orden documental. |
| `normalize_target_size` | Medidas, unidad, origen y bloqueo → dimensiones canónicas o error por campo. |
| `validate_resize_request` | Alcance, límites, capacidades, destinos y permisos de escritura → solicitud apta. |
| `measure_page_layout` | Página y revisión → límites, relaciones, recortes, bloqueos y estado de recursos. |
| `compute_page_transform` | Dimensiones, modo y anclaje → transformación base. |
| `fit_page_to_selection` | Selección y relleno → extensión calculada y desplazamiento de origen. |
| `infer_layout_groups` | Cajas, capas y proximidad → grupos temporales y anclas con confianza. |
| `adapt_page_layout` | Análisis y solicitud → geometría propuesta y número acotado de candidatos. |
| `reflow_text` y `fit_media_crop` | Cambios de caja → métricas tipográficas o encuadre corregido con valores válidos. |
| `evaluate_resize_result` | Diseño previo y propuesta → incidencias por página y objeto, errores y puntuación comparable. |
| `plan_resize` y `render_resize_preview` | Revisión y solicitud → plan evaluado y presentación temporal mediante el renderizador existente. |
| `apply_resize_plan` y `save_resized_copies` | Plan vigente → comando reversible o archivos independientes con estado por salida. |

### 6.1 Concurrencia y persistencia

- La vista previa usa una captura de estado sin mutar el documento, sin insertar pasos en el historial y sin escribir al disco. Cancelar cálculo obsoleto por cambio de tamaño o selección. Publicar solo si coinciden sesión, revisión de documento y solicitud vigente.
- Confirmar en una transacción. Si cambió el documento desde la previsualización, recalcular y mostrar el plan actualizado. El comando debe fallar limpiamente si desaparece una página o un objeto referenciado. La aplicación y la reversión actualizan miniaturas y cachés afectadas.
- Guardar en el esquema versionado de `.gaf`. Si se incorpora tamaño por página a un esquema de tamaño global, usar dimensiones globales como valor de respaldo de documentos anteriores y cubrir apertura, edición, guardado y exportación con archivos históricos.
- Las copias usan el mecanismo de guardado seguro del editor. Un nombre existente activa el flujo habitual de colisión. Ante fallo de una variante, las guardadas quedan identificadas y un reintento vuelve a generar la variante fallida desde la revisión de origen validada. Mantener consistencia de IDs, referencias internas y relación con activos externos según las reglas de duplicación.

## 7. Validaciones previas y posteriores

| Control | Qué comprobar | Respuesta |
|---|---|---|
| Entrada | Campos vacíos, valor cero, negativo, no finito, separador inválido, exceso de ancho, alto, área o pérdida de precisión que vuelva irrepresentable el tamaño. Verificar la dimensión calculada al bloquear proporción. | Error localizado y aplicación inhabilitada hasta corregir. |
| Alcance | Páginas borradas, repetidas, vacías, bloqueadas si aplica al modelo, selección vacía, documentos con medidas incompatibles. | Eliminar duplicados de identidad. Una página editable y vacía admite redimensionamiento. Informar alcance inválido o capacidad faltante. |
| Integridad geométrica | Transformaciones válidas, escalas y dimensiones positivas donde apliquen, objetos sin geometría, tolerancia del backend, capas invertidas deliberadamente, referencias de grupo y máscara. | Detener ante corrupción o invariante rota. Un objeto legado degenerado se conserva con diagnóstico si el editor ya lo admite. |
| Texto | Desbordamiento de caja y página, aumento inesperado de líneas, fuente faltante, sustitución, caja menor a sus mínimos, truncamiento y pérdida de jerarquía visual. | Mostrar aviso accionable con página y objeto. Medir de nuevo tras cambiar caja o escala. |
| Imágenes y clips | Barra vacía inesperada, recurso inaccesible, recorte que sale de la fuente, foco oculto, transparencia fuera de la máscara, cambios no admitidos de duración. | Limitar valores al rango del medio, avisar si se pierde encuadre y recuperar el activo siguiendo el flujo existente. |
| Composición | Objetos totalmente o parcialmente fuera, nuevos cruces que reduzcan visibilidad, contraste de texto afectado por el encuadre y guías que salen de página. | Mostrar avisos diferenciados por página. Respetar sangrado, sombras previstas y solapes intencionales. |
| Guardado y exportación | Ruta válida, capacidad de escritura, recursos accesibles, tamaño de página y salida, DPI, límites de archivo, coherencia entre vista previa y resultado. | Bloquear una salida imposible con mensaje específico. Autorizar la corrección posterior de incidencias visuales que dejen un documento válido. |

Los umbrales de legibilidad deben expresarse por tipo de objeto y formato de salida. Definirlos con diseños reales de Gafira y congelar valores en los casos de prueba. Un umbral de colisión usa área visible relativa y diferencia frente al original. Los avisos llevan código estructurado, gravedad, ID de página y, cuando exista, ID de objeto para navegación.

## 8. Requerimientos no funcionales

| ID | Requisito y comprobación |
|---|---|
| RNF-01 | **Rendimiento.** Ejecutar el cálculo fuera del hilo de UI si excede su presupuesto. Medir p50 y p95 desde el cambio de tamaño hasta la vista previa en el equipo de referencia de Gafira. Como objetivos iniciales para calibrar con la línea base, usar p95 ≤ 300 ms en una página de hasta 100 objetos con recursos calientes y ≤ 3 s para 20 páginas de hasta 100 objetos por página. Registrar versión, hardware, caché, fixtures y tiempo de cálculo frente a renderizado. Mostrar progreso cancelable en trabajos largos. |
| RNF-02 | **Memoria.** Reusar referencias a activos y renderizar miniaturas bajo demanda. Medir pico de memoria con imágenes y videos grandes. La cantidad de vistas previas pendientes y el número de candidatos por página tienen límites. |
| RNF-03 | **Determinismo.** Para la misma revisión, fuentes resueltas, configuración y destino, producir el mismo plan y el mismo orden de avisos. Usar tolerancias numéricas documentadas para comparaciones de render entre plataformas. |
| RNF-04 | **Fidelidad.** Mantener contenido editable, jerarquía, referencias, recursos y estilos conforme a §4. Comparar los resultados de guardar, reabrir y exportar con la vista previa. |
| RNF-05 | **Accesibilidad e idiomas.** Usar strings de Gafira en español e inglés, orden de foco, navegación por teclado, etiquetas de campo, atajos existentes y avisos legibles con texto e icono. Mantener el flujo utilizable con escalas altas de interfaz. |
| RNF-06 | **Compatibilidad local.** El cálculo base funciona sin conexión ni modelo remoto. Mantener compatibilidad con los backends y plataformas que soporta Gafira. |
| RNF-07 | **Recuperación.** Fallos de recursos, cálculo, disco o revisiones obsoletas dejan el documento en un estado válido. Cancelar durante el cálculo o repetir una confirmación no duplica comandos ni altera una revisión más nueva. |

## 9. Matriz de aceptación y regresión

| Caso | Escenario | Resultado esperado |
|---|---|---|
| CA-01 | 1080 × 1080 → 2160 × 2160 con escala uniforme. | Factor 2. Posición, transformaciones, separaciones y estilos escalables coinciden con el plan. Sin duplicación de escala en grupos. |
| CA-02 | 1080 × 1080 → 1080 × 1920 y 1920 × 1080 → 1080 × 1920. | Fondo conforme a su tipo, elementos clave visibles cuando hay solución válida, proporción de logo conservada, sin nuevos solapes importantes en la composición de referencia. |
| CA-03 | A4 vertical → A4 horizontal y A4 → Carta. | Medidas físicas, guías, orientación y sangrado son correctos. Comprobar cajas de página del formato de impresión y píxeles al DPI elegido. |
| CA-04 | Página con párrafo largo, saltos manuales, emojis, estilos mixtos y fuente faltante. | Reflujo calculado por el motor real, contenido editable preservado y avisos por fuente o desbordamiento. |
| CA-05 | Foto libre, fondo a sangre, marco rotado y collage con foco manual. | Sin deformación involuntaria. Máscaras y asignaciones correctas, punto focal conservado cuando es geométricamente posible y aviso si se pierde. |
| CA-06 | Grupo anidado con vector reflejado, terminaciones, degradado y desenfoque. | Sin escala doble, propiedades editables conservadas, superficie visual coherente entre vista previa y exportación. |
| CA-07 | Hijo bloqueado, capa oculta y solape deliberado texto–etiqueta. | El bloqueo es respetado, la capa permanece oculta y el solape previsto no provoca una reparación. Probar también una compensación no representable. |
| CA-08 | Páginas 1 y 3 seleccionadas en un documento con tamaños distintos. | Solo cambian las dos elegidas, el orden se conserva y las medidas se calculan individualmente. Validar la exportación según cada formato. |
| CA-09 | Ajustar al contenido con selección rotada, efectos, relleno y objetos fuera de la selección. | Límites calculados con tolerancia, origen coherente y objetos ajenos recuperables. Probar selección vacía y medidas que exceden límites. |
| CA-10 | Copiar a tres formatos, con nombre repetido o fallo de escritura en una salida. | El original conserva su estado. Cada salida parte del mismo origen y el resumen identifica los archivos creados y la variante fallida. |
| CA-11 | Cancelar mientras se calcula, editar después de generar vista previa y deshacer/rehacer después de confirmar. | El plan obsoleto no se aplica. El comando es reversible como unidad, restaura valores y no agrega cambios al historial al cancelar. |
| CA-12 | Abrir un archivo histórico, aplicar, guardar, cerrar y volver a abrir. | Medidas y objetos se conservan, referencias válidas y aspecto equivalente dentro de las tolerancias de renderizado. |
| CA-13 | Redimensionar al tamaño actual, casos extremos de proporción, destinos fuera de límites y ceros. | Operación nula sin historial cuando corresponda. Errores claros para valores inválidos. Una proporción extrema válida produce resultado conservador o avisos recuperables. |
| CA-14 | Página con tabla, QR, conector, video o elemento 3D. | Permanecen sus datos y referencias. Los componentes se pueden editar con sus herramientas. Probar decodificación del QR al exportar. |
| CA-15 | Documento vacío y documento complejo con 20 páginas, varios cientos o miles de objetos y activos compartidos. | Página vacía aceptada. UI responde y permite cancelar. Medir objetivos de rendimiento y memoria con la línea base acordada. |

Cubrir con pruebas unitarias conversión y límites, anclajes, composición de matrices, cálculo de cajas y recorte. Añadir pruebas de propiedades para identidad, escala uniforme, idempotencia a tamaño de destino cuando corresponda, y conservación de proporciones. Integrar pruebas de comandos, historial, apertura de archivos previos y exportación. Comparar imágenes de referencia con tolerancias por backend y validar manualmente legibilidad, foco, alineación y facilidad de corrección.

Comparar el algoritmo contra la versión actual en diseños de referencia. Registrar por página nuevos objetos fuera, nuevos solapes relevantes, texto ilegible, pérdida del foco y número de correcciones manuales necesarias. Para aprobar la mejora, resolver todos los casos críticos de la matriz y demostrar que las páginas de referencia que ya salían bien mantienen sus resultados aceptables.

## 10. Orden de implementación

1. **Auditar y fijar referencias.** Documentar el flujo real y medirlo. Definir los límites canónicos, el contrato de archivos históricos y la representación de transformaciones.
2. **Completar el flujo base.** Consolidar dimensiones, alcance, anclajes, modos geométricos, vista previa, aplicación reversible, copia editable, persistencia y exportación. Habilitar tamaños por página de acuerdo con RF-10.
3. **Mejorar la adaptación.** Incorporar análisis de grupos y anclas, recomposición de texto, encuadre, candidatos acotados, validaciones visuales y navegación a incidencias.
4. **Ampliar las salidas.** Integrar ajuste a selección y variantes múltiples con los flujos de copia existentes. Completar pruebas de tipos especiales, perfiles de rendimiento y documentación de las reglas verificadas.

## 11. Auditoría y primera entrega (2026-12-02)

### 11.1 Auditoría del flujo de la spec 108

| Área | Código | Observado | Cambio |
|---|---|---|---|
| Entrada y estado | `gafira-ui/src/design_resize.rs` (`Panel`), botón «Redimensionar» de la barra superior | Elegía tamaño y alcance (todas las páginas o la actual). Sin modo, anclaje ni vista previa. | Modo, anclaje, vista previa y avisos en el mismo panel. |
| Modelo | `gafira-doc` (`Page::size`, `PageSize`) | Cada página ya tiene su tamaño, en su unidad, con límites 1–16 384 px. | Ninguno: RF-10 ya lo cumple el modelo. |
| Geometría | `gafira-ui/src/template_fit.rs` (`resized_page`) | Una sola regla: escala uniforme `min(W/w, H/h)` y centrado para todo. Al cambiar la proporción, los fondos y las franjas dejaban de cubrir la página y quedaban bandas vacías: es el reposicionamiento incorrecto que motivó esta spec. | `design_fit.rs`: plan por página con tres modos. |
| Texto y objetos | `scaled_page` | Escalaba letras, contornos, esquinas y grosor de líneas. No escalaba filas, columnas, relleno ni letras de las tablas, ni la esquina y el contorno de los marcos. | `scale_lengths` cubre texto, formas, líneas, marcos y tablas. |
| Recursos y efectos | `FinishStack` | Sombra, contorno, relieve, desenfoque, vidrio y contorno de personas guardan longitudes en px que no se escalaban: un diseño al doble quedaba con sombras y contornos a la mitad. | `FinishStack::scale_lengths`, dentro de los rangos de cada valor. Las proporciones, ángulos e intensidades no cambian. |
| Transacciones | `gafira-edit` (`ResizePages`) | Un paso de deshacer, ids conservados; redimensionar al mismo tamaño creaba un paso vacío y la selección se perdía. | El mismo tamaño no crea paso; la selección se conserva. |
| Exportación | Sin cambio | Cada página se exporta con su tamaño. | Ninguno. |
| Rendimiento | — | El plan es geometría pura sobre las cajas: sin render ni medición de texto. | La vista previa se calcula una vez por página y solicitud. |

### 11.2 Lo implementado

| Requisito | Estado | Dónde |
|---|---|---|
| RF-01 | Parcial: página actual o todas. El editor no tiene selección múltiple de páginas. | `design_resize.rs` |
| RF-02 | Hecho (venía de la 108): catálogo, tamaño a medida, unidades, candado. | `design_resize.rs` |
| RF-03 | Hecho. «Adaptar» es el modo inicial y se recuerda mientras el editor está abierto. | `design_fit::Mode` |
| RF-04 | Hecho: cuadrícula 3 × 3, centro inicial; se muestra en «Escalar» y «Solo página». | `anchor_grid` |
| RF-05 | Parcial: la página en vista, antes y después, como esquema de cajas y colores; tamaños y avisos. No es un render. | `Panel::preview`, `sketch` |
| RF-06 | Hecho (venía de la 108), ahora con modo y anclaje. | `resized_pages`, `command` |
| RF-07 | No hecho. | §11.4 |
| RF-08 | Hecho, sin relleno en la interfaz (la función lo acepta). | `design_fit::fit_to_nodes` |
| RF-09 | Hecho: cancelar no toca el diseño; deshacer y rehacer devuelven las páginas exactas. | `ResizePages` |
| RF-10 | Ya lo cumplía el modelo. | `Page::size` |
| RF-11 | Parcial: avisos con código, página y elemento; se muestran contados, sin navegar al elemento. | `design_fit::Notice` |
| RF-12 | Ya se cumplía. | exportación |

**Adaptar composición** (§5.2), como quedó:

1. Cada raíz de la página, con lo que cuelga de ella, es una pieza que se mueve entera; un grupo no se escala dos veces.
2. Una forma (no elipse), un marco o una imagen sin girar que toca los cuatro bordes es **fondo**: una forma o un marco siguen los lados de la página (la foto del marco se reencuadra sola con su regla de encaje); una imagen crece sin deformarse hasta cubrirla.
3. La que cruza la página de borde a borde es **franja**: sigue cruzándola. A lo ancho, una franja que ocupa el 30 % o más crece con la página y una barra más fina crece con el contenido.
4. El resto es **contenido**. Viajan juntos, en un **bloque**, los elementos donde uno cubre el 20 % del otro o que están a menos del 4 % del lado corto y enfrentados en más de la mitad. Un adorno cortado por el borde pertenece a ese borde y no arrastra a sus vecinos. Lo que está sobre una franja se coloca dentro de ella; lo que está a un lado de una franja, en el espacio que le deja.
5. Hay una sola escala para todo el contenido de la página. Se prueban seis, de `√(kx·ky)` a `min(kx, ky)`, y se toma la mayor que no saca un bloque de la página, no le da más del 88 % de su espacio (salvo que ya lo ocupara) y no lo encima con otro más de lo que estaba.
6. En cada eje, los bloques enfrentados forman fila o columna y se mueven como uno, así se conservan las alineaciones. Su centro conserva su lugar relativo: el espacio libre crece parejo. Lo que tocaba un borde lo sigue tocando; lo que sobresalía sobresale lo mismo, a la nueva escala.
7. Si ninguna escala sirve, el contenido se escala como una pieza y se avisa.

Las guías siguen a la página. Márgenes, sangrado, fondo de página y cuadrícula se conservan.

### 11.3 Decisiones

- **Los bloqueos no fijan el elemento al redimensionar.** §4.1 pide que un objeto bloqueado conserve tamaño y coordenadas. En Gafira «bloqueado» protege del puntero, y las plantillas bloquean justo los fondos; dejarlos fijos rompería todo diseño con fondo bloqueado. Un elemento bloqueado sigue bloqueado y se redimensiona con la página. Pendiente de que el titular lo confirme.
- **El texto no se recompone.** Dentro de un bloque la escala es uniforme, así los saltos de línea no cambian y no hay desbordamiento nuevo. Ensanchar cajas y volver a medir queda para después.
- **La vista previa es un esquema.** Dibujar la página real en el panel pide un render fuera del hilo de la interfaz; el esquema muestra dónde cae cada bloque sin ese coste.

### 11.4 Para después

- RF-07: varias copias de distintos tamaños a la vez.
- RF-01: selección de varias páginas.
- RF-11: ir al elemento desde un aviso.
- Recomposición de texto al cambiar el ancho (§5.2, paso 4) y redistribución de filas a columnas.
- Punto focal manual de los marcos (§5.3): hoy se conserva el desplazamiento relativo del encaje.
- Relleno en «Ajustar la página a la selección».
- Medición de rendimiento con 20 páginas (RNF-01) y matriz CA-03, CA-10, CA-12 con archivos reales.

### 11.5 Evidencia

- `cargo test -p gafira-ui --lib s135`: catorce pruebas del plan (`design_fit`), dos de propiedades incluidas, y dos del editor (operación nula, rehacer, ajuste a la selección).
- `cargo test -p gafira-doc --lib s135`: escalado de los acabados.
- `s108_*` y `s91_*` siguen en verde: «Escalar» conserva el encaje de la spec 108.
- Revisión visual con plantillas reales (Instagram, banners, Facebook, LinkedIn, YouTube) a 1080 × 1080, 1080 × 1920 y 1920 × 1080: `TEMPLATE_ONLY=<prefijo> TEMPLATE_PREVIEW=<carpeta> TEMPLATE_RESIZE=1080x1920,1920x1080 cargo run --release -p gafira --example make_templates` dibuja la primera página ya redimensionada y no escribe plantillas.
- Panel probado en la app: elegir «Historia de Instagram» sobre una plantilla cuadrada, vista previa y «Redimensionar el diseño».
