# 134 — Plantillas de Instagram (cuadrado) rediseñadas

> **Estado:** in-progress — 2026-12-01 — Las doce plantillas de «Post para Instagram (cuadrado)» rediseñadas y revisadas en vista previa. Pendiente de la revisión del titular. Propuesta del titular.

## Objetivo

Que las plantillas cuadradas de Instagram estén a la altura de las nuevas (specs 132 y 133). Varias usaban formas de relleno (montañas, círculos) en lugar de fotos; ahora llevan fotos, ilustraciones e iconos reales.

## Alcance

- **Mismos archivos y nombres:** las doce conservan su archivo y su nombre, y cambia el diseño.
  - Café de barrio, Consejos en carrusel, Consejo del día y Antes y después.
  - Nuevo producto, Frase en grande, Charla en vivo y Receta.
  - Oferta relámpago, Testimonio, Horario y Episodio de podcast.
- **Las mismas reglas:**
  - Fondos y adornos bloqueados.
  - Fotos en marcos reemplazables.
  - Ilustraciones como imágenes movibles.
  - Iconos de Elementos → Iconos.
  - Una caja por texto.
- **Imágenes:** dos ilustraciones nuevas de los paquetes, «tostada de aguacate» y «bolsas de regalo», autorizadas por el titular como las de la spec 133.
- **Código:** `apps/gafira/examples/templates/instagram.rs`; las funciones anteriores y sus paletas se retiran del generador.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S134-01 | Doce diseños nuevos. | Cada plantilla cuadrada de Instagram abre con su foto o ilustración, en los dos idiomas, y ninguna usa formas de relleno en lugar de una foto. |
| S134-02 | Reglas de diseño. | Fondos bloqueados; ninguna forma cubre el centro de un marco (lo comprueba el generador). |

## Verificación

Revisado en las vistas previas PNG de los 24 archivos.
