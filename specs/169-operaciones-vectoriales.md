# 169 — Operaciones vectoriales sobre formas y trayectos

> **Estado:** in-progress — 2026-12-23 — once operaciones, su menú, la barra, los atajos y la vista previa.

## Objetivo

Que una persona pueda crear un logotipo o una silueta uniendo, restando y cortando formas, dibujos y líneas, con un clic y sin conocer términos técnicos. El caso principal es **Unión**: varias formas pasan a ser una sola, con sus nodos editables y sin líneas interiores.

| Quiero… | Acción | Resultado |
| --- | --- | --- |
| Hacer un logotipo con varias formas, sin bordes interiores | **Unión** | Un objeto con la silueta final |
| Reunir varios contornos sin borrar sus cruces | **Combinar** | Un objeto con varios contornos y un solo estilo |
| Mover objetos juntos y conservar sus colores | **Agrupar** (ya existía) | Un grupo con sus elementos intactos |
| Preparar una ilustración de varios colores sin partes ocultas | **Aplanar** | Piezas de colores que encajan entre sí |

## Alcance / no alcance

- **Entra:** formas básicas, polígonos, estrellas, curvas de la Pluma, trayectos compuestos, líneas, conectores y **todo lo que hace Dibujo**: los trazos de los 16 pinceles, que ya son superficies, y las curvas, arcos, polilíneas y espirales, que son trazos abiertos.
- **No entra:** convertir textos en trazados; operar entre páginas o grupos distintos; recortar imágenes con formas (para eso están los marcos).

## Dependencias

- `gafira-pathops` (motor de operaciones con curvas), specs 054, 079, 128, 142 y 163.
- Las formas del documento solo tienen la regla de relleno `nonzero`; todos los resultados se orientan para ella. No cambia el esquema.

## Contrato

**Base** es la forma de más abajo según el orden de capas, sin importar el orden de selección. Cada forma aporta su superficie; el borde no cuenta, salvo en líneas y curvas abiertas sin relleno, que aportan el trazo que se ve.

| Comando | Entrada | Resultado | Atajo |
| --- | --- | --- | --- |
| Unión | 2 o más superficies | Todo lo cubierto por alguna; un objeto | Alt+Mayús+U |
| Diferencia | 2 o más superficies | La base sin las de encima; un objeto | Alt+Mayús+D |
| Intersección | 2 o más superficies | Lo común a todas; un objeto | Alt+Mayús+I |
| Exclusión | 2 o más superficies | Lo cubierto por un número impar; un objeto | Alt+Mayús+X |
| División | Base y cortador, abierto o cerrado | Un objeto por región de la base; el cortador desaparece | Alt+Mayús+V |
| Cortar trayecto | Dos trayectos | Tramos abiertos de la base, sin relleno ni lados añadidos | Alt+Mayús+T |
| Combinar | 2 o más trayectos | Los contornos de todos, tal como eran, en un objeto | Alt+Mayús+K |
| Descombinar | Un trayecto con varios contornos | Un objeto por contorno | Alt+Mayús+J |
| Dividir trayecto | Un trayecto con partes sueltas | Un objeto por parte, con sus huecos | Alt+Mayús+S |
| Fractura | 2 o más superficies opacas | Un objeto por región, con el relleno de la que queda encima | Alt+Mayús+F |
| Aplanar | 2 o más superficies opacas | De cada forma, lo que no tapan las de encima | Alt+Mayús+A |
| Convertir trazo en forma | Líneas y formas con borde | El trazo como superficie, con sus guiones y puntas; el relleno queda debajo, aparte | Alt+Mayús+O |

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S169-01 | Las once operaciones siguen el contrato | V01 a V13 |
| S169-02 | Lo que hace Dibujo sirve en todas | Los 16 pinceles pasan por las nueve operaciones de dos formas; una curva abierta y una línea se unen tal como se ven |
| S169-03 | El resultado hereda el estilo y el lugar de la base; las piezas quedan juntas en el lugar de su origen | Pruebas de documento |
| S169-04 | Degradados y patrones no se mueven ni vuelven a empezar en cada pieza | V15 y V16 |
| S169-05 | «Cortar trayecto» nunca deja tramos invisibles: sin borde, toman uno del color de la forma | V09 |
| S169-06 | Si algo no se puede hacer, nada cambia y se explica por qué | V13 y V14 |
| S169-07 | La barra ofrece Unión, Diferencia, Intersección, Exclusión y el menú con todas; un trayecto compuesto ofrece Descombinar y Dividir trayecto; con poco ancho pasan al menú Exclusión, Intersección y Diferencia, en ese orden | V17 y V18 |
| S169-08 | Un paso de historial por operación; el resultado queda seleccionado y se anuncia | V17 |
| S169-09 | Al dejar el puntero 250 ms sobre una operación se ve su resultado; en Diferencia, División y Cortar trayecto, también cuál es la base y cuál el cortador | V19 |
| S169-10 | El cálculo no bloquea la ventana y un resultado de otra selección o versión del documento se descarta | V19 |
| S169-11 | La misma definición sirve a barra, Edición, clic derecho y atajos; los atajos se pueden cambiar | V17 |

## Decisiones

- **Menú:** «Edición → Operaciones vectoriales», donde están Agrupar y Alinear; Gafira no tiene un menú de objetos.
- **Trazos abiertos:** nunca se cierran. Cuando solo se ve su trazo, como en Dibujo, la superficie es ese trazo, sin pasos previos. Si además tienen relleno, el aviso propone «Convertir trazo en forma», que se añade porque no existía.
- **Dibujo:** un resultado hecho solo con trazos sigue siendo un trazo para el borrador; si interviene otra forma, deja de serlo.
- **Fractura y Aplanar** piden rellenos opacos, sin borde, efectos ni mezcla: cortarlos cambiaría su aspecto. El rotulador resaltador, que mezcla con lo de debajo, no entra en estas dos.
- **Texto dentro de una forma:** bloquea la operación, para no perderlo.
- **Patrones:** el patrón guarda la caja sobre la que se dibujó (`ShapePattern.over`, opcional; los archivos anteriores no cambian).
- **Precisión:** 0,001 px de página, sin depender del zoom. Los tramos que nadie cruza conservan sus curvas. Un círculo entra con cuatro curvas.
- **Iconos:** los once del titular, pasados a contornos rellenos. Las guías atenuadas se dibujan al 50 %.

## TDD

A es un rectángulo azul de (0, 0) a (100, 100); B, naranja, de (50, 0) a (150, 100), encima.

| ID | Caso | Resultado |
| --- | --- | --- |
| V01 a V04 | Unión, Diferencia, Intersección, Exclusión | 15 000, 5 000, 5 000 y 10 000 en dos islas |
| V05 | División | Dos piezas azules de 5 000 |
| V06 | Fractura | Azul, naranja y naranja, de 5 000 |
| V07 | Aplanar | Azul de 5 000 y naranja de 10 000 |
| V08 | Combinar | Los dos contornos originales |
| V09 | Una recta corta un círculo | Dos arcos abiertos y visibles |
| V10, V11 | Anillo y punto | Descombinar da tres; Dividir trayecto, dos, y el anillo conserva su hueco |
| V12 | Unión de dos formas separadas | Un objeto con dos siluetas, sin puente |
| V13 | Exclusión de tres iguales y de dos iguales | Queda una; con dos, protección de resultado vacío |
| V14 | Tangencia, sin cruce, zona común vacía, bloqueo | Explicación y ningún cambio |
| V15, V16 | Giro, reflejo e inclinación con degradado y patrón | Cada punto conserva su color |
| V17 a V19 | Accesos, temas, anchos y vista previa | En la aplicación |
| V20 | Guardar, abrir y exportar a SVG y PDF | Mismas superficies y huecos |

## Evidencia

- `cargo test --workspace --locked --no-fail-fast`: 4666 pasan, 0 fallan (2026-12-23). Clippy con `-D warnings` y formato, sin avisos.
- En la aplicación, en español e inglés: barra, desplegable, atajos, vista previa, avisos, Unión de pinceladas con una curva abierta, edición de sus nodos y Fractura con degradado.
- Pendiente: V18 con anchos menores que 1296 px y la aceptación del titular.

## Riesgos y decisiones abiertas

- Entre piezas contiguas de Fractura o Aplanar puede verse una línea muy fina, por el suavizado de los bordes.

- Convertir textos en trazados está en la [spec 170](170-letras-en-forma.md).
