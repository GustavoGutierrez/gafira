# 155 — Archivos `.gaf` más ligeros, sin perder calidad ni información

> **Estado:** in-progress — 2026-12-21 — pedido por el titular. Implementada y con los gates en verde en `feat/155-gaf-mas-ligeros`; falta la prueba del titular.

## Objetivo

Un `.gaf` con solo textos y vectores puede pesar varios megas. Al medir doce archivos reales, el peso no está en las páginas (de 0.2 a 9 KB) sino en dos sitios:

| Archivo | Total | Recursos que no usa ninguna página ni versión | Miniatura |
| --- | --- | --- | --- |
| Documento de texto con una imagen borrada | 4 800 KB | 4 740 KB | 40 KB |
| Prueba de creación en lote | 13 216 KB | 13 172 KB | 28 KB |
| Folleto de varias páginas | 51 016 KB | 43 805 KB | 80 KB |
| Diseño de Navidad | 60 595 KB | 35 446 KB | 273 KB |
| Plantilla pequeña | 457 KB | 0 | 217 KB |

Al borrar o cambiar una imagen, sus bytes siguen dentro del archivo para siempre. La miniatura se guarda sin pérdida.

Resultado esperado: el archivo pesa lo que pesa lo que se ve en él y en sus versiones.

## Alcance / no alcance

Alcance:

- No escribir los recursos incrustados que no nombra ninguna página, secuencia ni dato del documento, ni ninguna versión guardada.
- Miniatura en WebP con pérdida de alta calidad cuando pesa menos que sin pérdida.

No alcance:

- Volver a comprimir las fotos o modelos del usuario: su nombre es el hash de sus bytes y no se tocan.
- Borrar versiones guardadas: son información.
- Cambiar los archivos ya guardados sin que el usuario los guarde.

## Dependencias y supuestos

- Specs 026 (recursos incrustados), 031 (versiones) y 033 (miniatura). Sin dependencias nuevas: `image-webp`, que ya se usa, codifica con pérdida desde la 0.2.5 (hoy está fijada la 0.2.4).
- Ninguna pantalla muestra la lista de recursos de un proyecto, así que quitar los que no se usan no quita nada visible.
- La recuperación guarda una copia entera del proyecto, no una lista de cambios sobre el `.gaf`: no depende de lo que se quitó.

## Decisiones de diseño

- **Se quita al escribir, no al editar.** El documento abierto conserva sus recursos: deshacer un borrado después de guardar funciona, y el siguiente guardado los vuelve a escribir.
- **Usado es todo lo que se nombra.** Se busca el hash en cualquier texto del JSON que se escribe, también en datos que esta versión no conozca. Ante la duda se conserva.
- **El formato no cambia.** Un archivo sin recursos sobrantes ya era válido y el lector ya admite cualquier WebP fijo: las versiones anteriores abren los archivos nuevos.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S155-01 | Recursos sin uso fuera. | Un recurso que nada nombra no está en `assets/`, ni en la tabla del documento, ni en el manifiesto; el archivo se abre y sus páginas son iguales. |
| S155-02 | Nada usado se pierde. | Se conservan los recursos de imágenes, su original, marcos, fondos, mockups, modelos, acabados, códigos QR, clips y nodos de extensión, y los que solo usa una versión. |
| S155-03 | Deshacer tras guardar. | Borrar una imagen, guardar, deshacer y guardar deja la imagen en el archivo. |
| S155-04 | Miniatura ligera. | La miniatura se escribe en el formato que menos pese, se lee con las mismas medidas y se parece a la original (diferencia media pequeña). |
| S155-05 | Mismo documento, mismos bytes. | Guardar dos veces el mismo documento da el mismo archivo. |

## Casos TDD

- `s155_01_*` a `s155_05_*` en `gafira-format` (`tests/lighter.rs` y `src/assets.rs`).

## Evidencia esperada

Pruebas en verde, gates de `AGENTS.md` y el tamaño antes y después de una copia de los archivos medidos, abiertos y guardados.

### Resultados (2026-12-21)

Copias de archivos reales leídas y vueltas a escribir. En todas, las páginas, las secuencias y las versiones se leen iguales.

| Archivo | Antes | Después |
| --- | --- | --- |
| Documento de texto con una imagen borrada | 4 800 KB | 54 KB |
| Prueba de creación en lote | 13 216 KB | 37 KB |
| Lote con imágenes | 22 402 KB | 4 652 KB |
| Folleto de varias páginas | 51 016 KB | 7 147 KB |
| Diseño de Navidad | 60 595 KB | 24 956 KB |
| Modelos 3D, con modelos sin usar | 108 984 KB | 62 786 KB |
| Menú | 5 593 KB | 3 645 KB |
| Plantilla pequeña | 457 KB | 313 KB |
| Objetos 3D, todos en uso | 55 401 KB | 56 056 KB |

El último sube un 1 % porque sus modelos `.glb` ya estaban comprimidos con otro nivel en el archivo original; no tiene recursos sin usar.

- `cargo fmt --check` y `cargo clippy --workspace --all-targets --locked -- -D warnings`: limpios.
- `cargo test --workspace --locked --no-fail-fast`: 4459 pasan, 0 fallan, 4 omitidas.
- `gafira-testkit` con `ports`, `cargo deny --offline check`, pasos de política de CI, `tools/sync_agents.py --check` y `tests/test_gafpack.py`: en verde.

## Riesgos y decisiones abiertas

- Un recurso nombrado de otra forma que no sea su hash en hexadecimal se perdería: todas las referencias del modelo se escriben así, y la prueba S155-02 lo cubre tipo a tipo.
