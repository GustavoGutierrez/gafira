# 138 — Línea técnica, arquitectura y micropunto

> **Estado:** in-progress — 2026-12-03 — implementación en `feat/138-linea-arquitectura-micropunto`.

**Propuesta de implementación · Rust + egui · 3 de diciembre de 2026**

Añade cinco efectos raster a **Editar imagen → Estilos de dibujo** (antes «Efectos artísticos»). Se apoya en el [spec 137](137-efectos-artisticos-foto.md) (Grafito, Lápiz de color, Acuarela y Carboncillo). Otros cinco efectos están en el [spec 139](139-grabado-tramas-alto-contraste.md), **Grabado, tramas y alto contraste**.

## 1. Resultado y controles

| Identificador persistente | Nombre ES / EN | Resultado y controles visibles además de Intensidad |
|---|---|---|
| artistic.architectural_ink | Tinta arquitectónica / Architectural Ink | Siluetas jerarquizadas, ventanas y detalles finos, sombras rayadas. **Grosor**, **Detalle**, **Rayado**. |
| artistic.technical_illustration | Ilustración técnica / Technical Illustration | Líneas precisas y espacios blancos, estilo manual de producto. **Precisión**, **Detalle**, **Grosor**. |
| artistic.blueprint | Plano arquitectónico / Blueprint | Trazos claros y retícula opcional sobre azul o sobre papel blanco. **Paleta**, **Retícula**, **Grosor**. |
| artistic.topographic_lines | Curvas topográficas / Topographic Lines | Isolíneas que vuelven reconocible un rostro u objeto desde lejos. **Niveles**, **Relieve**, **Grosor**. |
| artistic.micro_stipple | Micropunto técnico / Technical Stippling | Puntos pequeños de tamaño coherente que construyen sombras sin cuadrícula visible. **Tamaño del punto**, **Densidad**, **Contorno**. |

Reutilizar el selector, miniaturas, preset, comparar con original cuando exista y deshacer del editor. Un arrastre confirma un solo cambio. Aplicar únicamente a objetos foto. Preservar alfa, recorte, orientación y colocación. Plano arquitectónico, Curvas topográficas e Ilustración técnica son estilizaciones de píxeles; las líneas generadas carecen de escala métrica, profundidad y geometría oculta verificables. Usar ese alcance en etiquetas o ayuda cuando el contexto pueda sugerir un plano de medición.

## 2. Contrato común con el motor bitmap

- Entrada en RGB lineal y alfa recto tras pasar por la decodificación, EXIF y gestión de color existentes. Obtener claridad perceptual L de Oklab, en [0,1], y una base Ls de bilateral suave. Usar alfa al calcular vecinos con la normalización sum(w·A·L)/sum(w·A) y excluir ventanas de peso casi cero. Para separaciones cromáticas de igual claridad, activar de forma acotada el gradiente de a,b donde haya evidencia cromática coherente.
- Usar coordenadas normalizadas de foto con lado mayor de referencia 1600 px. Para radios y distancias, multiplicar por max(ancho,alto)/1600 al rasterizar. Coherencia de textura, retícula, geometría y semilla entre zoom, preview, exportación y recorte. Para grosor subpíxel usar cobertura integrada; para retículas o puntos por debajo de Nyquist usar promedio de cobertura. En zonas recortadas sólo rasterizar la parte visible a partir de la misma geometría. Preservar alfa original.
- sat(z)=min(1,max(0,z)), S(a,b,z)=t²(3−2t) con t=sat((z−a)/(b−a)), a<b. Gσ es gaussiana separable; ⊛ denota filtrado. Para línea sobre papel, Cmedio=mix(P,T,a), con papel P e tinta T en RGB lineal. Componer máscaras de tinta del mismo color con 1−∏(1−a_i). Aplicar la intensidad final con mix(Cfoto,Cmedio,i) en RGB lineal. Con i=0 devolver exactamente el bitmap de entrada. Para salida premultiplicada usar la convención existente del editor.
- Calcular extracción estructural a una escala de análisis vinculada a la foto, cachearla y rasterizar a resolución de destino. Para exportaciones grandes, permitir subir la resolución de análisis en un modo de calidad versionado; verificar que el cambio no altere densidad, fase o jerarquía visibles. El código de análisis y rasterización se prueba sin egui.

### 2.1. Contornos y trazos con cobertura

1. Obtener gradientes de Ls con derivadas de Sobel normalizadas por escala. Aplicar supresión de no máximos en dirección normal al borde e histéresis de ocho vecinos. Anclar un umbral alto a un percentil de magnitudes **positivas** de NMS y a un piso calibrado; umbral bajo inicial 0.4·alto. Si el mapa no tiene señal válida, devolver vacío. Probar σ≈0.9 y 2.2 en la escala de referencia para líneas finas y estructuras persistentes. [Canny, 1986](https://pubmed.ncbi.nlm.nih.gov/21869365/)
2. Encadenar píxeles del mapa delgado en un grafo. Conectar diagonales sólo si no duplican una ruta ortogonal local, mantener uniones y ciclos. Comenzar por extremos/uniones, después recorrer ciclos restantes. Extender extremos a través de huecos cortos sólo si las tangentes concuerdan, existe apoyo en un mapa de gradiente débil y el puente no atraviesa otra cadena. Resultado reproducible con orden fijo de recorrido.
3. Para candidatos rectos, ajustar por mínimos cuadrados ortogonales. Sea μ=media de puntos y v el autovector dominante de la covarianza de p−μ. Medir residuo RMS con la proyección al eje perpendicular y longitudinal con dot(p−μ,v). Rectificar únicamente si largo ≥18 px, residuo ≤0.65 px y máxima desviación ≤1.4 px como arranque. Probar ventanas locales de Hough por orientación de gradiente sólo si hacen falta segmentos largos con huecos; cada punto vota por ρ=x·cosθ+y·sinθ. Mantener curvas y perspectiva local. Simplificar curvas con Douglas–Peucker usando tolerancia inicial de 0.35–0.75 px, preservando uniones y puntos de cierre. [Douglas–Peucker](https://doi.org/10.3138/FM57-6770-U75U-7727) · [Duda y Hart](https://doi.org/10.1145/361237.361242)
4. Rasterizar polilíneas con el motor de path existente si ofrece cobertura apropiada. Alternativa CPU: para cada segmento a→b, v=b−a, u=sat(dot(p−a,v)/dot(v,v)), dist=norm(p−a−u·v). Si v es cero, usar distancia al punto. Para radio de trazo r y ancho de transición de un píxel de destino, usar sat(r+0.5−dist) como aproximación de cobertura a un píxel. Para r subpíxel muy pequeño o círculos de micropunto, usar la cobertura por área descrita abajo. Unir cápsulas del mismo trazo mediante máximo o rasterización de la unión. Indexar segmentos por bloques con cajas expandidas por radio y AA.

## 3. Tinta arquitectónica

**Apariencia.** Alternar líneas principales de 1.4–2.3 px y detalles de 0.5–1.0 px, con rayado escaso sólo en sombras. Las fachadas deben conservar fugas y líneas de ventana. Evitar que ladrillo, vegetación o reflejos dominen la escena.

1. Extraer contornos en dos escalas como en §2.1. Para cada tramo fino medir persistencia P=fracción de longitud con un borde grueso a ≤2 px y tangente compatible (producto escalar absoluto ≥0.8), longitud normalizada Q=S(8,80,largo), y energía E=S(t_bajo,t_alto,mediana de respuesta) con umbrales de la escala de análisis.
2. Calcular importancia w=0.55P+0.25Q+0.20E. Ancho inicial mix(0.65,2.15,S(0.18,0.86,w))·k_grosor. Conservar detalles de alto contraste cortos cuando conecten una unión o cierren un contorno. Al subir **Detalle**, bajar gradualmente el descarte por longitud y el umbral de energía fina. El ajuste de segmentos rectos es conservador y local.
3. Calcular oscuridad D=1−Lmasa a partir de base suavizada con σ≈4–8. Generar rayado de plano en una orientación fija de preset (p. ej. 35°) para mantener lectura de dibujo técnico. Con n perpendicular al rayado, fase v=dot(p,n)/s y dist=s·abs(v−round(v)). Usar s=7–13 px y ancho ~0.55 px. Atenuar con S(0.45,0.82,D), el control de rayado y una transición de ~1–2 px cerca de contornos fuertes según el aspecto del preset. Para sombras profundas, añadir una segunda familia no paralela de menor opacidad.
4. Raster final sobre papel blanco. Preview puede usar trazo analítico sin rectificación avanzada si comparte la jerarquía. Para el exportador evaluar estática completa antes del mosaico de píxeles.

**Pruebas.** Fachada sintética en perspectiva con ventanas rectas y arco. Cada arco conserva curvatura; la rectificación de cada fuga respeta su pendiente. El cielo uniforme carece de rayado. En papel claro se distinguen contornos dominantes y flancos interiores al 100 % y al reducir tamaño.

## 4. Ilustración técnica

**Apariencia.** Blanco y negro limpio de producto, con contorno preciso y sin sombreado por defecto. Conservar círculos, tornillos, esquinas y uniones que expliquen el objeto. Priorizar precisión local de línea sobre estilización manual.

1. Extraer curvas a σ≈0.65–1.4 y elegir una sola escala local cuando detecten el mismo borde, reteniendo el candidato mejor localizado. Descartar ramales débiles de longitud <4–9 px ajustados por **Detalle** si no son la única conexión.
2. Para retener esquinas, calcular θ=acos(clamp(dot(u,v),−1,1)) en puntos con vecinos separados 3–5 px a lo largo del camino, donde u y v son direcciones sucesivas del camino. Partir la simplificación cuando θ>32° y exista apoyo de gradiente. Reconstruir segmentos rectos con los criterios de §2.1, interpolando original y ajuste local con **Precisión** sólo si siguen compartiendo la misma topología. Para curvas, conservar la polilínea simplificada y sus uniones.
3. Grosor interior 0.7–1.05 px y estructural 1.2–1.55 px. Seleccionar líneas principales por persistencia y longitud; para uniones, usar el ancho mayor en la caja de unión con una transición breve. Fondo papel blanco. Opción de ayuda visual para estilo sólo si el producto la pide como preset futuro; primera entrega sin cotas, texto inventado ni líneas ocultas.

**Pruebas.** En una foto de cámara o bicicleta, comprobar que círculos mantienen forma, tubos contiguos permanecen separados y el número de huecos/ramas del fixture se conserva al limpiar. Fixture de dos bordes próximos: el puente autorizado nunca los une.

## 5. Plano arquitectónico

**Apariencia.** Variante estructural inspirada en planos de arquitectura con **Azul clásico** y **Blanco y negro**. Reusar la geometría de Tinta arquitectónica; bajar rayado y dejarlo a cero de fábrica. Intensidad alta debe revelar una impresión clara sobre su fondo.

1. Paletas iniciales en sRGB, convertir antes de componer: azul P=#123463, tinta T=#EDF7FF, retícula T_g=#77A6CA. En blanco y negro: P=#FFFFFF, T=#151515, T_g=#687686. Usar tres pesos visuales; retícula opacidad 0.12–0.22, detalle 0.7–1.0, estructuras hasta 1.0 con mayor grosor.
2. Definir d_axis(z,s)=abs(z−s·round(z/s)). Para eje X e Y calcular cobertura por ancho de trazo a partir de d, usando máximo de ambas. Usar s=32–48 px de referencia y una línea mayor cada 4 celdas. Componer la base reticulada B=mix(P,T_g,g·(1−0.65·a_estructura)), seguida del contorno C=mix(B,T,a_estructura). Fase anclada a origen de foto; para frecuencias altas usar cobertura media o atenuación antialias.
3. En fotografías transparentes, recortar también la retícula con el alfa de la foto. El control **Retícula** cambia opacidad y una posición cero la elimina. Sin escalas ni cotas ficticias.

**Pruebas.** Trazos claros sobre azul con retícula discreta; una cuadrícula de prueba conserva separación y fase antes y después de recortar. Exportación PNG con el mismo alfa que el original.

## 6. Curvas topográficas

**Apariencia.** Aclarados y sombras dibujados como curvas de nivel. Construir el relieve aparente a partir de tonos de foto. Su lectura se parece a un mapa de contorno; depende de iluminación, forma visible y material.

1. Obtener B=Lmasa con suavizado preservador de bordes y D=1−B. Para enfatizar relieves de tamaño medio sin levantar ruido: H=sat(D+g·(D−GσH⊛D)), g inicial 0.25, σH≈8–16 px. Suavizar H levemente a 1–2 px si hay curvas quebradas. Definir niveles t_i=(i+0.5)/K, i=0…K−1, K=10–22 de partida. Cada quinto nivel se dibuja más grueso.
2. Usar marching squares sobre H en una retícula de análisis fija de 1–3 px de referencia. Para cada celda hallar la lista de niveles que intersectan [min, max] de sus cuatro esquinas. En cada arista con cruce calcular q=(t−Ha)/(Hb−Ha) y p=lerp(a,b,q). Resolver igualdades con una regla global por vértice compartido, por ejemplo tratar iguales como positivos y omitir aristas planas; retirar segmentos de longitud cero.
3. Para casos alternados 0101/1010 usar interpolación bilineal. Con a=H00−t, b=H10−t, c=H01−t, d=H11−t, calcular Q=a·d−b·c. Si Q>0 se conectan en el interior las regiones de signo de las esquinas 00/11 y las isolíneas rodean por separado las otras dos esquinas (pares arriba–derecha y abajo–izquierda). Si Q<0, conectar las regiones 10/01 (pares arriba–izquierda y abajo–derecha). Si Q≈0, resolver con convención fija por celda y nivel; mantener el mismo resultado en todo bloque. Empalmar por (arista global, nivel) y simplificar con tolerancia ≤0.35 px, protegiendo la topología. [Nielson y Hamann, fundamento de la decisión bilineal](https://doi.org/10.1109/VISUAL.1991.175782)
4. Rasterizar líneas finas (0.6–0.95 px) con principales de 1.2–1.5 px. Donde varias curvas quedan a <1.5 px y se oscurece demasiado, adelgazar líneas secundarias o atenuar su alfa con separación local estimada Δ≈(1/K)/max(norm(∇H),ε). Permitir fondo blanco y modo invertido como presets si el editor ya expone esa opción para efectos.

**Pruebas.** En rampa aparecen K líneas equiespaciadas donde pasan todos los niveles; en un cono radial resultan ciclos concéntricos; en el fixture silla, los pares deben coincidir con el signo de Q. Una retícula constante de imagen plana queda vacía.

## 7. Micropunto técnico

**Apariencia.** Puntos individuales visibles al 100 %, sombras progresivas observadas desde lejos, blancos limpios y contorno opcional fino. Preferir variación de cantidad a variación de tamaño.

1. Preparar D=S(0.05,0.93,1−Ls)^1.1. Reservar luces por debajo de toe. Con radio r de 0.45–0.95 px, área a_p=πr² y deseada fracción de tinta q=q_max·D, objetivo local λ=q/a_p puntos por px². Arranque q_max≈0.24–0.34 condicionado a la capacidad real del conjunto de candidatos. Control **Densidad** escala q y **Tamaño** cambia r con compensación de número.
2. Generar y cachear un catálogo reproducible de candidatos de disco de Poisson, con distancia mínima d≥2r+0.1 px al máximo radio de esa ejecución. Bridson propone generar candidatos en el anillo [d,2d] desde una muestra activa y probar vecinos con una malla auxiliar de lado d/√2. Con semilla fija y orden estable, cada punto recibe además un umbral u en [0,1] independiente. Medir densidad efectiva λ_ref del catálogo en un área válida lejos de bordes. Aceptar candidato x si u < sat(λ(x)/λ_ref); usar picos de cobertura medidos en rampas para limitar q_max o ajustar curva. Evitar saltos cambiando sólo aceptación cuando se mueve Densidad. Para mantener sombras densas sin convertir los puntos en manchas, aumentar cobertura vía puntos y curva antes de reducir separación. [Bridson, 2007](https://www.cs.ubc.ca/~rbridson/docs/bridson-siggraph07-poissondisk.pdf)
3. Rechazar candidatos con A≈0; evaluar L/NMS con vecinos válidos en bordes de alfa. Una unión opcional mezcla puntos con trazo fino de §2.1, multiplicando la densidad de puntos por 1−0.40·mask_contorno para evitar doble oscurecimiento. Para el acabado lento comparar relajación Voronoi ponderada: c_j=∫_{Vj} x·D(x)dx / ∫_{Vj} D(x)dx. Recrear las celdas después de mover puntos, limitar desplazamiento y recalibrar tono; ese método requiere análisis global y es candidato posterior, con referencia de Secord. [Secord, 2002](https://www.cs.ucdavis.edu/~ma/SIGGRAPH02/course23/notes/papers/Secord.pdf)
4. Estimar cobertura del disco sobre cada píxel con muestreo estratificado 4×4 en píxeles cercanos. Para granularidad por debajo del píxel de salida, usar imagen de cobertura agregada antes de reducir o integrar un núcleo normalizado que conserve área efectiva ≈πr²; así la vista previa conserva valor tonal. Indexar candidatos por bloques. Cachear la geometría por radio, semillas, escala y revisión de entrada; el control de densidad reutiliza los candidatos.

**Pruebas.** En parches uniformes claros y oscuros medir la fracción de cobertura tras excluir bordes. Debe crecer monótonamente y acercarse a q hasta la capacidad calibrada. Verificar distancia mínima, semillas reproducibles, círculos pequeños sin desaparición al reducir y recorte idéntico al mismo corte del render completo.

## 8. Rust, calidad y entrega

| Etapa | Implementación propuesta |
|---|---|
| Análisis | Buffers f32 planos y máscaras reutilizables. Gaussiana separable O(Nr); histéresis y encadenado O(N), a escala de análisis. Cachear L, gradiente y cadenas compartidas donde cambie sólo el estilo. |
| Geometría y coste | Mantener cadenas/segmentos en Vec compactos. Marching squares enumera sólo niveles cruzados por celda. Poisson uniforme con vecindad acotada en malla; para fotos grandes cachear puntos y limitar candidatos al presupuesto de memoria. Medir la variante Voronoi aparte. |
| Raster/exportación | Procesar por bloques y visitar sólo primitivas con influencia en el bloque. Halo según soportes de etapas locales, radio de trazos y cobertura. Usar análisis global para histéresis, cadenas y candidatos de Poisson o guardar un cache global equivalente. Cancelar por líneas/bloques y publicar sólo la revisión activa. |
| Persistencia | Guardar ID, versión, seed, intensidad y controles validados. Reusar workers y compositor del editor. Fijar límites de memoria, resolución y cantidad de primitivas antes de asignar. Cachear capa estilizada para que Intensidad sólo mezcle. |

Metas de prototipo en CPU i7‑12700H, release: p95 de preview 1024 px ≤350 ms, mezcla con caché ≤50 ms, núcleo 12 MP ≤3 s y memoria adicional ≤256 MiB sobre entrada/render existentes. Son presupuestos de prueba, pendientes de medición. Registrar análisis, raster y transferencia por separado. Si la calidad de preview baja, mantener el valor tonal y la fase, y recuperar detalle al cambiar a render final.

Criterios comunes: alfa original, exactitud con intensidad cero, misma semilla/revisión produce el mismo resultado dentro de un backend, comparación monolítico vs mosaico sin costuras, pruebas con bordes transparentes y con fotos de producto/arquitectura/retrato. Usar fuentes de prueba propias o con permiso. Las fórmulas y heurísticas de esta especificación son una propuesta de código propio. Los artículos son referencias públicas; arte, código y recursos de terceros requieren licencia por separado. La revisión de patentes de la implementación final se rige por el análisis del documento base, con las técnicas incorporadas en esta ampliación.

## 9. Requisitos y criterios verificables

| ID | Requisito | Evidencia |
|---|---|---|
| S138-01 | El modelo guarda los cinco medios nuevos con tres controles 0–100 y la paleta del plano (0 azul clásico, 1 blanco y negro, 2 azul marino, 3 negro, 4 verde, 5 sepia, 6 línea azul); se validan al cargar; el tercer control de los medios del spec 137 sigue siendo Grano | `gafira-doc` `s138_01_*` |
| S138-02 | Contrato común: intensidad 0 devuelve la entrada, alfa conservado, RGB 0 donde A=0, misma semilla misma salida, 1×1 sin fallo; un campo plano claro no dibuja líneas, curvas ni puntos (el plano, con Retícula 0) | `gafira-raster/tests/line_art.rs` `s138_02_*` |
| S138-03 | Contornos tipo Canny (NMS, histéresis con umbral por percentil y piso) encadenados, simplificados (Douglas–Peucker) y rectificados cuando son rectos, rasterizados con cobertura | `s138_03_*` |
| S138-04 | Tinta arquitectónica: jerarquía de grosores, rayado sólo en sombras y cielo plano sin rayado | `s138_04_*` |
| S138-05 | Plano arquitectónico: paletas, retícula anclada a la foto (misma fase al recortar), Retícula 0 la elimina | `s138_05_*` |
| S138-06 | Curvas topográficas: una rampa da K líneas equiespaciadas, un cono da anillos concéntricos | `s138_06_*` |
| S138-07 | Micropunto: la cobertura crece con la oscuridad y con Densidad, distancia mínima entre puntos, mismo corte con recorte | `s138_07_*` |
| S138-08 | Panel: los cinco medios con sus controles y la paleta del plano; los ajustes van debajo de las miniaturas, como en «Sombras»; la sección se llama «Estilos de dibujo» para no confundirse con «Efecto artístico» de «Efectos» | `gafira-ui` `s138_08_*` y prueba del titular |

## 10. Implementación y evidencia

**Dónde vive.**

- **Modelo:** cinco variantes nuevas de `ImageArtMedium` y el campo `palette` de `ImageArt` (0 azul clásico, 1 blanco y negro; se omite al guardar cuando es 0). Los tres controles reutilizan `primary`, `secondary` y `grain`:
  - Tinta: Grosor, Detalle, Rayado.
  - Ilustración técnica: Precisión, Detalle, Grosor.
  - Plano: Retícula, Grosor (más la paleta).
  - Curvas: Niveles, Relieve, Grosor.
  - Micropunto: Tamaño del punto, Densidad, Contorno.
- **Geometría** (`gafira-raster/src/look/art/lines.rs`): Canny con umbral por percentil y piso, histéresis de 8 vecinos, cadenas con diagonales sólo cuando no duplican una ruta ortogonal, puentes entre extremos que se apuntan, con apoyo de gradiente y sin cruzar otra cadena, Douglas–Peucker, rectificación por mínimos cuadrados ortogonales y trazos con cobertura (`1 − ∏(1 − a)` entre trazos).
- **Recetas** (`technical.rs`): rayado y retícula anclados a la foto, marching squares con decisión bilineal de sillas, y micropunto.
- **Panel:** sección «Estilos de dibujo» de «Editar imagen» (antes «Efectos artísticos»); los ajustes del estilo elegido van debajo de las miniaturas, como en «Sombras».

**Decisiones y desviaciones.**

- **Catálogo de puntos local.** En lugar de Bridson, un candidato por celda (lado 0,7·d) aclarado en 4 rondas locales: queda el candidato de mayor prioridad sin otro elegido a menos de d. Cada punto depende sólo de su vecindad, así que un recorte tiene exactamente los mismos puntos que la foto entera. La densidad de referencia se mide una vez en un parche fijo.
- **Tono del micropunto.** q_max = 0,42 (con Densidad de 0,4× a 1,6×), por encima del 0,24–0,34 del spec, porque con éste los medios tonos casi no se veían. Tamaño del punto: radio de 0,45 a 1,25 px de referencia.
- **Grosor mínimo.** Los trazos no bajan de 0,3 px de radio, para que se lean en miniaturas y vistas reducidas.
- **Rectificación.** Por cadena completa; los tramos de Douglas–Peucker ya son rectos. Precisión amplía la tolerancia de rectificación.
- **Curvas topográficas.** Se dibujan los segmentos de cada celda sin empalmarlos en polilíneas; con extremos redondos y composición por máximo dentro de cada nivel el resultado es continuo.
- **Ilustración técnica como plumilla** (referencias del titular, 2026-12-03). El §4 pedía contorno sin sombreado; el titular pidió dibujo a micropunta de tinta negra:
  - Contornos más firmes (estructurales de 1,3 a 2,6 px, interiores de 0,6 a 1,4 px).
  - Sombras con rayado paralelo anclado a la foto, que tiembla un poco y termina en extremos irregulares; la línea engrosa con la sombra.
  - Segunda y tercera familia cruzadas en lo más oscuro, y relleno negro en lo más profundo.
  - «Detalle» también sube la cantidad de rayado. La separación entre líneas nunca baja de 4,5 px de pantalla.
- **Rendimiento en fotos recargadas.** El trazado de contornos de Tinta e Ilustración técnica tarda 360–430 ms a 675×900 en una foto con mucho follaje, por encima de la meta de 350 ms; en fotos limpias, 60–80 ms.
- **Tinta y plano redibujados** (referencias del titular, 2026-12-03):
  - Contornos comunes: se trazan sobre la claridad con la textura alisada; quedan pocas líneas, largas y casi siempre rectas. Una línea no recta debe ser más larga para conservarse, y una corta sólo se conserva si tiene líneas largas cerca (una ventana en un muro); las sueltas entre hojas o piedras se descartan.
  - Tinta: las rectas pasan un poco de las esquinas, como a mano; sombras con rayado vertical fino, cruzado por uno inclinado, y negro lleno en lo más profundo. La sombra cuenta por destacar de su entorno, así que una foto oscura entera no queda rayada entera.
  - Plano: líneas de grosor parejo, las estructurales más gruesas, sin rayado.
  - Paletas del plano (hoja, línea, retícula): azul clásico; blanco y negro; azul marino #0A1B3A, #E6F1FF, #4F74A6; negro #121416, #F2F4F5, #5C666E; verde #0E3B33, #E8F6EE, #5FA08C; sepia #EFE3CB, #4A2E18, #B89A72; línea azul #F3F5FA, #23408F, #9FB0D8.
  - Límite: en fotos oscuras y recargadas el edificio queda poco dibujado, y el trazado tarda hasta unos 600 ms a 900×591.
- **Pendiente:** gradiente cromático para bordes de igual claridad, relajación de Voronoi, Hough y la caché de capa para que Intensidad sólo mezcle.

**Pruebas.**

- `gafira-doc`: `s138_01_technical_media`.
- `gafira-raster` (unitarias): `s138_03_flat_has_no_edges`, `s138_03_chains`, `s138_03_simplify_and_straighten`, `s138_03_bridges`, `s138_03_coverage`, `s138_06_saddles`, `s138_07_catalogue`.
- `gafira-raster/tests/line_art.rs`: `s138_02_contract`, `s138_03_outline`, `s138_04_ink`, `s138_05_blueprint`, `s138_06_topographic`, `s138_07_stipple`.
- `gafira-ui`: `s137_06_art_names` cubre los diez medios, sus controles y las paletas.

**Rendimiento medido.** Release, CPU de 20 hilos:

| Tamaño | Tinta | Ilustración | Plano | Curvas | Micropunto |
|---|---|---|---|---|---|
| 576×1024 | 214 ms | 207 ms | 201 ms | 79 ms | 214 ms |
| 1024×576 | 84 ms | 67 ms | 70 ms | 77 ms | 101 ms |

Falta medir 12 MP y la memoria.

**Pendiente.** Prueba del titular (S138-08) y evaluación con fotos de producto, arquitectura y retrato.
