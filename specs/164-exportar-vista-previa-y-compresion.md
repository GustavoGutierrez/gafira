# 164 — Exportar: ver cada página, ajustar la compresión y saber cuánto pesará

> **Estado:** in-progress — 2026-12-23 — en implementación en `develop`.

## Objetivo

Antes de guardar, ver exactamente las páginas que saldrán y cuánto ocuparán los archivos. Quien solo quiere exportar elige una calidad y listo; quien necesita un peso concreto abre «Opciones avanzadas» y ve cómo cambia.

## Alcance / no alcance

Alcance: la ventana «Exportar» y, en sus opciones, la de creación en lote. PNG, JPG, WebP, AVIF y las imágenes de un PDF comprimido.

No alcance: comparar la imagen antes y después de comprimir; ajustes que no se entienden sin conocer el códec (tablas de cuantización, pasadas, particiones, bloques, filtros internos); sin pérdida en AVIF y submuestreo de color en AVIF, que el codificador no ofrece; SVG, PowerPoint y Excel, que no tienen compresión que elegir, pero sí muestran su peso.

## Dependencias

- Specs 039, 073, 074, 087 y 156 (la ventana, sus opciones y «Dividir por guías»), 104 (opciones compartidas con el lote).
- `image-webp` 0.2.5, ya en el árbol, codifica WebP con pérdida.
- `jpeg-encoder` 0.7 (nueva; Rust, sin `simd`, `forbid(unsafe_code)`): JPG progresivo, con color reducido y tablas optimizadas, que `image` no escribe. Licencia (MIT OR Apache-2.0) AND IJG: excepción escrita en `deny.toml` y aviso en `THIRD_PARTY_NOTICES.md`.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S164-01 | La vista previa enseña una página que se va a exportar | Con el rango «3» se ve la página 3; con «Todas», la que se estaba editando |
| S164-02 | Con varias páginas: flechas «Página 3 · 2 de 5» y una tira de miniaturas | Un clic en una miniatura la muestra; las páginas ocultas no aparecen |
| S164-03 | Las páginas se dibujan fuera de la ventana y solo las que se ven | Abrir «Exportar» con muchas páginas no congela nada |
| S164-04 | «Opciones avanzadas», plegadas, con los ajustes del formato elegido | En PNG y PDF aparecen con «Comprimir»; al elegirlo se abren |
| S164-05 | Mover la calidad avanzada pone «Personalizada»; elegir Baja, Media o Alta pone sus valores | Una configuración recordada de una versión anterior sigue sirviendo |
| S164-06 | JPG: calidad, detalle del color, carga progresiva | Con color reducido pesa menos que con color completo |
| S164-07 | WebP: sin pérdida o calidad. «Alta» sigue siendo exacta; Media y Baja usan compresión con pérdida | Una foto en Media pesa menos que en Alta; la transparencia se conserva exacta |
| S164-08 | AVIF: calidad y esfuerzo | — |
| S164-09 | PNG: número de colores (todos, 256, 128, 64, 32 o 16) y degradados suaves | Con todos los colores es idéntico; un diseño con menos colores que el límite tampoco pierde nada |
| S164-10 | PDF comprimido: calidad y resolución de las imágenes | Sin tocarlas, el PDF es el de antes |
| S164-11 | Peso aproximado de la página que se ve y del total, que sigue a cada cambio | Se calcula con el codificador real; con más de 6 páginas se miden 6 y se estima el resto |
| S164-12 | Calcular el peso no bloquea: un cambio cancela el cálculo anterior y al cerrar se detiene | La página ya dibujada no se vuelve a dibujar si solo cambia la compresión |

## TDD

1. Reducir a la paleta: exacta si caben los colores, transparencia intacta, colores dominantes exactos.
2. Páginas de la vista previa y muestra que se pesa.
3. El peso medido es el del archivo que se escribe.
4. Los ajustes ligados a la calidad.

## Riesgos y decisiones abiertas

- El peso total de un PDF de más de 6 páginas puede salir algo alto: las fuentes se cuentan una vez por muestra.
- AVIF a escala 4× tarda segundos en pesarse; mientras, se indica que se está calculando.
