# 165 — Emojis y símbolos

> **Estado:** in-progress — 2026-12-23 — Implementada en `develop`; falta la prueba del titular.

## Objetivo

Poner emojis a color y caracteres especiales en un diseño sin salir de Gafira ni saber cómo se escriben.

## Alcance / no alcance

- Dos categorías nuevas en Elementos: «Emojis» y «Símbolos» (con las listas «Emoji» y «Caracteres especiales»).
- No entra: emojis a color dentro de una línea de texto. Un emoji se coloca como imagen; escrito con el teclado del sistema en un texto sigue como antes.

## Dependencias

- Noto Emoji `v2026-09-24-unicode18_0` (Apache-2.0), fuentes Noto (OFL 1.1) y datos de Unicode/CLDR (Unicode-3.0), registrados en `assets/LICENSES.toml` y `THIRD_PARTY_NOTICES.md`. Ningún crate nuevo.
- Generadores: `tools/gen_noto_emoji.py` y `tools/gen_symbols.py`.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S165-01 | **Todos los emojis.** Los 3963 de Unicode 18.0, con banderas y tonos de piel, a color y con el detalle del dibujo original | Nueve grupos con vista previa y «Ver todo»; todos los dibujos se abren |
| S165-02 | **Buscar.** Por nombre y palabras en español e inglés, con o sin tildes; también pegando el emoji | «corazon» encuentra ❤️; el nombre exacto sale primero |
| S165-03 | **Tono de piel.** Un selector para todos; clic derecho en un emoji para ver sus tonos | Los que no tienen tono no cambian |
| S165-04 | **Añadir.** Un clic lo pone en la página y un arrastre donde se suelta | PNG de 1024 px sin fondo, a un cuarto del lado menor de la página; un paso de deshacer; se ve nítido también a tamaño pequeño, en el lienzo y al exportar |
| S165-05 | **Caracteres especiales.** 885 en catorce categorías, con nombre y búsqueda | Todos se ven en la lista, en el lienzo y al exportar, también si la fuente del texto no los tiene; «Símbolos» abre siempre en esta lista |
| S165-06 | **Buscar caracteres.** Por nombre, categoría o el propio carácter | «raiz cuadrada» encuentra √ |
| S165-07 | **Insertar.** En el texto elegido, donde estaba el cursor o sobre las letras marcadas; sin texto elegido, uno nuevo | El panel dice a dónde irá; el texto queda abierto para seguir escribiendo; dos seguidos sin texto elegido son dos textos |

## TDD

`git grep s165_`: carga del conjunto, búsqueda, tonos, imagen, lugar del cursor, fuente y orden de las fuentes de reserva.

## Evidencia esperada

Pruebas `s165_*`, puertas de `AGENTS.md`, revisión en la app y prueba del titular.

## Riesgos y decisiones abiertas

- El instalador crece unos 5,8 MB.
- PowerPoint usa las fuentes de quien abre el archivo: un carácter raro puede verse con otra letra.
