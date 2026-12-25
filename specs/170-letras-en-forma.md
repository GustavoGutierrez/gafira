# 170 — Convertir letras en forma

> **Estado:** in-progress — 2026-12-24 — conversión, clic derecho, barra, menú y atajo.

## Objetivo

Que una persona pueda hacer clic derecho en una caja de texto y convertir sus letras en formas vectoriales, para retocarlas, unirlas o recortarlas en un logotipo. Las letras se ven igual, pero ya no se pueden escribir; «Deshacer» devuelve el texto.

## Alcance / no alcance

- **Entra:** cajas de texto con una o varias, rectas o curvadas, con espaciado, colores, degradados y efectos.
- **No entra:** el texto dentro de formas, líneas y tablas; volver a escribir unas letras ya convertidas.

## Dependencias

Spec 169 (operaciones vectoriales, su cálculo fuera de la interfaz, vista previa y atajos), 030 y 106 (contornos y estilos del texto), 089 (efectos), 121 (sombras) y 136 (temas).

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S170-01 | «Convertir letras en forma» está en el clic derecho de una caja de texto, en la barra, en «Edición → Operaciones vectoriales» y en Alt+Mayús+L, que se puede cambiar | En la aplicación, ES y EN |
| S170-02 | Un texto de un solo estilo pasa a ser una forma, en el mismo lugar, con su giro, color o degradado, opacidad y acabados | Pruebas de documento |
| S170-03 | Un texto con varios colores o con efectos pasa a ser un grupo con una forma por color o por capa | Pruebas de documento |
| S170-04 | Los efectos nítidos se conservan como formas; la sombra difuminada, el brillo y el neón pasan a ser la sombra de la forma | Pruebas y aplicación |
| S170-05 | Los huecos de las letras se conservan; las letras que se tocan quedan en una sola silueta | Pruebas |
| S170-06 | La forma sigue los colores del tema; la letra es la que mostraba el tema | Prueba |
| S170-07 | Los conectores siguen unidos a las letras | Prueba |
| S170-08 | Un texto largo se reparte en varias formas de un grupo, sin partir ninguna letra | Prueba |
| S170-09 | Es un paso de historial; el resultado queda seleccionado y la capa lleva las palabras como nombre | Pruebas |
| S170-10 | Un texto vacío o bloqueado no cambia y se explica por qué | Pruebas |
| S170-11 | Lo convertido entra en todas las operaciones de la spec 169 y en «Editar puntos»; «Dividir trayecto» separa las letras | Prueba |

## Decisiones

- Con textos y otros elementos seleccionados se convierten solo los textos.
- El resultado es el mismo contorno que usa la exportación, no una imagen.
- La sombra, el contorno y el reflejo de los acabados van solo en la capa de más abajo, para que no se repitan entre capas.

## TDD

Casos en `crates/gafira-ui/src/vector_ops/tests.rs`, con el prefijo `s170_`.

## Evidencia

- `cargo test --workspace --locked --no-fail-fast`: 4696 pruebas, 0 fallos (2026-12-24).
- En la aplicación: conversión con Alt+Mayús+L en ES y EN; el brillo convertido, comparado ampliado con el del texto, queda casi igual.
- Sin comprobar en la aplicación: convertir mientras se escribe.

## Riesgos y decisiones abiertas

- El difuminado de la sombra de una forma es parecido, no idéntico, al de los efectos de texto.
