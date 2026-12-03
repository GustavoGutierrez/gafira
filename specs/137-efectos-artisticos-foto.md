# 137 — Efectos artísticos para fotos

> **Estado:** in-progress — 2026-12-03 — implementación en `feat/137-efectos-artisticos-foto`.

**Especificación técnica propuesta · 3 de diciembre de 2026**  
**Plataforma:** escritorio, Rust y egui. **Entrada:** imágenes bitmap estáticas.

## 1. Producto y experiencia de uso

Añadir **Efectos artísticos** (*Artistic effects*) a **Editar imagen**, en el flujo existente para fotos. Ofrecer **Grafito** (*Graphite*), **Lápiz de color** (*Colored pencil*), **Acuarela** (*Watercolor*) y **Carboncillo** (*Charcoal*). Dentro de Grafito, incluir **Esbozo** (*Sketch*) y **Sombreado** (*Shaded*). Los cuatro medios deben distinguirse tanto en una composición para redes como al ver la imagen al 100 %.

Reutilizar controles, miniaturas, comparación con el original si ya existe, deshacer y exportación de Gafira. Conservar el original, el alfa, el recorte y la transformación del objeto. Guardar los parámetros por foto y agrupar cada arrastre de control en una sola edición. Aplicar el efecto en el punto del pipeline de ajustes bitmap que use el editor. Mantener la textura anclada a las coordenadas de la foto cuando el objeto se mueva o se recorte.

| Efecto | Apariencia objetivo | Controles además de Intensidad |
|---|---|---|
| Grafito | Líneas finas selectivas, sombreado orientado, rayado cruzado en sombras y luces de papel | Trazo, Sombreado, Grano |
| Lápiz de color | Pigmento entreverado con papel, rayado cromático y contornos del color local | Color, Trazo, Grano |
| Acuarela | Lavados translúcidos, reservas de papel, bordes suaves y acumulación localizada | Lavado, Bordes, Grano |
| Carboncillo | Negros mates, manchas y trazos amplios, difuminado y luces levantadas | Contraste, Difuminado, Grano |

## 2. Literatura y decisiones

| Investigación pública | Qué aporta | Cómo se aplica |
|---|---|---|
| Lu, Xu y Jia (2012), *Combining Sketch and Tone for Pencil Drawing Production* | Separa trazo y tono; modela la distribución tonal y la textura de lápiz | Máscaras independientes, curvas propias y papel procedural; prescindir inicialmente de la optimización tonal iterativa del paper. [Artículo y PDF](https://diglib.eg.org/items/a5ae8570-62a0-4afa-820f-194888f84c73) |
| Marr y Hildreth (1980); Winnemöller, Kyprianidis y Olsen (2012); Kang, Lee y Chui (2007) | Detección multiescala, umbral suave XDoG y filtros de líneas guiados por el flujo de bordes | DoG normalizado y tensor de estructura como base; XDoG/FDoG como variantes de comparación. [Marr–Hildreth](https://doi.org/10.1098/RSPB.1980.0020) · [XDoG](https://www.cs.princeton.edu/courses/archive/spring16/cos426/papers/Winnemoeller12.pdf) · [Coherent Line Drawing](https://www.umsl.edu/~kangh/Papers/kang_npar07_hi.pdf) |
| Cabral y Leedom (1993); Mao et al. (2002) | La convolución integral de línea (LIC) transforma ruido en trazos orientados; Mao la aplica a dibujos de lápiz desde imágenes 2D | LIC corto para rayado, modulado por el mapa de sombras. [LIC](https://cgl.ethz.ch/teaching/scivis_common/Literature/CabralLeedom93.pdf) · [Mao et al.](https://www.jstage.jst.go.jp/article/artsci/1/3/1_3_147/_article) |
| Sousa y Buchanan (1999); The Met | El trabajo de grafito estudia punta, presión y papel en modelos 3D. El carboncillo se caracteriza por partículas más gruesas, difuminado y facilidad para levantar material | Usar ambas fuentes como referencias de material. El modelo de carboncillo de esta especificación es una aproximación 2D propia. [Grafito](https://ires.cpsc.ucalgary.ca/publ/papers/1999/refs/Costa%20Sousa%20%26%20Buchanan%20%2799a.pdf) · [Técnica del carboncillo](https://www.metmuseum.org/pt/perspectives/materials-and-techniques-drawing-charcoal) |
| Gao et al. (2018), *PencilArt*; Wang et al. (2023), *Feature-preserving color pencil drawings from photographs* | Estudian el lápiz cromático. Wang aborda el aclarado, la saturación en función de la claridad y el color del contorno | Curvas propias en Oklab y pigmento del entorno local para preservar el color del objeto. [PencilArt](https://doi.org/10.1111/cgf.13334) · [Wang et al.](https://doi.org/10.1007/s41095-022-0320-6) |
| Bousseau et al. (2006); Curtis et al. (1997) | Bousseau combina abstracción de color y efectos de lavis. Curtis simula flujo de agua, depósito y veladuras con Kubelka–Munk | Lavado y depósito procedural para CPU. La simulación de fluidos y las capas de pigmentos calibrados son opciones de investigación, con mayor coste. [Bousseau](https://doi.org/10.1145/1124728.1124751) · [Curtis, PDF y proyecto](https://otherthings.com/uw/watercolor/) |
| Tomasi y Manduchi (1998); He, Sun y Tang (2010/2013); Kyprianidis et al. (2009) | Bilateral, filtro guiado y Kuwahara anisótropo para preservar bordes con distinto comportamiento y coste | Bilateral sobre pirámide en la primera versión; comparar filtro guiado y Kuwahara anisótropo si las masas quedan demasiado planas o caras. [Bilateral](https://doi.org/10.1109/ICCV.1998.710815) · [Filtro guiado](https://doi.org/10.1109/TPAMI.2012.213) · [Kuwahara](https://www.kyprianidis.com/p/pg2009/index.html) |

Las fórmulas de composición, los parámetros iniciales y la arquitectura siguientes son propuestas para Gafira. Calibrar con fotos antes de convertir los valores en defaults de producto.

## 3. Pipeline bitmap

### 3.1. Color, alfa y escala

1. Reutilizar el decodificador y el manejo de color de Gafira; aplicar orientación EXIF una sola vez. Usar el perfil ICC de origen cuando el pipeline lo admita. Para sRGB, convertir cada canal codificado s a RGB lineal con s/12.92 cuando s ≤ 0.04045, y ((s+0.055)/1.055)^2.4 en el resto. Procesar en flotantes. Convertir al formato de trabajo o salida del editor y cuantizar al final.
2. Mantener RGB recto C y alfa A. En filtros lineales de vecindad calcular (G * (A·C))/max(G * A, ε); en filtros no lineales multiplicar los pesos de muestras por su alfa y normalizar. Si el peso total es insignificante, omitir el dato del análisis. Calcular derivadas sólo con vecinos válidos o ponderados para evitar contornos en los límites transparentes. Redimensionar RGBA en premultiplicado lineal y recuperar RGB recto cuando hay cobertura. La salida conserva el alfa original; RGB cero en A=0, salvo el retorno directo para intensidad cero.
3. Usar L de Oklab para claridad perceptual. Si se necesita luminancia lineal, Y = 0.2126R + 0.7152G + 0.0722B para primarios sRGB. Calcular color con Oklab y convertir a RGB lineal antes de mezclar. Para colores fuera de gamut, reducir el croma con L y matiz fijos hasta entrar en sRGB, usando una rutina existente o búsqueda binaria acotada. [W3C CSS Color 4](https://www.w3.org/TR/css-color-4/)
4. Definir radios y longitudes en px sobre una referencia de 1600 px de lado mayor. Reescalar por resolución de cálculo y muestrear trazos subpíxel con antialiasing. En preview y exportación usar la misma semilla y la misma transformación desde coordenadas de origen. Atenuar o descartar las octavas de papel más finas que el muestreo permita.

### 3.2. Primitivas reutilizables

Convenciones: sat(x) recorta a [0,1]. S(lo,hi,x) es smoothstep con t = sat((x−lo)/(hi−lo)) y salida t²(3−2t). Gσ es una gaussiana separable normalizada truncada a ceil(3σ). Reflejar muestras en los límites reales de la imagen, incluyendo un caso trivial para ejes de longitud 1. Usar ε positivo para divisiones y logaritmos.

**Base suave con bordes.** Filtrar p en un vecindario con pesos espacial y cromático separados. Para monocromo usar I=L. Para color usar I=(L,a,b) y los mismos pesos para los tres canales; un filtro guiado sólo por L puede mezclar colores casi isoluminantes.

~~~text
w(x,y) = A(y) · exp(-||x-y||²/(2σs²) - ||I(x)-I(y)||²/(2σr²))
B[p](x) = Σ w(x,y)·p(y) / max(Σ w(x,y), ε)
~~~

Arranque: σs de 2–4 px y σr entre 0.045 y 0.10 para la base fina. Para masas amplias (radio visual de 8–24 px), ejecutar en media o un cuarto de resolución. Si al reconstruir aparece sangrado en límites fuertes, recuperar la definición con interpolación ponderada por color de la foto original. El filtro guiado escalar comparativo usa m = cov(I,p)/(var(I)+εg), b = media(p) − m·media(I), q = media(m)·I + media(b). Las medias de caja pueden calcularse con sumas deslizantes en O(N); para transparencia, ponderar medias por alfa y excluir ventanas sin cobertura. [Tomasi y Manduchi](https://doi.org/10.1109/ICCV.1998.710815) · [He, Sun y Tang](https://doi.org/10.1109/TPAMI.2012.213)

**Contorno multiescala.** Obtener Ls de una pasada suave. La respuesta negativa del DoG permite preferir el lado oscuro de una transición. Combinar dos escalas y ajustar umbrales según ruido del corpus y prueba sintética.

~~~text
Dσ = Gσ * Ls − G(k·σ) * Ls
fina = S(0.007, 0.038, max(-Dσ,0))
gruesa = S(0.010, 0.055, max(-D(1.8σ),0))
E = max(0.45·fina, fina·gruesa, 0.75·gruesa)
~~~

Empezar con σ de 0.9 a 1.4 y k=1.6. Probar un DoG de mayor escala para carbón. Una variante comparativa XDoG usa D = Gσ*Ls − τ·G(kσ)*Ls y vuelve la respuesta blanca con T=1 para D ≥ e, o T=1+tanh(φ·(D−e)) para D < e. La máscara negra es 1−T. Ajustar e con τ porque el nivel DC cambia para τ distinto de 1. Para el prototipo FDoG, calcular la diferencia atravesando el borde en dirección normal e integrar la respuesta a lo largo de la tangente. [XDoG](https://www.cs.princeton.edu/courses/archive/spring16/cos426/papers/Winnemoeller12.pdf) · [Coherent Line Drawing](https://www.umsl.edu/~kangh/Papers/kang_npar07_hi.pdf)

**Dirección del trazo.** A partir del gradiente Sobel de Ls, suavizar los productos de derivadas para construir el tensor J: Jxx=Gρ*Lx², Jxy=Gρ*(LxLy), Jyy=Gρ*Ly². La dirección normal es θn=0.5·atan2(2Jxy,Jxx−Jyy) y la tangente θt=θn+π/2. Con autovalores λ1≥λ2, la coherencia es c=(λ1−λ2)/(λ1+λ2+ε). Cuando hay poca energía de gradiente o poca coherencia, mezclar con el ángulo base del preset. Interpolar (cos 2θt, sin 2θt) o los componentes de J para que la ambigüedad de 180° no produzca discontinuidades. Para lápiz de color se pueden sumar tensores ponderados de L,a,b y derivar una máscara cromática E_color de su magnitud, combinada con E.

**Rayado por LIC.** Generar un campo de ruido de valor N con retícula, interpolación y semilla en coordenadas fuente. Para cada píxel x, avanzar en ambas direcciones de la tangente, con paso inicial de ~1 px y 4–8 muestras por lado. Alinear el signo de la tangente con el paso anterior; integrar con punto medio si el campo se curva. Detener en alfa inválido o al cruzar un borde fuerte; renormalizar por los pesos válidos.

~~~text
F(x) = Σ_j w_j·N(r_j) / Σ_j w_j
H1 = S(h_lo,h_hi,1−F)                 # normaliza la densidad del rayado
H2 = mismo operador con otra semilla y ángulo girado 30°–55°
~~~

Los pesos w son positivos y simétricos, por ejemplo triangulares. Calibrar h_lo y h_hi con el histograma LIC de fixtures: promediar más muestras reduce la varianza. Como punto de partida probar [0.46,0.57] y revisar que queden hebras diferenciadas. En vista previa rápida se puede aproximar el tramo curvo con un tramo recto usando la tangente local. [LIC](https://cgl.ethz.ch/teaching/scivis_common/Literature/CabralLeedom93.pdf)

**Papel y depósito.** Crear relieve de papel n_p en [0,1] con 2–3 escalas de ruido interpolado, semillas independientes y frecuencia distinta para rayado y papel. P = P0·[1−g_p(1−n_p)] es el color de papel en RGB lineal. M = 1−g(1−n_p) modula la cobertura de pigmento. Combinar coberturas no negativas y acotadas con a=1−∏(1−a_i), y depositar pigmento R con mix(P,R,a). Aplicar intensidad en RGB lineal con mix(C_original,C_estilizado,intensidad). Con intensidad cero, devolver la entrada sin conversión.

## 4. Recetas por medio

### 4.1. Grafito

Con d=1−Ls y E como máscara de línea, combinar un tono base, dos rayados y el trazo. Dejar las luces en papel y conservar geometría en ojos, nariz, labios y siluetas.

~~~text
a_linea = k_trazo · E · (0.82 + 0.18·M)
a_tono  = k_sombra · 0.32 · S(0.16,0.94,d)^1.35 · M
a_h1    = k_sombra · 0.48 · S(0.18,0.75,d) · H1 · M
a_h2    = k_sombra · 0.35 · S(0.58,0.94,d) · H2 · M
a       = 1 − (1−a_linea)(1−a_tono)(1−a_h1)(1−a_h2)
C       = mix(P, RGB_gris_oscuro, a)
~~~

Arranque con pigmento gris lineal 0.035 por canal. **Esbozo:** k_trazo=0.85, k_sombra=0.22. **Sombreado:** k_trazo=0.72, k_sombra=0.90. Si en follaje o piel aparecen demasiadas líneas, atenuar el DoG fino irregular en el análisis de persistencia sin reducir las líneas coherentes de la silueta. [Lu, Xu y Jia](https://diglib.eg.org/items/a5ae8570-62a0-4afa-820f-194888f84c73)

### 4.2. Lápiz de color

Obtener (Ls,a,b) por bilateral conjunto. Aclarar por L'=Ls+0.12·Ls·(1−Ls). Reducir croma con k_c=sat(0.78−0.18·S(0.48,0.97,Ls)), multiplicando a y b por k_c ajustado por el control **Color**. Sea R la conversión a RGB lineal de ese pigmento local. Usar E_color en bordes cromáticos y obtener su tono del lado del borde que contiene el píxel, preservado por la base bilateral.

~~~text
croma  = sqrt(a²+b²)                  # antes de la reducción
a_base = min(0.90, 0.08 + 0.75·S(0.09,0.85,d) + 0.18·S(0.025,0.18,croma))
a_color = a_base · (0.45 + 0.55·H1) · M
a_borde = k_trazo · max(E,E_color) · 0.50
C       = mix(mix(P,R,a_color), 0.76·R, a_borde)
~~~

Evaluar piel, prendas saturadas y límites rojo–verde de claridad similar. Si se diluyen las sombras al mezclar con papel, aumentar la cobertura en sombras o la densidad de rayado sin incrementar globalmente la saturación. [Wang et al.](https://doi.org/10.1007/s41095-022-0320-6)

### 4.3. Acuarela

Mezclar una base suave fina B_f y una amplia B_g en Oklab mediante el control **Lavado**. Desplazar el punto de muestreo con ruido de baja frecuencia, 0.5–2 px, reduciendo su amplitud cerca de bordes fuertes. En la base desplazada B' calcular reserva con claridad y croma, para mantener lavados claros de color definido. Medir m_e como magnitud del gradiente cromático de B' en unidades de la resolución de referencia.

~~~text
reserva = S(0.78,0.97,L(B')) · (1−S(0.015,0.11,croma(B')))
cobertura = 0.84 · (1−reserva)
C_base = mix(P, convertir_a_RGB_lineal(B'), cobertura)
Ew = S(0.012,0.055,m_e)
interior = S(0.002,0.018,G1.4*L(B') − L(B'))
borde = G0.9 * (Ew · interior)
D = −log(clamp(C_base / max(P,ε), ε, 1))           # por canal
Δ = k_grano·(n_p−0.5)·cobertura + k_borde·borde
C = sat(C_base · exp(−D·Δ))
~~~

El depósito aumenta cerca del lado oscuro del borde. El grano modula las zonas con pigmento y deja las reservas casi limpias. Arranque k_grano≤0.4 y k_borde≤0.65. Revisar halos y evitar anillos de igual fuerza alrededor de cada objeto. Esta aproximación de densidad óptica RGB permite alterar el depósito sin resolver fluidos. Para una variante avanzada, evaluar por separado Kuwahara anisótropo para masas o veladuras Kubelka–Munk si se dispone de coeficientes de absorción/dispersión adecuados; ajustar dichos coeficientes es un trabajo distinto de elevar la saturación. [Bousseau](https://doi.org/10.1145/1124728.1124751) · [Curtis](https://otherthings.com/uw/watercolor/)

### 4.4. Carboncillo

Aumentar la escala del contorno y del papel, sombrear en manchas y romper la línea gruesa con ruido n_c independiente. Usar E_c con σ entre 1.8 y 3.2 px. El control **Difuminado** ajusta tanto el peso de la sombra suave como su radio.

~~~text
masa = S(0.22,0.78,d)^0.80
sombra_suave = G_(2.5..6) * masa
deposito = mix(masa,sombra_suave,k_dif) · (0.72 + 0.28·n_p)
a_trazo = 0.76 · E_c · (0.45 + 0.55·n_c)
levantar = S(0.76,0.98,Ls)
a = (1−(1−deposito)(1−a_trazo)) · (1−0.65·levantar)
C = mix(P, RGB_carbon_neutro, sat(a))
~~~

Arranque con pigmento lineal 0.012 por canal. **Contraste** mueve los umbrales de masa conservando su orden. En sombras profundas, reducir la modulación del papel al aumentar la cobertura si la región empieza a verse moteada en exceso. [The Met](https://www.metmuseum.org/pt/perspectives/materials-and-techniques-drawing-charcoal)

### Variantes posteriores

| Medio | Reutilización y cambio |
|---|---|
| Tinta y plumilla | Contorno coherente, negro de alta cobertura y rayado o punteado localizado |
| Pastel seco | Lápiz cromático y papel rugoso, grano grueso y depósitos más opacos |
| Gouache | Masas de acuarela con mayor opacidad y menor influencia del papel |
| Óleo o acrílico | Pintar trazos raster gruesos a finos, disparados por el error respecto a una versión suave de la foto. [Hertzmann, 1998](https://mrl.cs.nyu.edu/publications/painterly98/) |

## 5. Arquitectura y rendimiento en Rust

**API de integración.** Adaptar una función equivalente a render_artistic(src, params, quality, cancellation, scratch) a los tipos del editor. Params contiene identificador y versión del algoritmo, preset, parámetros normalizados y semilla. Validar rangos y finitud al cargar. Un proyecto previo sin el efecto sigue su ruta habitual. Versionar cualquier cambio que altere de forma importante el render de proyectos guardados. Generar a resolución final desde la foto fuente.

**Trabajo en CPU y caché.** Separar el núcleo raster de egui. Reusar el pool del editor o Rayon con concurrencia acotada y publicar resultados sólo para la revisión vigente de la foto. Cancelar entre etapas o bloques. Hacer preview de 768–1024 px de lado mayor y escalar según latencia. Cachear por ID/revisión de foto, versión, escala, semilla y parámetros que afecten cada etapa. Intensidad reutiliza la capa estilizada y sólo mezcla. Usar buffers f32 planares donde se recorra repetidamente el mismo canal. Cinco planos de 12 MP ya ocupan ~229 MiB antes de la entrada y la salida.

**Coste.** Un gaussiano separable cuesta O(Nr); el bilateral directo cuesta O(Nr²), por lo que los lavados amplios se calculan en una pirámide. LIC cuesta O(Nm) para m muestras y se puede omitir donde el peso del rayado sea cero. Precalcular kernels, reusar buffers y paralelizar filas o bloques disjuntos. Medir primero; si un perfil muestra un cuello persistente y Gafira ya integra wgpu, probar allí la etapa concreta incluyendo tiempo de transferencia y lectura de datos. [Rayon](https://github.com/rayon-rs/rayon) · [wgpu](https://github.com/gfx-rs/wgpu)

**Procesamiento por bloques.** El halo de una ruta desde el original suma soportes de etapas dependientes (gaussiano, derivadas, recorrido LIC, desplazamiento y reconstrucción). Cuando haya una etapa global ya calculada, tomar de ella el halo listo. Aplicar la reflexión sólo en los límites reales. Usar coordenadas fuente absolutas para ruido, misma fase de pirámide entre bloques y muestreo de vecindad de alfa consistente. Validar dimensiones, productos de índices y tamaños antes de asignar buffers; si el bitmap supera el límite existente, conservar el original y devolver un error recuperable.

| Meta de prototipo | Objetivo inicial para i7‑12700H, release, CPU |
|---|---|
| Preview de 1024 px con caché fría | p95 ≤ 350 ms desde la disponibilidad del bitmap |
| Mezcla de intensidad en caché | p95 ≤ 50 ms hasta el cambio visible |
| Núcleo a 12 MP | p95 ≤ 3 s, medir códec y subida a textura por separado |
| Memoria adicional a 12 MP | ≤ 256 MiB sobre entrada y render ya existentes |

Medir por estilo, tamaño, hilos, caché fría/caliente y fotos RGB/RGBA. Son objetivos de validación, pendientes de medir.

## 6. Derechos de autor, licencias y patentes

### Uso de los trabajos en una aplicación GPLv3

La Decisión Andina 351, arts. 7 y 23, distingue las ideas y procedimientos de su forma de expresión y protege el programa de ordenador. La propuesta es implementar los métodos matemáticos con código Rust propio y citar la literatura, sin trasladar código, figuras, fotografías ni texturas de los autores. Usar papel procedural propio. Para fotos de prueba reutilizables en el proyecto, conservar evidencia de autoría, dominio público/CC0 o licencia adecuada. [Decisión 351, SUIN‑Juriscol](https://www.suin-juriscol.gov.co/otrosinformacion/dpi/decisiones_351.pdf)

- El artículo de Wang et al. es **CC BY 4.0**. Si se reutiliza contenido cubierto, acreditar al autor, enlazar la licencia, indicar cambios y revisar las leyendas de material ajeno. La licencia del artículo no extiende permisos automáticamente a repositorios, modelos o datos ni concede derechos de patente. [Licencia del artículo](https://link.springer.com/article/10.1007/s41095-022-0320-6#rightslink) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/legalcode)
- En los demás trabajos, usar el acceso público para estudiar y citar el material. Para cualquier archivo externo que se quiera incorporar, verificar su licencia propia y compatibilidad. Por ejemplo, *Im2Pencil* de CVPR es una referencia de calidad y control. El producto inicial descrito aquí es procedural y evita depender de modelos o datasets ajenos. [Im2Pencil](https://openaccess.thecvf.com/content_CVPR_2019/html/Li_Im2Pencil_Controllable_Pencil_Illustration_From_Photographs_CVPR_2019_paper.html)
- Priorizar los códecs existentes. Como opciones, image, Rayon y wgpu ofrecen MIT o Apache-2.0 en origen. Verificar versiones, features, avisos y dependencias transitivas del build distribuido. MIT y Apache-2.0 son compatibles con GPLv3 bajo sus respectivos términos. [image](https://github.com/image-rs/image/blob/main/Cargo.toml) · [Rayon](https://github.com/rayon-rs/rayon) · [wgpu](https://github.com/gfx-rs/wgpu) · [GNU, licencias](https://www.gnu.org/licenses/license-list.html)

### Hallazgos de la búsqueda preliminar de patentes

La Decisión Andina 486, arts. 14 y 15, establece las condiciones generales de patentabilidad y enumera exclusiones, incluidos los métodos matemáticos y programas de ordenador como tales. Las reivindicaciones determinan el alcance (art. 51); el plazo ordinario es de veinte años desde la solicitud en el país miembro (art. 50). Una especificación con código propio resuelve la procedencia del código. La libertad de operación se verifica por reivindicación, implementación y territorio. [Decisión 486, WIPO Lex](https://www.wipo.int/wipolex/es/legislation/details/9451)

| Documento localizado | Estado que muestra el índice consultado | Consecuencia técnica |
|---|---|---|
| **US6727906B2**, transformación de un bitmap para simular acuarela | Google Patents muestra expiración en EE. UU. y retiro de la solicitud japonesa listada | Usar como antecedente y comparar la receta de lavados y máscaras con familias relevantes. Ese estado describe esos expedientes. [Documento](https://patents.google.com/patent/US6727906B2/en) |
| **CN103793930A**, generación de imágenes de lápiz | Google Patents la muestra como pendiente; es una publicación de solicitud y el estado corresponde verificarlo ante la oficina respectiva | Evitar trasladar la secuencia reivindicada. Contrastar el pipeline final de contorno, rayado y composición elemento por elemento. [Solicitud](https://patents.google.com/patent/CN103793930A/en) |
| **US11151696B2**, procesamiento de imágenes | Google Patents muestra concesión activa en EE. UU. y un miembro concedido en Japón | El filtro guiado aparece como antecedente. Mantener el bilateral como ruta inicial y revisar las reivindicaciones concretas si se considera una variante guiada. [Documento](https://patents.google.com/patent/US11151696B2/en) |

**Resultado de la revisión:** hay una ruta de implementación original a partir de matemáticas y literatura pública. La búsqueda exploratoria identifica ejemplos relevantes y **deja pendiente la verificación de libertad de operación** en Colombia y los mercados donde se distribuya Gafira. Revisar familias y estados oficiales en SIC/SIPI, PATENTSCOPE, Espacenet y los registros nacionales correspondientes. Buscar términos como pencil drawing generation, colored pencil rendering, watercolor image stylization, charcoal rendering y guided image filtering. Registrar prioridad, vigencia, jurisdicción y correspondencia de cada elemento de las reivindicaciones con la receta final. [SIC](https://sedeelectronica.sic.gov.co/temas/propiedad-industrial/cigepi/herramientas/buscador-de-patentes) · [PATENTSCOPE](https://www.wipo.int/es/web/patentscope) · [Espacenet](https://www.epo.org/en/searching-for-patents/technical/espacenet)

## 7. Desarrollo y criterios de aceptación

1. **Base y grafito.** Probar ICC/sRGB, orientación, alfa, DoG, tensor, LIC y papel. Usar entradas de 1×1, rampas, discos, escalones, campos uniformes y alfa cero. En campo uniforme DoG≈0 y el campo recurre al ángulo del preset. Los escalones deben producir un trazo con posición y ancho reproducibles. Las regiones transparentes no producen halo coloreado.
2. **Color y carbón.** Implementar los dos depósitos. Probar parches isoluminantes de distinto matiz, pieles variadas, escenas en baja luz, follaje, cabello, prendas saturadas y retratos recortados. Verificar que el papel se vea entre trazos de color y que el carbón produzca masas difuminadas distinguibles del rayado fino.
3. **Acuarela.** Comparar lavado en arquitectura, piel, paisajes y texturas repetitivas. Medir continuidad de la reserva y localizar depósitos en el borde de la masa de pigmento. Usar curvas y saltos de color sintéticos para revisar anillos, halos y desplazamiento de contorno.
4. **Editor y exportación.** Probar previsualización durante arrastres, cancelación, undo/redo, reapertura y exportación con transparencia. Comparar render monolítico y por bloques, y preview con la exportación reducida al mismo tamaño. Probar intensidad 0 y 1, estabilidad de semilla y límites de rendimiento. Cerrar la revisión de procedencia, licencias y patentes sobre el código elegido.

Proponer una evaluación ciega de al menos 24 fotos de procedencia registrada. Medir si se identifica correctamente el medio (meta inicial ≥80 %) y si se conserva el sujeto, con revisión a tamaño final y al 100 %. Registrar halo, grano artificial, detalle excesivo, negros empastados y costuras en cada resultado para orientar la calibración.

## 8. Requisitos y criterios verificables

| ID | Requisito | Evidencia |
|---|---|---|
| S137-01 | El aspecto de una imagen guarda un efecto artístico opcional (medio, intensidad, dos controles propios, grano, semilla y versión del algoritmo). Un archivo sin él se carga igual; los rangos 0–100, la finitud y la versión se validan al cargar; el efecto cambia la clave de caché | `gafira-doc/tests/image_look.rs` `s137_01_*` |
| S137-02 | Intensidad 0 devuelve la entrada; el alfa se conserva; RGB es 0 donde A=0; misma semilla, misma salida; imágenes de 1×1 y campos uniformes no fallan | `gafira-raster/tests/art.rs` `s137_02_*` |
| S137-03 | Esbozo, Sombreado, Lápiz de color, Acuarela y Carboncillo dan resultados distintos; cada control cambia el resultado; el grafito y el carboncillo son grises y el lápiz de color conserva el color local | `s137_03_*` |
| S137-04 | Las longitudes se miden sobre 1600 px de lado mayor de la foto y la textura se ancla a sus coordenadas: la vista reducida se parece a la exportación reducida y recortar no desplaza el papel | `s137_04_*` |
| S137-05 | Un escalón produce un trazo en el lado oscuro, en posición reproducible; las zonas transparentes no producen halo | `s137_05_*` |
| S137-06 | «Editar imagen» tiene la sección «Estilos de dibujo» con miniaturas, Intensidad y los tres controles del medio; cada arrastre es una sola edición (gesto existente) | `gafira-ui` `s137_06_*` y prueba del titular |
| S137-07 | La exportación dibuja el efecto con la misma función que el lienzo | `gafira-engine` `s137_07_*` |
| S137-09 | El efecto se dibuja antes del filtro, de modo que el filtro lo tiñe (un esbozo con «Sepia» es cálido); las miniaturas siguen el mismo orden | `s137_09_filter_over_the_drawing` |
| S137-08 | Rendimiento y evaluación ciega (§5, §7) medidos y registrados | pendiente del titular |

## 9. Implementación y evidencia

**Dónde vive.**

- **Modelo:** `ImageArt` / `ImageArtMedium` en `gafira-doc` (`image_look.rs`), campo opcional `art` de `ImageLook`. Es aditivo al esquema 1 y valida rangos, finitud y versión.
- **Color:** `Oklab` con ajuste de gamut en `gafira-color`.
- **Núcleo:** `gafira-raster/src/look/art/`:
  - `field.rs`: primitivas;
  - `media.rs`: recetas;
  - `mod.rs`: `draw_art` y `ArtFrame`.
- **Orden en el aspecto:** `apply_look_in` aplica el efecto tras los ajustes y antes del filtro y la sombra (S137-09: con el orden inverso el filtro no se veía sobre grafito o carboncillo, que descartan el color). La exportación (`gafira-ports::export::decode_image`) y el lienzo (`gafira-ui/src/looks.rs`) pasan el recorte con `ArtFrame::of_part`.
- **Panel:** la sección «Estilos de dibujo» de «Editar imagen» (se llamó «Efectos artísticos» hasta el spec 138, que la renombró para no confundirla con «Efecto artístico» de la sección «Efectos») (`image_panel.rs`, vista `Art`) muestra una fila en el inicio y una página con Intensidad, los dos controles del medio y Grano. Cada arrastre es una sola edición, con el gesto existente de `SetProperty`.

**Decisiones de calibración.**

- **Depósito por densidad óptica.** El pigmento se deposita como `P·(R/P)^a`, en lugar del `mix(P,R,a)` de §3.2. En RGB lineal, la mezcla aclaraba tanto las coberturas medias que el lápiz de color salía casi gris.
- **Escala mínima.** Los radios se miden sobre 1600 px de referencia, pero se acotan a un mínimo de 0,6–1 px. Las octavas de papel más finas que el píxel se atenúan. Las hebras del rayado nunca son más finas que 1,2 px.
- **Grafito y lápiz.** Las líneas finas incoherentes se atenúan con la coherencia del tensor (follaje, piel).
- **Acuarela.**
  - El depósito del borde se mide sobre la máscara de borde ensanchada, en el lado oscuro.
  - «Lavado» ensancha la base amplia y el desplazamiento.
  - La densidad se acota a 1,2 para evitar motas negras.
- **Paralelismo.** El núcleo trabaja por filas con Rayon en el pool de quien llama. El lienzo usa un pool propio de la mitad de los núcleos; la exportación usa el pool global.
- **Grafito y lápiz de color, segunda calibración** (referencias del titular, 2026-12-03):
  - Papel blanco de dibujo; contornos finos trazados (Canny con umbral fijo, estable al recortar) con presión según su persistencia.
  - Trazos que cubren el papel según el tono (umbral sobre el rayado LIC): pocos en las luces, cerrados en las sombras, con una segunda familia cruzada en los oscuros.
  - Esbozo deja las luces abiertas; Sombreado funde el tono hasta negros profundos y sigue el detalle de la foto.
  - Lápiz de color: color vivo (croma ×1,2), oscuros levantados, capa de sombra cruzada y contorno en un tono más oscuro del color local.
- **Acuarela, segunda calibración** (referencias del titular, 2026-12-03):
  - Papel blanco; croma ×1,35 y pigmento más claro que la foto.
  - La claridad se agrupa en capas (8 con poco Lavado, 4,5 con mucho) cuyos límites se desplazan con un ruido lento, para que cada mancha tenga borde propio.
  - El pigmento se acumula en el lado oscuro del límite de cada capa («Bordes»).
  - Deriva lenta de densidad y de matiz dentro de cada lavado.
  - No se hizo: el desvanecido irregular hacia el papel en los lados de la foto; cambia el encuadre y queda a decisión del titular.
- **Carboncillo, segunda calibración** (referencias del titular, 2026-12-03):
  - Papel claro y pigmento más negro; las masas siguen la foto algo más de cerca.
  - Trazos anchos a lo largo de la forma y una segunda familia cruzada en los oscuros; «Difuminado» decide cuánto del tono queda frotado y cuánto en trazos.
  - El diente del papel se ve en los medios tonos y no en los negros plenos.
  - Contornos trazados gruesos, suavizados y rotos por el ruido; luces levantadas hasta el papel.
- **Trazos que cierran.** El umbral de los trazos se extiende más allá de su fundido, de modo que el tono pleno cubre el papel; antes quedaban rayas claras en las sombras de grafito, lápiz de color y carboncillo.

**Pruebas.**

- `gafira-doc`: `s137_01_round_trip`, `s137_01_validation`, `s137_01_keys`.
- `gafira-color`: `s137_02_oklab_*`.
- `gafira-raster/tests/art.rs`:
  - `s137_02_none_at_zero`, `s137_02_alpha_and_seed`, `s137_02_small_and_flat`, `s137_02_in_the_look`;
  - `s137_03_media_differ`, `s137_03_colour`, `s137_03_controls`;
  - `s137_04_scale`, `s137_04_crop_anchor`;
  - `s137_05_step`, `s137_05_no_halo`.
- `gafira-engine`: `s137_07_the_export_draws_the_artistic_effect`.
- `gafira-ui`: `s137_06_art_names`.

**Rendimiento medido.** Release, CPU de 20 hilos, una foto de 1152×2048 reducida:

| Tamaño | Esbozo | Sombreado | Lápiz | Acuarela | Carboncillo |
|---|---|---|---|---|---|
| 576×1024 | 127 ms | 117 ms | 104 ms | 93 ms | 76 ms |
| 1152×2048 | 606 ms | 594 ms | 528 ms | 423 ms | 403 ms |

La meta de 350 ms a 1024 px se cumple. Falta medir 12 MP, la memoria y la caché de intensidad: hoy cambiar la intensidad recalcula el efecto completo.

**Pendiente.**

- S137-08: prueba del titular en la app y evaluación ciega.
- Cancelación entre etapas: el lienzo descarta resultados viejos por clave, pero no interrumpe un cálculo en curso.
- Revisión de libertad de operación (§6).
