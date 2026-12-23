# 167 — Corrector ortográfico, idiomas y pegado de texto

> **Estado:** in-progress — 2026-12-23 — Implementada en `feat/167-corrector`; falta la prueba del titular.

## Objetivo

Que cualquier persona vea y corrija los errores de sus textos con un clic, use más de un idioma en el mismo diseño y pegue un párrafo sin que se convierta en una línea que se sale de la página.

## Alcance / no alcance

- Marcas en el texto que se escribe, menú de sugerencias, idioma por fragmento, texto o documento, diccionarios que se descargan, contador de errores y pegado como párrafo.
- Puntuación y errores frecuentes con reglas propias. No es un corrector de gramática completo: solo señala lo que casi nunca es correcto, porque una marca sobre un texto bueno molesta más que un error sin marcar.
- No entra en esta entrega: panel lateral de revisión, diccionario del proyecto, «Cambiar todas», autocorrección, pegado de HTML con formato (el texto plano ya conserva los párrafos), idiomas recientes, quitar diccionarios o palabras añadidas desde Ajustes, y revisión del texto de las tablas.

## Dependencias

- `gafira-spell` (spec 116): sin red ni disco. Diccionarios incluidos: español e inglés de Estados Unidos.
- Descargas por HTTPS desde un CDN público, solo cuando la persona las pide (D-142). Cada archivo se comprueba por tamaño y SHA-256 contra el catálogo que lleva la app.
- Licencia de cada diccionario: la del autor; se ve al pasar el puntero por el idioma. No se distribuyen con Gafira.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S167-01 | **Marcas.** Línea ondulada roja bajo cada palabra desconocida y verde bajo los errores de puntuación, y resaltado al pasar el puntero con «Haz clic para ver las sugerencias» | Contrastan con la página en modo claro y oscuro; la palabra que se está escribiendo no se marca hasta 0,4 s después; no salen en la exportación |
| S167-02 | **Menú.** Un clic, el clic derecho o Mayús+F10 abren las sugerencias (hasta cinco, la primera en negrita), «Omitir una vez», «Omitir todas», «Agregar al diccionario», «Idioma de revisión…» y Cortar, Copiar y Pegar | Cada fila ocupa una línea; el ancho sale de medir la fila más larga; el menú se abre hacia donde hay sitio; ↑, ↓, Intro y Esc funcionan |
| S167-03 | **Fuera de un error.** El clic derecho en el texto abre las acciones habituales | Las letras elegidas siguen elegidas |
| S167-04 | **Corrección.** Reemplaza solo esa aparición, con su formato y su idioma | Un paso de deshacer; el cursor queda detrás de la palabra |
| S167-05 | **Idioma por fragmento.** Cada fragmento guarda su idioma (`es-CO`, `en-US`…) en el `.gaf` | Se conserva al editar, copiar, guardar y abrir; los proyectos anteriores abren igual |
| S167-06 | **Lo que se escribe.** Hereda el idioma de las letras de al lado, o el que se eligió con el cursor allí | El texto anterior no cambia |
| S167-07 | **Idioma del documento.** | Un paso de deshacer; los textos con idioma propio lo conservan |
| S167-08 | **Selector.** El botón del idioma, abajo a la izquierda, abre «Idioma de revisión»: para el texto elegido, lo que se escriba, los textos seleccionados o todo el documento; con búsqueda por nombre o código y «No revisar» | Cancelar no cambia nada; al cerrar se vuelve al texto con las mismas letras elegidas; los textos bloqueados no cambian |
| S167-09 | **Herencia.** Fragmento, documento, idioma detectado (si está activado) e idioma de Gafira, en ese orden | La detección pide tres palabras o más y nunca sustituye un idioma elegido |
| S167-10 | **Diccionarios.** Se descargan desde el selector, con tamaño, progreso, cancelar y reintentar | Sin conexión se dice por qué y no cambia nada; sin diccionario no se marca ninguna palabra y la barra ofrece descargarlo |
| S167-11 | **Diccionario personal.** «Agregar al diccionario» vale en todos los proyectos y en todas las variantes de ese idioma | La palabra deja de marcarse al instante |
| S167-12 | **Contador.** «N posibles errores» de todo el documento; un clic o F7 va al siguiente y abre su menú | Los textos bloqueados u ocultos no cuentan; F7 se puede cambiar en «Atajos de teclado» |
| S167-13 | **Lo que no se revisa.** Direcciones web, correos, menciones, etiquetas, campos entre llaves, identificadores y colores | No se marcan |
| S167-19 | **Pegado.** Un texto largo entra como una columna: 60 % del ancho útil, o 65 letras si es menos; uno corto queda tan ancho como sus palabras | Dentro de la página; igual a cualquier zoom; sin saltos de línea añadidos; un paso de deshacer |
| S167-19 b | **Pegar dentro de un texto.** El que crece a lo ancho pasa a párrafo, nunca más estrecho que antes; uno con ancho propio lo conserva | El texto curvo no cambia |
| S167-20 | **Espacios y signos.** Espacios de más, espacio antes de un signo y coma pegada a la palabra siguiente | Horas, decimales, puntos suspensivos y sangrías no se marcan; en francés no se aplica |
| S167-21 | **Signos de apertura.** Falta «¿» o «¡», solo en español | Una pregunta puede seguir en la línea siguiente |
| S167-22 | **Palabra repetida.** «para para» | «no no», «muy muy» o «had had» no se marcan |
| S167-23 | **Errores frecuentes.** «haber si», «voy ha», «de el», «could of», «a apple»… | «de El Salvador» o «an hour» no se marcan |

## TDD

`git grep s167_`: idioma por fragmento y del documento, reemplazo con formato, qué es una palabra, diccionarios desde archivos, detección, herencia, palabras personales, reglas de puntuación, menú con teclado, vuelta del selector al texto y pegado.

## Evidencia esperada

Pruebas `s167_*`, puertas de `AGENTS.md`, revisión en la app (claro y oscuro, español e inglés, descarga real, sin conexión) y prueba del titular.

## Riesgos y decisiones abiertas

- Las variantes regionales del español se descargan aparte; la incluida es la general.
- Bretón, turco, esperanto y vietnamita no están: sus diccionarios no cargan bien con el motor actual.
- «Omitir una vez» se olvida al cerrar el proyecto.
