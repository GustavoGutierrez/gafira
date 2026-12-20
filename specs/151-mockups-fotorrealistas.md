# 151 — Mockups fotorrealistas

> **Estado:** in-progress — 2026-12-20 — Pedido por el titular. Construida en `feat/151-mockups`: crate `gafira-mockup`, nodo `Mockup`, Elementos › Mockups con los 28 incluidos, inspector, soltar imagen sobre la zona de impresión, exportación y `.gafpack` 1.2; mangas de 360° (perfil v3), panel de edición del diseño y «Rasterizar mockup»; publicada en 2.1.0; falta la aceptación del titular.

## Objetivo

Una categoría **Mockups** en Elementos con fotografías de producto (envases, tazas, bolsas, camisetas) donde el diseño del usuario se incrusta en una superficie calibrada: sigue la curvatura del envase, los pliegues de la tela, la luz, la sombra, la textura y los brillos de la foto. El diseño sigue siendo editable y la foto queda intacta fuera de la zona de impresión. Todo se calcula en Rust, localmente.

Fuente funcional: la especificación «Mockups fotorrealistas» y el «Perfil fotográfico v2» que entregó el titular con el kit de 28 recursos. Perfil v2 manda sobre geometría, mapas y ecuaciones.

## Alcance / no alcance

Alcance:

- Los 28 mockups del kit, incluidos en la app (`assets/mockups/`), con su vista previa.
- Un elemento nuevo `Mockup`: foto base, superficies calibradas y, por superficie, el diseño (una imagen) con sus ajustes.
- Compositor de superficies en Rust: proyección por filas (plano y cilindro), desplazamiento de 16 bits, máscara, modos de luz `base` y `maps`, brillos; luz lineal.
- Elementos › Mockups: rejilla con búsqueda y filtro por categoría; clic inserta, arrastrar suelta donde se suelta.
- Inspector: Diseño (elegir, reemplazar, quitar), Ajustar/Rellenar, posición, escala, giro, opacidad, Restablecer; Avanzado: Pliegues, Reflejos y Textura cuando existan sus mapas.
- Soltar una imagen sobre la zona de impresión pone el diseño.
- Lienzo, PNG, JPEG, PDF y SVG (el mockup sale como imagen, el resto sigue vectorial); PPTX como imagen.
- Paquetes `.gafpack` 1.2 con recursos `type = mockup`, `placement = mockups` y descriptor `gafira.mockup` v2: se listan en la misma categoría.
- El documento guarda la foto, los mapas y el diseño como recursos propios: se reabre sin el paquete.

No alcance (fases posteriores):

- Homografía general del perfil v1 (este lote es todo `rowLinear`).
- Soltar texto, SVG o grupos del lienzo como diseño (se puede usar «Copiar como imagen»).
- Edición del diseño arrastrando dentro de la superficie en el lienzo; la posición se ajusta en el inspector.
- Herramienta de autor para calibrar mockups, GPU, vídeo, tinta blanca sobre prendas oscuras.

## Dependencias y supuestos

- Paquetes `.gafpack` (spec 097), imágenes y recursos embebidos, inspector de marcos (spec 066/148).
- `image` decodifica PNG de 16 bits sin reducirlos.

## Requisitos

| ID | Requisito |
| --- | --- |
| S151-01 | **Descriptor.** `gafira.mockup` versión 2: tamaño, base, categoría, 1 a 8 superficies con `quadPx` (SI, SD, ID, II, bordes superior e inferior horizontales, anchos positivos), `printAspect`, proyección `plane` o `cylinder` (`halfAngleDeg` 1–89) con `mapping = rowLinear`, máscara obligatoria, desplazamiento (`amplitudeUV` 0–0.25, `strength` 0–2), luz (`base` o `maps`, `specularGain` 0–2) y valores por defecto. Versión desconocida o datos fuera de rango: rechazo con motivo. |
| S151-02 | **Mapas.** Mismo tamaño que la base. Máscara gris 8 bits; desplazamiento RGB 16 bits (neutro 32768); sombras, textura y brillos gris 16 bits; leídos como datos, sin gamma. |
| S151-03 | **Proyección.** Fórmulas de fila lineal y cilindro del perfil v2; muestras fuera de [0,1] antes y después del desplazamiento se descartan; ajuste del arte contain/cover con centro, zoom y giro. |
| S151-04 | **Composición.** En luz lineal: `S = min(B, highlights·gain)`, `D = B − S` (base) o `shadows·(1 + (texture − 1)·textureGain)` (maps), `salida = B(1 − fα) + f(P·D + αS)`. Fuera de la máscara o con opacidad cero la foto queda idéntica. Con el arte de prueba del kit el resultado coincide byte a byte con las imágenes de referencia. |
| S151-05 | **Modelo.** `NodeKind::Mockup` con la foto, las superficies (descriptor copiado) y, por superficie, el diseño y sus ajustes. Validación de rangos y de recursos. |
| S151-06 | **Comandos.** Cada cambio del diseño o de sus ajustes es un paso de deshacer. |
| S151-07 | **Render y salidas.** El mockup se dibuja como la imagen compuesta en el lienzo y en cada exportación; sin diseño se ve la foto. |
| S151-08 | **Elementos › Mockups.** Rejilla de los 28 incluidos y de los instalados por paquete, búsqueda ES/EN y filtro por categoría; clic o arrastre inserta. |
| S151-09 | **Inspector y soltar.** Ajustes del requisito de alcance; soltar una imagen sobre la zona pone el diseño. |
| S151-10 | **Paquetes.** Lector 1.1 y 1.2; `mockups` como sección; descriptor validado antes de instalar; un paquete inválido no se instala. |
| S151-11 | **Mangas de 360° (perfil v3).** Descriptor versión 3 con `projection.kind = sleeve360`: cada px de la foto lee U y V de un mapa RGB16; el diseño se repite alrededor y gira con «Giro alrededor»; luces de 8 bits (sombras / 255 × textura / 128 + brillos / 255). Mismos bytes que las referencias del kit. |
| S151-12 | **Editar el diseño.** Vista previa con arrastre y tiradores; «Aumentar», «Ajustar», alineación, «Voltear», «Color» bajo el diseño, «Editar imagen» (ajustes y efectos de imagen) y «Desadjuntar imagen». |
| S151-13 | **Rasterizar.** Clic derecho › «Rasterizar mockup»: una imagen en su lugar con su caja, nombre, opacidad y acabados; un paso de deshacer. |

## Criterios de aceptación

- Insertar un mockup sin diseño y exportarlo da la foto.
- Un diseño en una camiseta sigue los pliegues y deja ver la tela por las zonas transparentes; en un envase se comprime hacia los lados y conserva los brillos.
- Guardar, cerrar y reabrir conserva el mockup y su diseño.

## Casos TDD

- `s151_01_*`: descriptor y validación (crate `gafira-mockup`).
- `s151_03_*`: cilindro u(0)=0, u(0.5)=0.5, u(1)=1, simetría y monotonía; fit contain/cover (QA-07).
- `s151_04_*`: caso numérico 0.52; identidad a opacidad cero y fuera de máscara; paridad byte a byte con la referencia del kit (m01, m24).
- `s151_05_*`: ida y vuelta y validación del nodo (`gafira-doc`).
- `s151_06_*`: propiedad del diseño en un paso (`gafira-edit`).
- `s151_10_*`: manifiesto 1.2 con mockups.
- `s151_a_mockup_is_inserted_and_takes_a_design` (`gafira-ui`): insertar en un paso de deshacer, poner diseño, componer.

## Evidencia esperada

Pruebas `s151_*` en verde, gates de `AGENTS.md`, prueba en la app real y la del titular.

## Riesgos y decisiones abiertas

- Licencia de los recursos: fotos generadas con IA para el titular, que tiene derecho a usarlas en Gafira (registradas en `assets/LICENSES.toml`). Los 28 van incluidos por ser los primeros; los nuevos llegarán en `.gafpack` separados.
- Peso: los 28 recursos suman unos 79 MB en el binario.
- La resolución está fijada por la foto base (627 o 1254 px); exportar más grande no añade detalle.

## Notas de implementación

- `gafira-mockup` (Rust puro, `rayon` por filas): `parse` lee formato y versión antes que el resto; `compose` sigue Perfil v2 con luz lineal en f32 y muestreo bilineal en f64.
- El nodo copia el descriptor y cada archivo entra como recurso del documento; la clave de la imagen compuesta es `MockupNode::shown()` (FNV del nodo serializado). El motor compone en la pasada previa de exportación; el lienzo usa un hilo propio y muestra la última imagen mientras llega la nueva.
- Insertar un mockup o elegir su diseño es una sola `Transaction` (`InsertAsset` + nodo o propiedad): un paso de deshacer.
- `.gafpack` 1.2: `type = mockup`, `placement = mockups`, `definition` apunta al descriptor y sus rutas son relativas a la raíz del paquete; un manifiesto 1.1 con mockups se rechaza.
- La zona de soltar es el cuadrilátero de la superficie, no la máscara.
