# 163 — Atajos de teclado personalizables y «Acerca de» como modal

> **Estado:** in-progress — 2026-12-23 — implementada en `develop`; falta la prueba del titular.

## Objetivo

Que cualquiera pueda cambiar un atajo pulsando las teclas nuevas, sin pisar otro por accidente, y que la lista completa se lea con comodidad. «Acerca de Gafira» se abre encima de lo que se está haciendo, sin salir del editor.

## Alcance / no alcance

Alcance: la ventana «Atajos de teclado» de «Ayuda», los atajos de las acciones que lista, y la ventana «Acerca de Gafira».

No alcance: teclas que dependen del contexto (Esc, Intro, Supr, flechas, las de una tabla, la presentación o el borrador), gestos del ratón, varios juegos de atajos, exportarlos o importarlos.

## Dependencias

- Ajustes en `settings.json` (spec 009) y su lector tolerante.
- Imagen de la pantalla de inicio (03 §7.10) y actualizaciones (spec 131).

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S163-01 | Una sola tabla de acciones con su nombre fijo, sus teclas y su grupo | Ningún nombre ni combinación se repite |
| S163-02 | Las teclas elegidas hacen la acción y las originales dejan de hacerla; menús y ayudas muestran las elegidas | Sin cambios, todo funciona como antes |
| S163-03 | Al escribir un texto, una letra sola es una letra; las acciones del lienzo no toman sus teclas | Ctrl+A en un texto selecciona el texto aunque «Seleccionar todo» haya cambiado |
| S163-04 | Una combinación en uso se avisa con el nombre de la acción y lo que pasará; nada cambia hasta «Usar aquí» | La otra acción queda «Sin atajo», o conserva sus teclas principales si solo se tomó la segunda forma (Ctrl+Y) |
| S163-05 | Las teclas del portapapeles, del sistema y del lienzo no se pueden asignar, y se dice | Cortar, Copiar y Pegar llevan candado |
| S163-06 | Los cambios se guardan solos en `settings.json`; lo que no se entiende cuenta como original | Sin cambios no se escribe nada |
| S163-07 | «Copiar estilo» y «Pegar estilo» también se pueden cambiar | — |
| S163-08 | Con la ventana abierta, el lienzo no recibe teclas; al grabar, tampoco la ventana | Supr no borra lo seleccionado; Esc cancela la grabación y luego cierra |
| S163-09 | Buscar por nombre, sin tildes, o por teclas | «ctrl+d» encuentra «Duplicar» |
| S163-10 | «Acerca de Gafira»: imagen de inicio sin deformar, versión, licencia, actualizaciones, sitio web e informar de un problema | Se cierra con Esc, con «Cerrar» o con un clic fuera |
| S163-11 | Todas las opciones de los menús Archivo, Edición, Ver, Redimensionar y Ayuda, las de los menús de página y de elemento, «Exportar», «Historial» y las pestañas de herramientas tienen atajo de fábrica, se muestra a su lado y se puede cambiar | Alt+1…Alt+8 abren las herramientas; Ctrl+E exporta; ninguna choca con otra |

Quedan sin atajo las opciones que solo existen para un tipo de elemento o dependen de los datos cargados (separar la foto, imagen como fondo, conectar una columna).

## Diseño

`shortcuts::filter` corre sobre la entrada cruda antes de que la lea ninguna pantalla: convierte las teclas elegidas en las originales y descarta las que se movieron. Los sitios que atienden cada acción no cambian.

## Riesgos y decisiones abiertas

- El sistema operativo puede quedarse con una combinación antes de que llegue a Gafira; en ese caso no se graba nada.
- Ajustes → Acerca de se conserva: tiene las licencias de las fuentes.
