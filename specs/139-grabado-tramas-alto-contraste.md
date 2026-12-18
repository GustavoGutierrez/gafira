# 139 — Grabado, tramas y alto contraste

> **Estado:** in-progress — 2026-12-18 — implementación en `feat/139-grabado-tramas`.

**Propuesta de implementación · Rust + egui · 3 de diciembre de 2026**

Añade cinco efectos raster a **Editar imagen → Estilos de dibujo**. Se apoya en el [spec 137](137-efectos-artisticos-foto.md) para la integración y en el [spec 138](138-linea-arquitectura-micropunto.md), **Línea técnica, arquitectura y micropunto**, para contornos, geometría, alfa y rasterización. Grabado calcográfico completa, junto con Tinta arquitectónica y Micropunto técnico, el grupo inicial propuesto.

## 1. Efectos y controles

| Identificador persistente | Nombre ES / EN | Resultado y controles visibles además de Intensidad |
|---|---|---|
| artistic.engraving | Grabado calcográfico / Engraving | Rayado curvo que sigue volúmenes y se cruza en sombras. **Densidad**, **Grosor**, **Cruce**. |
| artistic.scratchboard | Papel raspado / Scratchboard | Líneas blancas talladas sobre negro y reflejos selectivos. **Luz**, **Raspado**, **Contraste**. |
| artistic.woodcut | Xilografía / Woodcut | Masas binarias, cortes blancos gruesos y borde ligeramente irregular. **Negros**, **Talla**, **Textura**. |
| artistic.editorial_halftone | Semitono editorial / Editorial Halftone | Retícula regular y puntos de área variable, con apariencia de impresión. **Tamaño de celda**, **Ángulo**, **Contraste**. |
| artistic.noir_ink | Tinta de cómic noir / Noir Comic Ink | Sombras negras agrupadas, siluetas marcadas y reflejos recortados. **Sombras**, **Detalle**, **Grosor**. |

Aplicar a fotos con el flujo existente. Reusar los controles, la vista previa, la comparación si ya existe y un solo paso de deshacer por arrastre completado. Mantener los parámetros y la semilla por objeto. El bitmap fuente y su alfa se conservan. Estas recetas describen la apariencia de impresión y tinta dentro de una imagen raster.

## 2. Primitivas compartidas

**Imagen y espacio.** Decodificar y aplicar EXIF/ICC por la vía existente. RGB lineal para composición, L perceptual de Oklab para análisis y alfa original para máscara de salida. Ponderar filtros de vecindad por alfa tanto al suavizar como al calcular gradientes y excluir posiciones sin soporte válido. Usar coordenadas fuente fijas y distancias en px de una imagen de lado mayor 1600 px. Escalar a la resolución de render. Conservar fase y semilla al cambiar zoom y recorte.

**Notación.** sat(z)=clamp(z,0,1). S(lo,hi,z)=t²(3−2t), con t=sat((z−lo)/(hi−lo)) y hi>lo. Gσ normalizada y separable, ⊛ filtrado. Sea Ls la base de detalle (bilateral suave o gaussiana ponderada por alfa de σ≈0.7–1.4); B la base de masas (bilateral multiescala de radio visual 5–18). Sea D=1−B y E una máscara de contorno en dos escalas del motor compartido. Usar mix(P,T,a) en RGB lineal con P papel, T tinta, a cobertura; usar el mismo convenio de alfa recto/premultiplicado del editor. Para intensidad 0 devolver el original de forma exacta; para otros valores mezclar en RGB lineal antes de cuantizar.

**Orientación.** Con gradientes de Ls calcular Jxx=Gρ⊛Lx², Jxy=Gρ⊛(LxLy), Jyy=Gρ⊛Ly², ρ≈2–5. La tangente es θ=0.5·atan2(2Jxy,Jxx−Jyy)+π/2. Con autovalores λ1≥λ2, usar peso de confianza c=(λ1−λ2)/(λ1+λ2+ε) multiplicado por un término de energía S(e0,e1,λ1+λ2). Calibrar e0/e1 con una imagen uniforme, rampas y fotos con ruido. Interpolar la orientación axial por el vector (cos2θ,sin2θ) y mezclar con el ángulo base cuando baje la confianza. Si la norma resultante es casi cero, usar ángulo base. [Kang, Lee y Chui, flujo de contornos](https://www.umsl.edu/~kangh/Papers/kang_npar07_hi.pdf)

**Trazado, antialias y ruido.** Al rasterizar polilíneas usar cápsulas/path con cobertura por área, o aproximar mediante distancia al segmento para anchos cercanos a un píxel. Unir tramos del mismo trazo con cobertura máxima o unión geométrica. Para estructuras que resultan subpíxel, integrar cobertura o promediar de forma espacial de la fuente hacia el destino; evitar que desaparezca el tono al hacer zoom. Usar hash estable de coordenadas, id, semilla y octava para ruido procedural interpolado. Evitar ruido independiente por píxel si el resultado deba parecer tinta o talla.

## 3. Grabado calcográfico

**Apariencia.** Una familia de líneas finas y largas en tonos medios, dos o tres familias en sombras. La dirección se curva con la imagen y los contornos finos refuerzan detalles selectivos. El papel debe verse entre las líneas. El enfoque se inspira en coherencia del flujo y en mapas de rayado tonal; aquí las trayectorias parten de la foto 2D.

### 3.1. Construir un campo de líneas

Para capa j usar la dirección θ_j=θ+δ_j, con arranque δ=[0°,50°,−45°]. Trazar desde semillas fijas, no desde un generador dependiente del orden de hilos. Para cada capa usar una rejilla auxiliar y un mapa de proximidad. Recorrer candidatos de semilla en orden determinista; sólo sembrar si la distancia a un trazo existente supera ≈0.8·s_j. Tras un primer recorrido, sondear huecos válidos y rellenar los que superen el límite de cobertura local. Si el perfil requiere una variante rápida, rasterizar rayado de tramos rectos por campo local con fase compartida o usar el mismo trazado con paso de análisis mayor.

**Integración por punto medio, en ambas direcciones:**

~~~text
v0 = orientar_signo(tangente(q), dirección_anterior)
vm = orientar_signo(tangente(q + 0.5·h·v0), v0)
q_siguiente = q + h·vm
~~~

h inicial 0.65–1 px. Cambiar el signo de un vector si su producto escalar con la dirección previa es negativo. Seguir hasta alcanzar longitud límite (arranque 25–75 px por lado), salir de la foto, entrar en alfa inválido, acercarse a un tramo no adyacente de la misma capa o cruzar un borde cuya fuerza y diferencia de B superen umbrales. Proteger de bucles midiendo distancia al historial fuera de los últimos pasos. Enmascarar y difuminar los extremos en 2–4 px, sin cortar toda la línea si falta sombra en un intervalo breve. Guardar trayectorias o máscaras con id de capa para reutilizar al mover **Cruce**.

### 3.2. Tono y composición

~~~text
a_objetivo = 0.76 · S(0.09,0.92,D)^1.15
a1 = min(0.32, a_objetivo)
a_restante = sat((a_objetivo−a1) / max(1−a1, ε))
a2_base = min(0.42, a_restante)
a3_base = sat((a_restante−a2_base) / max(1−a2_base, ε))
a2 = a2_base · k_cruce
a3 = a3_base · k_cruce
w_j = clamp(s_j·a_j, w_min, w_max)
op_j = min(1, s_j·a_j / max(w_j, ε))
~~~

s_j es la separación nominal de líneas (4–7 px inicialmente). w_j y op_j controlan ancho y opacidad del trazo en cada muestra. Con distribución uniforme, el promedio de cobertura de una capa se aproxima por w_j/s_j·op_j. Ajustar el resultado medido con rampas porque la orientación y el antialias alteran la cobertura real. Si a_j=0, omitir el tramo; suavizar cambios de ancho. La capa 2 o 3 se abre al llenar el presupuesto de la anterior, por lo que las luces quedan sin rayado cruzado. Combinar primero las capas con cobertura conjunta y después añadir una pequeña contribución de E (arranque 0.1–0.25·E, según preset). **Densidad** cambia la curva de a_objetivo y opcionalmente la separación; **Grosor** cambia w con compensación de opacidad antes de recortar. **Cruce** escala las dos familias secundarias de 0 a 1, con valor inicial de 1. Al bajarlo se aclara la sombra afectada; el control Densidad permite oscurecerla de nuevo. [Praun et al., *Real-Time Hatching*](https://gfx.cs.princeton.edu/pubs/Praun_2001_RH/) · [Hertzmann y Zorin, *Illustrating Smooth Surfaces*](https://mrl.cs.nyu.edu/publications/illustrating-smooth/)

**Pruebas.** Rampa de gris con incremento monótono de tinta, escena de esfera y rostro con trazo que se curva en el borde y luces reservadas, y detección de huecos o bandas por mala siembra. Comparar la tinta media en parches contra a_objetivo; criterio provisional error absoluto ≤0.08 con margen para la calibración. Comprobar que los recortes conservan las trayectorias.

## 4. Papel raspado

**Apariencia.** Base negra, trazos de raspado blancos de grosor irregular y un número reducido de grandes luces. El brillo emerge principalmente de cortes orientados, con zonas negras continuas.

1. Definir luz base U=S(0.22,0.92,B)^γ, γ≈1.25. Para líneas de luz usar Rσ=max(Gσ⊛Ls−G(1.6σ)⊛Ls,0); toma respuesta del lado claro. Combinar σ≈0.7 y 1.4 por máximo ponderado, y remapear con S sobre [0.006,0.035] como arranque. Si una línea produce doble halo, localizar un máximo en dirección normal o aplicar el detector de crestas al lado claro. [Winnemöller et al., XDoG y bordes negativos](https://www.cs.princeton.edu/courses/archive/spring16/cos426/papers/Winnemoeller12.pdf)
2. Reusar el campo orientado y trayectorias del grabado con una familia base. Generar rayas más cortas (12–40 px), ancho 0.45–1.4 px y espaciamiento 3–8 px. Modular ancho y cobertura por K=0.65+0.35·n, con n de coordenadas fuente de aspecto fibroso. Variar longitud con semilla global. H es la cobertura rasterizada de raspado.
3. Usar un mapa de luz sólida reservado para los mayores brillos, y una máscara de raspado regulada por U. Ejemplo, coberturas blancas que se unen sobre tinta negra:

~~~text
rayas = k_raspado · S(0.18,0.82,U) · H · K
borde = k_luz · S(0.08,0.50,U) · R
brillo = 0.90 · S(0.72,0.98,U)
a_luz = 1 − (1−rayas)·(1−borde)·(1−brillo)
C = mix(negro, papel_claro, a_luz)
~~~

**Contraste** modifica γ y los umbrales del brillo, respetando el orden. **Luz** ajusta borde brillante y reflejos dentro de rangos seguros; el ajuste de mayor luz puede adelantar el umbral de brillo. **Raspado** regula la máscara de rayas. Para una foto en clave alta exigir que permanezcan zonas de base negra en sombras reales, ajustando umbrales a un rango robusto de luminancia si el preset necesita esa opción; desactivar normalización con una imagen uniforme.

**Pruebas.** Retrato iluminado de lado y gato de pelo claro sobre fondo oscuro. Verificar sombras negras continuas, rayas visibles y control de halos. En el escalón claro/oscuro, R debe responder del lado claro. Con una foto uniforme negra el resultado del preset por defecto es negro.

## 5. Xilografía

**Apariencia.** Tinta negra en masas, luces que parecen cortes gruesos de gubia y bordes con ligera irregularidad de impresión. Mantener aspecto mayoritariamente binario, con antialias en límites.

1. Calcular D=1−B. Desplazar la consulta tonal por un campo de ruido de baja frecuencia d_xy=amp·(2n−1) por componente (semillas independientes), amp inicial 0.5–1.5 px. Atenuar desplazamiento en contornos fuertes para preservar identidad y letras. Muestrear con alfa válido. Agregar un sesgo pequeño de textura ξ=k_textura·(n_grano−0.5), con amplitud inicial ≤0.07 en oscuridad y grano correlacionado. Crear la máscara impresa A_tinta=S(t−δ,t+δ,D(p+d_xy)+ξ), con t≈0.50–0.58 ajustado por **Negros** y δ≈0.01–0.035 de arranque. Para convertir el umbral a cobertura de borde más estable al cambiar resolución, estimar δ local desde el gradiente de D por píxel de destino y acotarla.
2. Generar cortes siguiendo el campo de tangentes y una orientación secundaria opcional. Usar trazos de ancho inicial 1.4–5 px, largo 15–55 px y separación 8–18 px; ajustar anchura suavemente en los extremos. Mantener una pequeña desviación correlacionada a lo largo de la tangente y espaciado irregular. Construir una máscara de corte C_corte, sobre todo en sombras medias y debajo de luces cercanas: c=k_talla·C_corte·S(0.37,0.58,D)·(1−0.85·S(0.73,0.95,D)). Los negros profundos conservan islas compactas.
3. Final de tinta a=A_tinta·(1−c). Renderizar bordes suaves por cobertura, manteniendo núcleo de trazos anchos opaco. Si se añade grano de papel, aplicarlo sólo a variaciones de impresión tenues y perder octavas con la reducción. La referencia XDoG presenta xilografía basada en distorsión y bordes negativos; esta receta implementa sus propias máscaras de talla y depósito. [Winnemöller et al., sección de xilografía](https://www.cs.princeton.edu/courses/archive/spring16/cos426/papers/Winnemoeller12.pdf)

**Pruebas.** Fotografía de árboles, edificio y rostro en perfiles. Comparar núcleos blancos/negros del preset contra una simple binarización: deben existir cortes largos, bordes controlados y masas negras continuas. Probar que aumentar **Talla** aumenta el aire en las sombras medias sin abrir de forma indiscriminada el negro profundo.

## 6. Semitono editorial

**Apariencia.** Retícula periódica con punto que crece en sombra. El punto puede unirse con vecinos en tonos oscuros hasta dejar pequeñas reservas blancas. A diferencia de micropunto, el espaciamiento es fijo y el tono controla principalmente el área del punto.

1. Preintegrar la oscuridad por huella de celda. En foto rotada, Q=R(−θ)(p−p0)/s, con centro de fase p0 fijo en coordenadas fuente. Para cada celda i,j tomar D_c en su centro mediante filtro de área aproximado o promedio de muestras estratificadas que cubren la celda; considerar sólo pesos de alfa válidos. Una integral por ejes sirve para θ=0; para retícula rotada, usar muestreo 4×4 o un nivel de pirámide adecuado con validación en bordes. s de 5–18 px, θ inicial 45°. Tono objetivo q=S(t_lo,t_hi,D_c) con t_lo≈0.03 y t_hi≈0.97.
2. Construir una función de punto en celda centrada, u=fract(Qx)−0.5, v=fract(Qy)−0.5. Para una trama circular usar f=u²+v². Precalcular la CDF de área H(z)=área{(u,v) dentro de la celda: f≤z} sobre [-0.5,0.5]² mediante tabla de 256–1024 niveles o ranking fino por muestras uniformes. La tinta se activa si H(f)≤q, con ramas explícitas q≤0 o q≥1 para extremos. Esto conserva la cobertura media incluso cuando círculos altos se encuentran en bordes y dejan huecos en esquinas. Como comprobación analítica, para q≤π/4 el radio ideal en píxeles es r=s·sqrt(q/π) mientras el disco no recorta el lado del cuadrado. Para un preset de punto cuadrado redondeado, usar f=|u|^p+|v|^p, p>2, con tabla propia.
3. En render final estimar cobertura por submuestras que entren a celdas vecinas si lo requiere la huella del píxel. Cuando s sea de pocos píxeles de destino, ponderar hacia q interpolado o usar niveles mip del bitmap de cobertura conservando la media; evita parpadeo y moiré. Precomputar q por celda en una malla única en coordenadas foto. Rotar con seno/coseno precalculados. Componer papel y tinta en RGB lineal. [Ulichney, *Digital Halftoning*](https://mitpress.mit.edu/9780262526470/digital-halftoning/)

**Pruebas.** Parches q=0, 0.10, 0.25, 0.50, 0.75, 0.90 y 1. Medir la media en celdas completas; objetivo error ≤0.025 con muestras suficientes. Revisar retícula a 0°, 45° y tras recorte. Probar reducción a 50 % y 25 % y confirmar conservación tonal y fase. Para transparencias, comprobar bordes de PNG con la retícula recortada por alfa.

## 7. Tinta de cómic noir

**Apariencia.** Siluetas marcadas, grandes sombras opacas y pocas luces gráficas. Alta lectura a tamaño pequeño. Presentar el contorno expresivo sin un borde grueso alrededor de cada textura fina.

1. Extraer B con suavizado de masas. Como suavizado adicional de máscaras, usar apertura/cierre de radio 1–3 px cuando haga falta quitar islas y cerrar huecos de sombra. Sobre D, construir semillas S_fuerte={D≥t_alto} y dominio S_suave={D≥t_bajo}, con arranque t_alto=0.66 y t_bajo=0.50. Propagar por vecinos dentro de S_suave para generar masas conectadas a una sombra firme. Conservar alfa válido y frenar paso si una transición local fuerte de claridad sugiere dos regiones. El control **Sombras** mueve ambos umbrales conservando separación. Si la máscara es vacía, usar las líneas y el papel como salida válida.
2. Contorno exterior y persistente: usar DoG fino y grueso o los caminos estructurales del motor común. Como arranque E_silueta=max(0.8·E_gruesa,0.55·E_fina·I_estructura), con I_estructura en [0,1] derivado de persistencia y longitud de §3 de la especificación 1. Ajustar fuerza fina con **Detalle**; para **Grosor** rasterizar las cadenas de más peso con 1.3–2.8 px. Unir contorno de transición interna a la masa según a_negro = 1−(1−a_masa)(1−E_silueta). Evitar despegar del objeto los contornos al dilatar: realizar el ensanchado con cobertura y dirección de la máscara ya existente.
3. Reservar brillos compactos cerca de sombras importantes. Sea H0=S(0.78,0.96,Ls), y W=S(0.08,0.60,G4⊛a_masa). H=H0·W·k_brillo. Para moderar ruido se puede eliminar componentes H muy pequeños sin borrar brillos válidos de ojos o metal durante ajuste visual. Aplicar reserva mediante a=a_negro·(1−H). Opcional en el preset Noir suave: gris de papel de cobertura máxima 0.12 en sombras periféricas, manteniendo el look blanco y negro. La primera versión puede ofrecer un solo preset negro sólido.
4. Rasterizar máscaras binarias a escala de análisis adecuada y filtrar coberturas al destino para conservar contornos. Si el contraste depende de un histograma adaptativo, excluir alfa bajo y evitar reajuste con cada recorte. [Canny, histéresis para bordes](https://pubmed.ncbi.nlm.nih.gov/21869365/) · [Winnemöller et al., abstracción por DoG](https://doi.org/10.1016/j.cag.2012.03.004)

**Pruebas.** Ciudad nocturna, retrato con una sola luz y producto cromado. A tamaño de miniatura el sujeto debe ser reconocible y los negros quedar agrupados. En un fixture de sombras aisladas, una región bajo t_alto sin conexión válida permanece fuera; una sombra suave conectada a una semilla puede entrar. Revisar blancos recortados junto a negros y ausencia de contornos dobles.

## 8. Integración, rendimiento y validación

| Trabajo | Ruta Rust propuesta |
|---|---|
| Capas compartidas | Cachear Ls, B, J y caminos por revisión de foto, escala de análisis y versión. Separar los parámetros que afectan la etapa cara de los que sólo mezclan, densifican o ensanchan. |
| Trazos | Sembrar e integrar en análisis con orden estable. Balancear raster por bloques en paralelo usando índice espacial y memoria temporal acotada. Usar Vec compactos para vértices y atributos; simplificar sólo donde la cobertura conserve el trazo. |
| Tramas y masas | Semitono precomputado por celda y mapa de rangos de área. Noir con histéresis/componentes globales o en lotes con fusión entre fronteras; procesar máscara como u8 cuando la etapa lo permita. Xilografía con ruido de campo y consulta local con halo suficiente. |
| Vista previa y exportación | Worker cancelable. No publicar resultados de revisiones viejas. Trazo/retícula/ruido anclados al origen. Con fases o geometría global, calcular el estado global antes de generar los bloques. Tomar en cuenta halo de suavizado, desplazamiento, huella de celda y raster. |
| Proyecto | Guardar id, versión, semilla y valores normalizados. Restaurar resultados equivalentes en un mismo backend. Reusar para deshacer, reapertura y previsualización el formato de efectos existente. |

Medir en release y CPU i7‑12700H. Metas iniciales de p95: preview de 1024 px ≤350 ms, mezcla de intensidad con caché ≤50 ms, CPU núcleo 12 MP ≤3 s, memoria adicional ≤256 MiB. Son objetivos de prototipo, pendientes de verificación. Registrar por separado análisis, raster, staging y exportación, y coste de recalcular cada control. Para Grabado y Papel raspado priorizar el cache de trayectorias; medir si conviene previsualizar con integración de menor resolución.

**Criterios comunes.** Probar RGB, RGBA, un píxel de tamaño, planos uniformes, rampas, sombras finas, escalones y fotos con fuerte compresión. A=original, intensidad cero exacta, procesamiento cancelable, misma salida a partir de la misma semilla para el mismo backend. Comparar mosaico y monolítico con fixtures que cruzen bordes de bloque. Comparar preview con reducción del exportado. Además del aspecto de cada efecto, evaluar que una persona pueda distinguir rayado curvo, rayado blanco, talla gruesa, retícula periódica y masas noir sobre la misma foto.

**Procedencia.** La implementación propuesta usa matemática pública descrita en las referencias, código propio, máscaras y texturas procedurales. Verificar licencias y dependencias antes de distribuir recursos de terceros; ejecutar la revisión territorial de patentes correspondiente al código decidido, como en la especificación base. Acceso público de un paper y permiso de reutilizar su código o sus figuras son conceptos distintos.

## 9. Requisitos y criterios verificables

| ID | Requisito | Evidencia |
|---|---|---|
| S139-01 | El modelo guarda los cinco medios nuevos con su nombre (`engraving`, `scratchboard`, `woodcut`, `editorialHalftone`, `noirInk`) y tres controles 0–100, después de los del spec 138 | `gafira-doc` `s139_01_*` |
| S139-02 | Contrato común: intensidad 0 devuelve la entrada, alfa conservado, RGB 0 donde A=0, misma semilla misma salida, 1×1 sin fallo; un campo blanco queda como papel y, en Papel raspado, un campo negro queda negro | `gafira-raster/tests/print_art.rs` `s139_02_*` |
| S139-03 | Grabado: la tinta media de cada tono queda a ≤0,08 de a_objetivo, crece con la oscuridad y es nula en las luces; Cruce 0 quita las familias cruzadas; las líneas siguen la dirección de la imagen | `s139_03_*` |
| S139-04 | Papel raspado: negro en las sombras, blanco en las luces, rayas blancas en los medios tonos; Luz aclara | `s139_04_*` |
| S139-05 | Xilografía: imagen casi binaria; Talla abre las sombras medias y apenas el negro profundo, que sigue negro | `s139_05_*` |
| S139-06 | Semitono: la tinta de cada gris plano queda a ≤0,03 de q; a 0° un punto por celda; la retícula conserva su lugar al recortar | `s139_06_*` |
| S139-07 | Tinta noir: una sombra suave unida a una profunda entra en la masa y una aislada no; una luz pequeña dentro del negro se conserva | `s139_07_*` |
| S139-08 | Panel: los cinco medios con su nombre, su miniatura y sus tres controles en los dos idiomas, en «Estilos de dibujo» | `gafira-ui` `s137_06_art_names` y prueba del titular |

## 10. Implementación y evidencia

**Dónde vive.**

- **Modelo:** cinco variantes nuevas de `ImageArtMedium`. Se guardan con el formato existente de `ImageArt`, por el nombre de la variante, no con `artistic.*`. Los tres controles reutilizan `primary`, `secondary` y `grain`:
  - Grabado: Densidad, Grosor, Cruce.
  - Papel raspado: Luz, Raspado, Contraste.
  - Xilografía: Negros, Talla, Textura.
  - Semitono: Tamaño de celda, Ángulo, Contraste.
  - Tinta noir: Sombras, Detalle, Grosor.
- **Recetas** (`gafira-raster/src/look/art/print.rs`): trazado de líneas equiespaciadas a lo largo del flujo, las cinco recetas y el área exacta del punto del semitono. `lines.rs` suma `draw_marks`, trazos de grosor y opacidad variables a lo largo de la línea.
- **Panel:** las cinco miniaturas nuevas en «Estilos de dibujo», con sus ajustes debajo, como los de los specs 137 y 138.

**Decisiones y desviaciones.**

- **Líneas.** Las semillas salen de una rejilla anclada a la foto, a un tercio de la separación y con desplazamiento por hash, recorrida en orden fijo. Una semilla se acepta a más de 0,8·s de las líneas trazadas, y una línea se detiene a 0,5·s de otra o de sí misma. La rejilla densa de candidatos cubre los huecos, así que no hay segunda pasada de relleno.
- **Tono del grabado.** El ancho y la opacidad de cada punto usan la separación medida de las líneas trazadas (su longitud por área, con gaussiana de 1,5·s), no la nominal. Así la cobertura sigue a a_objetivo aunque las líneas se junten o se abran al curvarse.
- **Controles del grabado.**
  - Cruce: k_cruce = 2·Cruce; el valor inicial (50) da 1.
  - Densidad: multiplica D por 0,8–1,2 y lleva la separación de 6,5 a 4,5 px de referencia; el valor inicial da la curva de §3.2.
  - Grosor: hasta 50 adelgaza la línea más fina (0,25–0,6 px); por encima ensancha hasta 1,8× y aclara para mantener el tono. Con el valor inicial la línea es negra.
- **Extremos y bordes.** Los extremos bajan al 35 % de opacidad en 3 px de referencia. Una línea se corta en contornos fuertes (E > 0,85). El aporte de E es 0,25.
- **Separación por debajo de 2,5 px** (miniaturas): se pinta el tono sin líneas, para que no desaparezca.
- **Papel raspado.**
  - Luz lleva el umbral del brillo de 0,92 a 0,52 (0,72 por defecto) y k_luz de 0,3 a 1,2.
  - Raspado lleva la separación de 7 a 4 px y la cantidad de 0,35 a 1,3.
  - Contraste lleva γ de 0,9 a 1,6 y mueve el umbral del brillo ±0,05.
  - Cada raya es más ancha en el centro que en los extremos.
- **Xilografía.**
  - D = 1 − mix(B, Ls, 0,4) y contornos trazados (spec 138 §2.1) que quedan negros, de 1,6 px. Con D = 1 − B la cara de un retrato quedaba como una mancha sin rasgos.
  - δ = clamp(0,8·|∇D| por píxel, 0,002, 0,035): un piso más bajo que el 0,01 del spec, para que una rampa suave imprima un borde nítido y no una franja gris.
  - Talla 0 no corta. Talla lleva la separación de 16 a 9 px y el ancho de 1,4 a 4 px.
  - La protección del negro profundo es la del spec (1 − 0,85·S), que deja una talla tenue en las masas y distingue la xilografía de la tinta noir.
- **Semitono.**
  - Celda de 5 a 18 px (11,5 por defecto); ángulo de 0 a 90° (45° por defecto).
  - Contraste es una ganancia 2^(2·(c − 0,5)) alrededor de 0,5; el valor inicial no la cambia.
  - D sale de Ls. El área del disco recortado en la celda se calcula de forma exacta y se invierte por bisección, en lugar de una tabla.
  - Cada píxel se muestrea con 4 × 4 submuestras. Con celdas de menos de 2–4 px se mezcla hacia el tono medio de la celda.
- **Tinta noir.**
  - Sombras mueve los dos umbrales ±0,12.
  - La propagación usa 4 vecinos y se frena cuando |ΔLs| > 0,15 entre vecinos.
  - El borde de la masa se suaviza con una gaussiana de 0,6 px; no se aplican apertura ni cierre.
  - Los contornos son los trazados del spec 138, de 1,3 a 2,8 px.
- **Recortes.** El semitono es exacto al recortar. Las líneas trazadas y la propagación noir dependen del borde del recorte, así que cerca de él cambian.
- **Rendimiento** (release, i7-12700H, fotos de 0,6–1 MP):
  - Grabado: 450–830 ms.
  - Tinta noir: 210–480 ms.
  - Xilografía: 240–490 ms.
  - Papel raspado: 180–350 ms.
  - Semitono: 40–90 ms.

  Grabado, noir y xilografía superan la meta de 350 ms.
- **Pendiente:**
  - Caché de trayectorias, para que mover Cruce o Intensidad no vuelva a trazar.
  - Trazado en paralelo.
  - Preset «Noir suave».
  - Prueba del titular.

**Pruebas.**

- `gafira-doc`: `s139_01_print_media`.
- `gafira-raster/tests/print_art.rs`: `s139_02_contract`, `s139_03_engraving`, `s139_04_scratchboard`, `s139_05_woodcut`, `s139_06_halftone`, `s139_07_noir`.
- `gafira-ui`: `s137_06_art_names`, ahora con los quince medios.
