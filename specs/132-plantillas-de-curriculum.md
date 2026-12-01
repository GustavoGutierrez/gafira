# 132 — Plantillas de currículum con fotos

> **Estado:** in-progress — 2026-12-01 — Ocho diseños nuevos en español e inglés sustituyen a los cuatro anteriores; probados en la app (se abren con su foto, fondos bloqueados). Pendiente de la revisión del titular. Propuesta del titular.

## Objetivo

Que quien busque un currículum encuentre diseños actuales y variados, listos para cambiar la foto y los textos sin descolocar el diseño.

## Alcance / no alcance

Alcance:

- **Ocho diseños A4**, en español e inglés:
  - Ejecutivo (azul marino y dorado).
  - Chef (crema, tomate y oliva; foto en arco).
  - Programador (grafito y turquesa).
  - Contador (azul).
  - Diseñadora (rosa, con flores).
  - Psicóloga (amarillo y verde, con manchas orgánicas).
  - Asesora financiera (gris y ocre).
  - Marketing (grafito y ámbar).
- **Fotos reemplazables:** cada uno lleva la foto de una persona generada con IA en un marco; soltar otra foto encima la reemplaza y conserva la forma (círculo, rectángulo redondeado o arco).
- **Fondos bloqueados:** columnas, bandas, aros, manchas, flores, barras y puntos de la línea de tiempo están bloqueados para que un clic no los mueva.
- **Editables:** los textos son cajas independientes por bloque; los iconos de contacto y de sección son iconos de Elementos → Iconos.
- **Tipografías de Gafira:** Montserrat, Lato, DM Serif Display, Great Vibes, Cormorant Garamond, Mr Dafoe, League Spartan, Questrial, Poppins y Bebas Neue.
- **Se retiran** las plantillas «Hoja de vida», «Currículum con encabezado», «Currículum en dos columnas» y «Currículum elegante»; la app borra sus copias al abrirse.

No alcance (pendiente):

- Versiones en tamaño carta.
- Segunda página de cada currículum.
- Más profesiones con las otras fotos de la carpeta del titular (chef rubia, chef colombiano, hombre en verde salvia, informático).

## Modelo

- **Fotos:** `assets/template-photos/*.webp`, recortadas a 4:5 alrededor de la cara, 600 × 750 px, WebP calidad 80 (244 KB en total). Se incrustan en cada `.gaf` como recurso por su hash BLAKE3 y se registran en `assets/LICENSES.toml`.
- **Generador:** `apps/gafira/examples/make_templates.rs` con el módulo `examples/templates/resumes.rs`. Ayudas nuevas:
  - `Doc::photo`: un marco con su foto.
  - `Doc::lock_last`: bloquea el último elemento.
  - `Doc::icon`: un icono del panel, con `gafira_ui::icon_geometry`.
- **Para revisar:** `TEMPLATE_ONLY=cv- TEMPLATE_PREVIEW=<carpeta>` genera solo los currículums y guarda cada página en PNG.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S132-01 | Ocho currículums. | El catálogo lista en «Currículum» los ocho, en el idioma de la interfaz, y ya no los cuatro anteriores. |
| S132-02 | Foto reemplazable. | Al personalizar, la foto está en su marco; un clic selecciona el marco y soltar otra foto la reemplaza. Ninguna forma cubre el centro de un marco (lo comprueba el generador). |
| S132-03 | Fondos bloqueados. | Las formas de fondo y los adornos aparecen bloqueados en Capas; los textos, marcos e iconos se pueden mover. |
| S132-04 | Peso. | Cada `.gaf` pesa menos de 120 KB con su foto y su miniatura. |

## Verificación

Probado a mano en la app y en las vistas previas PNG de los dieciséis archivos (español e inglés). Es contenido generado; no hay lógica nueva que exija pruebas, salvo `icon_geometry`, cubierta por la generación (falla si un icono no existe).
