# 162 — Marco con desborde

> **Estado:** in-progress — 2026-12-22 — Implementada en `feat/156-exportar-por-guias`; falta la prueba del titular.

## Adaptación a Gafira

El efecto es una propiedad del marco que ya existe (`FrameNode.pop`), no de la imagen. Así hereda el encuadre, el modo recorte del doble clic, «Editar imagen», el historial y el guardado. Al activarlo sobre una imagen, esta pasa a un marco en un solo paso de deshacer y no cambia de sitio.

### Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S162-01 | **Crear.** Un clic en la estrella de la barra o en «Marco con desborde» de «Editar imagen» pone la foto en un destello azul (`#009BD3`) que deja salir la parte de arriba | La foto no se mueve ni un píxel, tampoco girada, volteada o estirada; el marco se coloca según lo visible del PNG. Una figura ancha (un animal de lado) sale por el extremo con más figura, que suele ser la cabeza, y la forma recorta el otro |
| S162-02 | **Forma y composición.** Diez formas con vista previa de la propia imagen, las de Marcos en «Más formas» y las dibujadas en la página (una abierta se cierra). El color y la foto comparten un solo recorte: la unión de la forma y la zona liberada | Cambiar de forma conserva caja, color, guía y encuadre. Los cuatro puntos de 6.1, a 1× y a 4×; un pelo al 50 % sigue al 50 %; con el relleno a 0 % la silueta no cambia |
| S162-03 | **Lado y límite.** Arriba, abajo, izquierda, derecha o ninguno, de 0 a 100 % | A 0 % recorta todo y a 100 % se ve la imagen entera |
| S162-04 | **Ajustar.** Al arrastrar se mueve todo, solo la imagen o solo el marco; tamaño, giro, Centrar, Encajar y Cubrir por lo visible | Al mover o girar el marco la foto queda quieta |
| S162-05 | **Refinar.** Zonas dibujadas a mano, en orden, que muestran u ocultan partes de fuera; se editan sus puntos | El hueco de una forma solo se abre con una zona |
| S162-06 | **Exportar.** PNG, JPEG y demás rasterizados; SVG y PDF con la forma y el recorte como vectores; PowerPoint con la forma editable y la foto recortada | El desborde no se corta en ninguna salida, tampoco al copiar como imagen |
| S162-07 | **Selección.** Un clic en lo que sobresale selecciona el conjunto | Donde el PNG es transparente no se selecciona |
| S162-08 | **Guardar y quitar.** Solo se escribe si existe; un gesto es un paso; «Quitar efecto» devuelve la imagen donde se ve | Un archivo sin efecto se guarda igual que antes |
| S162-09 | **PNG opaco.** Avisa de que también sobresaldrá su fondo y no se aplica solo | El aviso sale solo si casi no hay transparencia |
| S162-10 | **Teclado.** La guía toma el foco y dice su lado y su porcentaje; flechas de 1 en 1 y con Mayús de 10 en 10 | Enter la confirma y Esc vuelve al valor anterior |

### TDD

- `s162_*` en `gafira-doc`, `gafira-edit`, `gafira-pathops`, `gafira-render-cpu` y `gafira-ui`.

### Evidencia

2026-12-22: pruebas unitarias y de integración del workspace en verde antes del último ajuste del tamaño inicial, y las `s162_*` de `gafira-doc` y `gafira-ui` después; la suite completa del código final corre en la CI del PR de la 2.3.0. Clippy con `-D warnings`, `cargo fmt --check`, testkit con `ports` y los pasos de política de `ci.yml`. Revisado en la app con PNG de animales: creación, guía, mover la imagen, zonas a mano y deshacer. El teclado de la guía se comprobó solo con pruebas.

### Límites

- La caja de selección es la del marco, no la de lo que sobresale: sus tiradores cambian el marco.
- Los efectos de «Efectos» (sombra, contorno…) de una imagen no pasan al marco, que no los admite; tampoco su recorte, que sustituye la forma. Los ajustes de «Editar imagen» sí pasan.
- Gafira 2.2.0 y anteriores abren el archivo, pero muestran un marco normal sin desborde.

---

Lo que sigue es la propuesta original del titular.

## Propuesta: marco con desborde

Especificación funcional y técnica propuesta · v1.0 · Rust y egui

## 1. Resultado que debe conseguir el usuario

El usuario coloca un PNG con transparencia sobre una forma de color. Decide por qué borde puede sobresalir el sujeto. La misma silueta vectorial dibuja el fondo y recorta las partes de la imagen que deben quedar dentro. Este efecto se conoce en diseño como *pop-out* o *out of bounds*. En Gafira se propone el nombre **Marco con desborde** y la acción **Hacer sobresalir**.

En la referencia, la cabeza, los pelos y los bigotes de la tuza cruzan el contorno superior de la estrella. El azul se ve en los espacios libres y entre los detalles transparentes. El vientre termina exactamente en las curvas inferiores de la estrella. El blanco exterior pertenece a la página. Si se exporta el objeto como PNG transparente, esa zona queda vacía.

**Principio de edición.** Una sola imagen, una sola forma y una zona de desborde. El usuario puede cambiar las tres por separado. No necesita duplicar la foto, borrar píxeles ni alinear dos copias del animal.

## 2. Cómo reproducir la referencia

Usar la ilustración del animal aislado, con alfa real y suficiente cuerpo debajo de las patas delanteras. La composición ya terminada sirve para comparar el resultado. Si se parte de una imagen que ya incluye el azul y el blanco, esos colores seguirán formando parte de los píxeles originales.

1. Seleccionar el PNG y activar **Editar imagen → Marco con desborde**.
2. Elegir **Destello de 4 puntas**, con lados curvos hacia dentro. Aplicar un azul cercano a `#009BD3` al 100 % o tomar una muestra de la referencia con el cuentagotas.
3. Elegir **Arriba** y situar la guía al **50 %** de la altura del marco. Toda la imagen por encima de esa guía puede sobresalir hacia arriba y hacia ambos lados. Debajo solo se ve lo que cabe en la estrella.
4. En **Ajustar imagen**, mantener las proporciones. Colocar la cabeza a la izquierda de la punta superior y los ojos cerca del cuarto superior del marco. Dejar los bigotes por fuera del arco izquierdo. Hacer que el cuerpo cubra la punta inferior y continúe por debajo.
5. Si una parte del lomo se corta de golpe al llegar a la guía, moverla hasta que ambos costados estén dentro del marco en ese cruce. Usar **Refinar** para casos en los que no exista un cruce limpio.
6. Confirmar y comprobar el resultado sobre una página de otro color. Debe verse el color de la página alrededor del conjunto y entre los bigotes que quedan fuera.

### Geometría inicial del destello

Valores aproximados sobre la referencia cuadrada de 1254 × 1254. La caja del destello va de (67, 42) a (1187, 1212). Las puntas laterales están a una altura de aproximadamente 630 px. Al cambiar de tamaño, escalar estas relaciones con el marco.

Trayecto de partida en una caja normalizada de 1000 × 1000, con origen arriba a la izquierda. Cada lado es una curva de Bézier cuadrática. Las cuatro uniones deben conservar sus puntas.

```svg
<path d="M 500 0 Q 660 340 1000 500
         Q 660 660 500 1000
         Q 340 660 0 500
         Q 340 340 500 0 Z" fill="#009BD3"/>
```

Usar el mismo trayecto para pintar y enmascarar. La geometría y el color son aproximaciones editables. La punta inferior puede quedar cubierta por completo por el pelaje. No añadir un borde azul encima.

## 3. Controles y comportamiento

Integrar la función en el panel de edición de imagen y reutilizar los componentes de color, transformación, historial y selección de Gafira. Los nombres y la ubicación son propuestas para adaptar a la interfaz existente.

| Control | Comportamiento esperado |
|---|---|
| Forma | Galería con miniaturas y vista previa sobre el PNG seleccionado. Cambiar de forma conserva caja, color, guía y encuadre. |
| Relleno | Selector de color, HEX, cuentagotas, muestras y opacidad de 0 a 100 %. Al dejarlo transparente, el recorte sigue activo. |
| Sobresalir | Arriba, abajo, izquierda, derecha, ninguno o personalizado. Las flechas de la miniatura indican qué parte se libera. |
| Límite | Guía arrastrable con valor numérico del 0 al 100 %. Mostrar la zona liberada mientras se ajusta. Ocultar las ayudas al salir de edición. |
| Ajustar imagen | Arrastrar, escalar proporcionalmente y rotar el PNG dentro del marco. Ofrecer Centrar, Encajar y Cubrir según los límites visibles del alfa. |
| Ajustar marco | Mover, escalar o rotar la forma y su guía manteniendo la imagen fija en el lienzo. |
| Refinar | Dibujar una zona cerrada para mostrar u ocultar partes exteriores. Permitir editar sus nodos, deshacer y restablecer. |
| Quitar efecto | Recuperar la imagen completa en su posición actual y retirar forma y máscara. |

### Formas iniciales

- Destello de cuatro puntas.
- Círculo.
- Elipse.
- Rectángulo redondeado.
- Rombo.
- Estrella de cinco puntas.
- Hexágono.
- Corazón.
- Arco.
- Mancha orgánica.

Permitir también usar una forma vectorial cerrada del documento. Conservar una copia editable del trazado en el efecto. Si está abierto, ofrecer cerrarlo o elegir otro.

Respetar la regla de relleno de los trazados compuestos y mantener sus huecos transparentes salvo que el usuario los libere expresamente.

### Interacción en el lienzo

- Un clic selecciona el conjunto, incluso sobre la parte que sobresale.
- Doble clic entra en Ajustar imagen.
- Mover o rotar el conjunto transforma todos sus componentes juntos.
- La caja de selección y la exportación deben incluir el desborde.
- Si el PNG es opaco, mostrar una advertencia de que también sobresaldrá su fondo y permitir continuar o elegir otra imagen.

### Accesibilidad

- Presentar nombres junto a los controles y etiquetas accesibles para las miniaturas.
- Permitir mover la guía con flechas en pasos de un punto porcentual y con Mayús en pasos de diez.
- Mostrar su dirección y valor en texto.
- Distinguir la parte visible con trama y contorno, además del color.
- Enter confirma y Esc cancela el ajuste activo.
- Cada arrastre confirmado genera una sola acción de deshacer.

## 4. Regla de visibilidad

Trabajar en coordenadas locales de la caja de la forma.

Para cada muestra, calcular:

`u = x / ancho`

`v = y / alto`

No limitar los valores a [0, 1]. Los bigotes pueden estar fuera de la caja. El eje vertical crece hacia abajo.

Sea `p` la fracción liberada desde el lado elegido.

- Al 0 % no se permite desborde.
- Al 100 % se libera toda la imagen.

Para valores intermedios se aplica esta tabla.

| Dirección | Zona liberada |
|---|---|
| Arriba | `v <= p` |
| Abajo | `v >= 1 - p` |
| Izquierda | `u <= p` |
| Derecha | `u >= 1 - p` |
| Ninguno | Conjunto vacío |
| Personalizado | Zonas trazadas por el usuario, sin guía inicial |

La guía se mueve y gira con el marco.

**El porcentaje determina dónde se permite salir**. La cantidad de animal visible cambia al mover o escalar la imagen.

| Ubicación | Resultado |
|---|---|
| Dentro de la forma | Imagen sobre el relleno. El alfa del PNG regula cuánto fondo se ve. |
| Fuera, en zona liberada | Solo imagen, con su transparencia original. |
| Fuera, en zona restringida | Transparencia total. |
| Píxel transparente del PNG | Se ve el relleno si está dentro de la forma. Fuera se ve la página. |

En **Refinar**, partir de la zona liberada y aplicar las operaciones en orden.

- Mostrar añade una región.
- Ocultar sustrae una región.

Ambas afectan únicamente al exterior.

Por ejemplo, con un jaguar se puede liberar la cabeza y la punta de la cola en regiones separadas sin revelar las patas.

Si el animal contiene huecos transparentes, deben seguir siéndolo.

## 5. Implementación propuesta en Rust

### 5.1. Datos y transformaciones

Guardar el efecto como propiedad editable del objeto de imagen en el proyecto `.gaf`.

Adaptar los siguientes campos al modelo real del editor.

| Campo | Contenido |
|---|---|
| version | Versión del esquema del efecto, inicialmente 1. |
| image_ref | Referencia al recurso PNG original, compartido sin duplicar sus bytes. |
| group_transform | Transformación del conjunto al lienzo. |
| image_transform | Transformación desde los píxeles de origen al espacio del conjunto. |
| shape_transform | Transformación desde la caja normalizada de la forma al conjunto. |
| shape | Identificador de forma y parámetros o trazado cerrado serializado con su regla de relleno. |
| fill | Color y opacidad independientes de la geometría. |
| overflow | Dirección, fracción y lista ordenada de regiones vectoriales locales con operación mostrar u ocultar. |

Transformar cada muestra del lienzo al conjunto mediante la inversa del grupo.

Desde allí aplicar por separado las inversas de imagen y forma.

Fuera del recurso, devolver RGBA cero.

Impedir escalas nulas.

Al activar el efecto, conservar la transformación visible original y crear el marco alrededor de los límites del contenido.

Al sustituir la forma, conservar ambas transformaciones.

Al quitar el efecto, componer la transformación de grupo con la de imagen.

### 5.2. Composición por muestra

Usar alfa premultiplicado y el espacio de composición lineal del renderizador.

Evaluar pertenencia geométrica antes de promediar las muestras de suavizado.

El siguiente pseudocódigo representa una submuestra.

```rust
let inside = shape.contains(uv, fill_rule);

let mut released = guide.contains(uv);

for edit in edits {
    if edit.path.contains(uv) {
        released = edit.mode == Show;
    }
}

let visible = inside || released;

let bg = if inside {
    fill.premultiplied()
} else {
    ZERO
};

let fg = if visible {
    sample_image_premul(xy)
} else {
    ZERO
};

let out = fg + bg * (1.0 - fg.a);
```

Para formas con huecos protegidos, anular la liberación automática en esos huecos antes de aplicar las ediciones explícitas.

El color de fondo nunca participa en la prueba geométrica.

Aplicar la opacidad del conjunto al resultado compuesto.

### 5.3. Evitar costuras y errores de transparencia

Combinar las regiones por unión y dibujar el PNG una sola vez.

Superponer dos copias de un pelo al 50 % produciría un alfa del 75 % en el solapamiento.

En cambio, con la unión mantiene el 50 % sobre fondo transparente.

Evaluar forma y zona liberada en las mismas submuestras, por ejemplo con una cuadrícula de 4 × 4 para la prueba de referencia.

Promediar RGBA premultiplicado y convertir al formato de salida al final.

No aplicar dos veces la cobertura del borde.

### 5.4. Lienzo, rendimiento y salida

- Calcular un límite de trabajo conservador con la unión de las cajas transformadas de imagen y forma.
- Recortar al área visible del editor al previsualizar.
- No usar la caja de la estrella como límite del render.
- Reutilizar la geometría y la máscara al cambiar solo el color.
- Al mover únicamente el PNG, conservar las máscaras del marco.
- Invalidar la cobertura correspondiente si cambia el trazado, la guía o la resolución.
- Para seleccionar, comprobar el alfa compuesto también fuera del marco.
- En edición, mantener los tiradores del marco disponibles aunque el relleno sea transparente.
- Guardar parámetros y trazados, sin hornear el recorte en el recurso.
- Abrir proyectos sin efecto con el comportamiento anterior.
- Conservar el resultado al duplicar, deshacer, rehacer y reabrir.

### 5.5. Exportación

#### PNG

- Exportar con canal alfa.
- Mantener las transparencias originales.
- Conservar las partes que sobresalen.
- Excluir las guías y ayudas de edición.

#### JPEG

- Componer sobre el fondo elegido por el usuario.
- Conservar el aspecto visual del conjunto.

#### SVG

- Dibujar la forma vectorial debajo de la imagen.
- Aplicar al PNG un único recorte con la unión geométrica de las zonas visibles.
- Limitar los semiplanos a la extensión de la imagen.

Si un exportador no admite la máscara, rasterizar solo el conjunto a la resolución de salida y mantener el resto del documento editable cuando sea posible.

## 6. Criterios de aceptación

| ID | Prueba | Resultado verificable |
|---|---|---|
| CA-01 | Destello azul, tuza y desborde superior al 50 %. | Cabeza y bigotes visibles fuera del arco. El vientre termina en la punta inferior sin línea horizontal ni restos debajo. |
| CA-02 | Cambiar el azul por rojo y después bajar el relleno al 0 %. | Solo cambia el fondo visible a través del alfa. La silueta recortada permanece idéntica. |
| CA-03 | Sustituir el destello por un círculo y luego por un corazón. | El borde inferior se adapta de inmediato. Se conservan encuadre, color y desborde. |
| CA-04 | Probar las cuatro direcciones, 0 %, 50 % y 100 %. | Al 0 % hay recorte completo. Al 100 % se ve el PNG entero. Al 50 % solo se libera la mitad indicada y el interior sigue visible. |
| CA-05 | Usar un pelo al 50 % de alfa con relleno transparente. | El alfa de salida en la zona común es 0,5, con tolerancia de un nivel en 8 bits. |
| CA-06 | Liberar solo cabeza y cola de un jaguar con dos regiones. | Las patas exteriores siguen ocultas. Mover el PNG cambia qué partes cruzan las regiones fijas. |
| CA-07 | Girar el conjunto 30°, ampliarlo y seleccionar un bigote exterior. | La guía gira con el marco, el encuadre se conserva y se selecciona el conjunto. |
| CA-08 | Exportar a 1× y 4× sobre transparencia y revisar sobre blanco y negro. | No hay halos, costuras, fondo blanco incrustado ni recorte de partes liberadas. |
| CA-09 | Guardar, reabrir, modificar y quitar el efecto. | Se recuperan los ajustes y después el PNG íntegro, incluidas las partes ocultas. |
| CA-10 | Cambiar la dirección y ajustar el límite utilizando solo el teclado. | El valor y el foco son visibles. Esc revierte el ajuste y Enter lo confirma. |

### 6.1. Prueba mínima automatizable

Con fondo azul opaco, dirección superior al 50 % y un PNG de prueba que cubra la caja, comprobar cuatro muestras alejadas del borde.

| Coordenada normalizada | Resultado esperado |
|---|---|
| (0.10, 0.10) | Se ve el sujeto por desborde. |
| (0.10, 0.90) | El alfa es cero. |
| (0.50, 0.75) | Se ve el sujeto por estar dentro de la forma. |
| (0.50, 0.50) | Preparar un píxel transparente del PNG y comprobar que aparece el azul. |

## 7. Orden de implementación sugerido

### Fase 1. Motor de composición

- Validar la composición con el destello.
- Implementar la forma circular.
- Implementar la guía superior.
- Crear una prueba visual de referencia con el animal aislado.
- Validar la composición RGBA y las transparencias.

### Fase 2. Integración con Gafira

- Integrar la galería de formas.
- Incorporar el selector de color.
- Implementar las cuatro direcciones de desborde.
- Incorporar las transformaciones independientes.
- Integrar el historial de deshacer y rehacer.
- Implementar el guardado en proyectos `.gaf`.
- Integrar la exportación.

### Fase 3. Funcionalidades avanzadas

- Incorporar trazados personalizados.
- Implementar el refinamiento de zonas.
- Admitir múltiples regiones de desborde.
- Realizar pruebas de huecos y transparencias.
- Validar accesibilidad.
- Optimizar el rendimiento.

## 8. Resultado final esperado

La primera entrega útil debe poder reproducir el ejemplo de referencia, cambiar el color y la forma sin rehacer la composición y recuperar el PNG original.

El efecto debe ser completamente editable, reutilizable y no destructivo.

El usuario debe poder utilizar esta funcionalidad con imágenes de animales, personas, productos, ilustraciones y cualquier otro recurso gráfico que disponga de transparencia.

La implementación debe aprovechar las capacidades existentes de Gafira para trabajar con imágenes bitmap, formas vectoriales, máscaras, transformaciones y composición de capas.

No requiere reconocer al animal ni segmentarlo con inteligencia artificial.
