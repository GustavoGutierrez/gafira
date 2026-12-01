# 133 — Plantillas de redes, impresos y web

> **Estado:** in-progress — 2026-12-01 — 36 diseños nuevos en español e inglés generados y revisados en vista previa; las cinco tarjetas anteriores, retiradas. Pendiente de la revisión del titular. Propuesta del titular.

## Objetivo

Más plantillas de calidad, con la misma idea de diseño que los currículums de la spec 132: una idea por pieza, fotos e ilustraciones reales en su sitio, fondos bloqueados y cajas de texto listas para cambiar.

## Alcance / no alcance

Alcance:

- **Post de Facebook (horizontal), cuatro:** jueves de pizza, viaje al Caribe, taller de IA y flores para mamá.
- **Post para LinkedIn, cuatro:** estamos contratando, año en cifras, consejo profesional y ponente de cumbre.
- **Miniatura de YouTube, cuatro:** pollo asado, vlog de viaje, tutorial de Excel y rutina de ejercicio.
- **Volante (A4, vertical), cuatro:** asadero, pizzería, floristería y cafetería, con menú o servicios.
- **Encabezado de correo, cuatro:** boletín de cafetería, rebajas de fin de año, invitación de grado y bienvenida.
- **Banner web, cuatro:** viajes, domicilios, floristería y curso.
- **Tarjeta de presentación, doce**, que reemplazan a las cinco anteriores («Tarjeta de presentación», «Tarjeta minimalista», «Tarjeta de panadería», «Tarjeta con foto», «Tarjeta de estudio»): monograma, arquitecto, barbería, inmobiliaria, constructora, tecnología, cosmética, marketing, artística, ejecutiva, elegante y con foto.
- **Imágenes:**
  - Dieciséis ilustraciones sueltas de los paquetes de Gafira (comida, flores, ramas y emblemas), autorizadas por el titular el 1 de diciembre de 2026.
  - Cinco fotos de personas y lugares generadas con IA.
  - Las fotos de personas de la spec 132.

No alcance (pendiente):

- Versiones en tamaño carta de los volantes.
- Más tamaños de la misma pieza (historia, post cuadrado) a partir de estos diseños.

## Modelo

- **Imágenes:** en `assets/template-art/*.webp`, a lo sumo 640 px (960 px las fotos de paisaje), WebP calidad 80. Cada `.gaf` incrusta solo las que usa.
- **Licencias:** en `assets/LICENSES.toml`, las ilustraciones con la licencia de su paquete y la autorización del titular; el resto de cada paquete sigue siendo exclusivo.
- **Generador:** `apps/gafira/examples/make_templates.rs` con los módulos:
  - `templates/kit.rs`: ayudas compartidas, como píldoras, velos, polígonos y discos bloqueados.
  - `templates/social.rs`, `templates/flyers.rs`, `templates/web.rs` y `templates/cards.rs`: los diseños.
- **Ayudas del generador:** `Doc::image` añade una ilustración como imagen movible; `Doc::photo` acepta cualquier imagen de la tabla `PHOTOS`.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S133-01 | Treinta y seis diseños. | Cada tipo lista sus plantillas nuevas en los dos idiomas; las cinco tarjetas anteriores ya no aparecen. |
| S133-02 | Fondos bloqueados y textos editables. | Fondos, bandas, discos y adornos están bloqueados. Textos, fotos e ilustraciones se pueden mover. Ninguna forma cubre el centro de un marco de foto (lo comprueba el generador). |
| S133-03 | Imágenes incrustadas. | Cada plantilla abre con sus imágenes; `s91_09` abre todas con un almacén que acepta los recursos. |

## Verificación

Revisado en las vistas previas PNG de los 72 archivos (`TEMPLATE_PREVIEW`). Es contenido generado; la lógica nueva (`Doc::image`, `Doc::embed`) se ejercita al generar y en `s91_09`.
