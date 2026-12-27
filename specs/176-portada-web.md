# 176 — Una portada que explica qué se puede crear

> **Estado:** in-progress — 2026-12-26 — en curso en `feat/176-web-e-infografias`.

## Objetivo

En diez segundos, quien visita gafira.com reconoce una aplicación de diseño para computador, identifica un trabajo suyo y sabe cómo empezar.

## Alcance / no alcance

Alcance: portada, cabecera, orden de las secciones, tres ejemplos descargables, descarga y preguntas frecuentes desde una sola fuente, novedades y páginas de caso de uso.

No alcance: comparaciones con otras aplicaciones, cifras de usuarios, MP4 (la 2.6.0 no lo exporta), prueba con cinco personas y medición de dos semanas (las hace el titular).

## Dependencias

Spec 099 (sitio), 104 (lote), 151 (mockups), 153 (diagramas). Versión de referencia: 2.6.0.

## Inventario

| ID | Estado antes | Archivo | Cambio mínimo |
| --- | --- | --- | --- |
| W1 | Parcial: título genérico, sin prueba del resultado | `Hero.astro`, `ui.ts` | Textos nuevos y captura de la etiqueta y el envase |
| W2 | Parcial: diecisiete secciones seguidas por versión | `Landing.astro`, `Header.astro` | Agrupar por trabajo; cronología en Novedades |
| W3 | Ausente | — | Tres `.gaf` probados, con pasos y resultado |
| W4 | Parcial: versión y tamaños desde la publicación; la nota de Windows sugería saltarse el aviso | `Download.astro`, `release.ts` | Requisitos, procedencia, verificación y preguntas frecuentes |
| W5 | Ausente | — | Tres páginas de caso de uso por idioma |

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S176-01 | Primer pantallazo. | El titular pidió conservar el texto y las capturas que se turnan de la portada anterior (2026-12-26); se añade la captura real de la etiqueta y el envase; en móvil la acción principal va antes de la imagen. |
| S176-02 | Navegación. | Funciones, Ejemplos, Recursos, Aprender y Descargar; las anclas anteriores siguen llevando a su contenido. |
| S176-03 | Ejemplos. | Etiqueta en un envase, ciclo del agua y diplomas desde Excel: `.gaf`, resultado, tres pasos, versión mínima, tamaño, fuentes y condiciones. Cada archivo abre en la 2.6.0 con un perfil limpio. |
| S176-04 | Descarga. | Versión, sistema, arquitectura, formato, tamaño y dirección salen de la publicación; el sistema se puede cambiar; nunca se sugiere ignorar un aviso del sistema. |
| S176-05 | Lo que se puede exportar. | Las preguntas frecuentes y los formatos salen de una lista comprobada, no del número de versión. |
| S176-06 | Comprobación. | La compilación falla con un enlace interno roto, un archivo de ejemplo ausente o un texto pendiente. |
| S176-07 | Casos de uso. | Diplomas desde Excel, diagramas educativos y mockups de envases, con título, pasos, límites, dirección localizada, canonical y hreflang. |
| S176-08 | Acceso. | Sin desplazamiento horizontal a 360, 768 y 1440 px; teclado, foco visible, Escape cierra lo que se abre; reducción de movimiento. |

## Evidencia

- `npm run build`: 0 errores de `astro check`, 3 pruebas de Node, 19 páginas y `check-site` sin enlaces, archivos, anclas ni idiomas rotos.
- Pruebas `s176_03_*`: generan los tres proyectos en los dos idiomas con el motor real. En la 2.6.0 distribuida, con perfil limpio, se abrieron la etiqueta (es, en), el ciclo del agua (en) y los diplomas (es); faltan por abrir a mano el ciclo del agua (es) y los diplomas (en).
- Navegador a 360, 720, 768 y 1440 px: sin desplazamiento horizontal, errores ni peticiones externas; el menú se abre con el teclado y se cierra con Escape; las capturas se turnan, se pausan y se eligen por pestaña; sin consentimiento no hay peticiones de analítica.
- El titular aceptó la portada el 2026-12-26.
- Pendiente del titular: confirmar las condiciones de los ejemplos y publicar.

## Riesgos y decisiones abiertas

- Por decisión del titular (2026-12-26) la portada recupera el hero con capturas que se turnan y sus secciones visuales. Cada versión se resume allí en una tarjeta con imagen y se explica en Novedades; los paquetes, la extensión y la colección se resumen y viven en Recursos.
- El precio y las condiciones se toman de `LICENSE`, `TRADEMARKS.md` y la página de paquetes.
- La prueba con cinco personas y la comparación de dos semanas quedan para el titular.
