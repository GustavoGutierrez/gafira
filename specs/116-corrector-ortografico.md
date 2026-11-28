# 116 — Corrector ortográfico al escribir

> **Estado:** in-progress — 2026-11-28 — S116-01..06 con pruebas (`git grep s116_`); fmt, clippy, `cargo test --workspace --no-fail-fast`, `cargo deny check` y V5/V12/ARQ-107 en verde; pendiente de que el titular lo pruebe en la app.

## Objetivo

Mientras se escribe en una caja de texto o en una forma con texto, las palabras mal escritas aparecen subrayadas con una línea ondulada roja. Un clic derecho sobre una de ellas ofrece la forma correcta, y el diccionario es el del idioma activo de la interfaz (español o inglés). Decisión del titular: D-131.

## Alcance / no alcance

Alcance:

- Crate de dominio `gafira-spell` (sin dependencias de otros crates de Gafira): palabras de un texto, comprobación y sugerencias con `spellbook` y los diccionarios de `assets/dictionaries/{es,en}` dentro del binario.
- Palabras: tramos de letras por índice de carácter; un apóstrofo entre letras queda dentro (`don't`); se saltan los tramos con dígitos (`mp3`, `25`) y los campos de «Crear en lote» (`{{clave}}`, 104).
- Al escribir (055, 106, 115), una línea ondulada roja (`error.border`) bajo cada palabra desconocida, también si la palabra se parte en dos líneas; se vuelve a comprobar solo cuando cambian las palabras.
- Clic derecho sobre una palabra marcada: hasta 5 formas, la más probable primero, y «Ignorar». Elegir una forma la sustituye y se sigue escribiendo; «Ignorar» la quita de las marcas hasta cerrar Gafira. Sin formas, «Sin sugerencias».
- El idioma es el de la interfaz (`Locale::Es` → español, `Locale::En` → inglés). El diccionario se carga la primera vez que se escribe (una fracción de segundo).
- Las marcas solo se ven al escribir: no se dibujan en el lienzo en reposo ni salen en ninguna exportación.

No alcance:

- Idioma por texto, diccionario personal guardado y desactivar el corrector en Ajustes.
- Más idiomas y variantes regionales (`es-MX`, `en-GB`).
- Celdas de tabla (081).

## Dependencias

- D-129, D-131; specs 055, 104, 106, 115.
- Crate nuevo `gafira-spell` con fila V5 (`-`) y `clippy.toml` (V12); dependencias `spellbook` 0.4 (MPL-2.0, excepción en `deny.toml`) y `foldhash` 0.2 (Zlib), con semilla fija para que las sugerencias salgan siempre en el mismo orden.
- `assets/dictionaries/` registrados en `assets/LICENSES.toml` (ARQ-75).

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S116-01 | Las palabras de un texto. | «Hola, mundo» da 0..4 y 6..11; acentos, `don't`, `rock’n’roll`, comillas fuera; «Hola {{nombre}}, 25 años y mp3» da «Hola», «años», «y». |
| S116-02 | Español. | «Hola mundo, la canción de los árboles» y «Casas pequeñas» sin marcas; «Hola munod, una cancion» marca «munod» y «cancion». |
| S116-03 | Inglés. | «Hello world, don't stop the songs» sin marcas; «Hello wrold and frends» marca «wrold» y «frends». |
| S116-04 | Sugerencias. | «munod» ofrece «mundo» y «wrold» ofrece «world»; como mucho `max`; iguales cada vez; con `max = 0`, ninguna. |
| S116-05 | Sustituir y la línea ondulada. | `replaced` cambia solo los caracteres de la palabra; la onda va de un extremo al otro, sube y baja y no retrocede. |
| S116-06 | Por el editor. | Escribiendo «munod» con la interfaz en español, queda marcada 0..5; un clic derecho sobre ella abre el menú con «mundo», sin el menú del elemento y sin dejar de escribir; ignorada, ya no se ofrece. |

## TDD

- `gafira-spell` (`tests/spell.rs`, S116-01..04): escritos antes que el código y fallaron los cuatro con la implementación vacía (`words` y `misspelled` vacíos, `suggestions` vacía).
- La parte de la interfaz (`spell::tests` S116-05, `editor::tests` S116-06) se escribió justo después del código, no antes: no es lógica crítica según `AGENTS.md`, pero queda registrado.
- Sin prueba automática: hacer clic con el ratón sobre una forma del menú (la posición del menú emergente no se conoce en la prueba). Prueba manual: escribir «munod», clic derecho, elegir «mundo» → la caja dice «mundo» y se sigue escribiendo; deshacer lo devuelve como una sola edición.

## Evidencia esperada

`cargo test -p gafira-spell -p gafira-ui --locked` con `git grep s116_`; `cargo deny check`; pasos V5/V12 de `ci.yml`; puertas de `AGENTS.md`.

## Riesgos

- Los nombres propios y la jerga salen marcados; «Ignorar» lo resuelve por sesión, y el diccionario personal queda para más adelante.
- El idioma es el de la interfaz: un texto en inglés con la interfaz en español sale marcado.
