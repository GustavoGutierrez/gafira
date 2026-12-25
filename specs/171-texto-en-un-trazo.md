# 171 — Texto en un trazo

> **Estado:** in-progress — 2026-12-24 — modelo, dibujo y controles.

## Objetivo

Que una persona dibuje una curva, un arco, una polilínea, un trayecto con la pluma o cualquier forma, y ponga un texto que siga su contorno. El texto se sigue escribiendo y conserva todas sus propiedades; el trazo se sigue pudiendo editar.

## Alcance / no alcance

- **Entra:** curvas, arcos, polilíneas, trayectos de la pluma y de Dibujo, líneas, formas y marcos de foto; texto nuevo o uno que ya está en la página.
- **No entra:** texto dentro de una forma, texto en varios trazos a la vez, deformar las letras (cada letra gira, no se dobla).

## Dependencias

Specs 030, 089 y 106 (contorno, efectos y estilos del texto), 095 (cajas que siguen a sus palabras), 128 y 142 (puntos y herramientas de trazado), 163 (atajos), 169 y 170 (contornos y letras en forma).

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S171-01 | «Añadir texto al trazo» está en el clic derecho, en la barra y en Alt+Mayús+P de un trazo o una forma; deja el texto listo para escribir | En la aplicación, ES y EN |
| S171-02 | Con un texto y un trazo seleccionados, ese texto pasa al trazo con su estilo | Prueba de documento |
| S171-03 | Un trazo sin relleno se vuelve la guía del texto y deja de verse; «Mostrar línea» lo enseña de nuevo. Una forma con relleno o un marco se queda como está y el texto la rodea | Pruebas |
| S171-04 | Cada letra se apoya en el trazo y gira con él; el texto se lee de izquierda a derecha y, en un contorno cerrado, queda por fuera y arriba | Pruebas de geometría |
| S171-05 | Lo que no cabe sigue recto desde el extremo; en un contorno cerrado da la vuelta. Nada se pierde | Pruebas de geometría |
| S171-06 | Letra, tamaño, color, degradado, efectos, espaciado, interlineado, alineación, temas y acabados funcionan igual que en otro texto; «Justificar» reparte las letras por todo el trazo | Pruebas y aplicación |
| S171-07 | Posición, separación, otro lado, mostrar línea, editar puntos y separar del trazo están en la barra y en el panel | En la aplicación |
| S171-08 | La caja abarca el trazo y las letras, y ajustarla no mueve nada en la página, tampoco con giro | Pruebas |
| S171-09 | «Editar puntos» cambia el trazo y las letras lo siguen | Prueba |
| S171-10 | «Separar del trazo» devuelve un texto recto y la línea que era | Prueba |
| S171-11 | El lienzo y PNG, SVG y PDF dibujan lo mismo; en PowerPoint va como formas vectoriales | Pruebas |
| S171-12 | Los archivos sin texto en trazo se guardan igual que antes; un trazo inválido se rechaza al cargar y al editar | Pruebas |
| S171-13 | «Convertir letras en forma» funciona con un texto en un trazo | Prueba |

## Decisiones

- El texto es dueño del trazo: son un solo elemento y no se pueden separar por accidente.
- La separación se mide en partes del tamaño de la letra, para que crezca con ella.
- Un clic dentro de un contorno grande no elige el texto: solo cerca de las letras o del trazo.
- Mientras se escribe, las palabras se ven en el trazo y se editan en un campo bajo el elemento.

## TDD

Casos con el prefijo `s171_` en `gafira-pathops`, `gafira-text`, `gafira-doc`, `gafira-edit`, `gafira-render` y `gafira-ui`.

## Evidencia

- `cargo test --workspace --locked --no-fail-fast`: 4696 pruebas, 0 fallos (2026-12-24).
- `s171_11_a_text_on_a_path_goes_to_powerpoint_as_shapes`, añadida después: pasa; el archivo lleva una forma vectorial y ningún texto suelto.
- En la aplicación, ES: curva dibujada, texto con el clic derecho, escritura en vivo, mover un punto, posición, otro lado, mostrar línea, deshacer, rehacer y separar. EN: círculo relleno con Alt+Mayús+P, controles de la barra, otro lado, estirar la caja y letras en forma.
- Sin comprobar en la aplicación: poner en el trazo un texto que ya existe (hay prueba de documento) y los archivos PNG, SVG y PDF guardados desde el diálogo (hay pruebas de dibujo).

## Riesgos y decisiones abiertas

- Al separar, una línea con degradado vuelve con su color liso.
