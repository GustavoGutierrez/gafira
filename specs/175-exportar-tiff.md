# 175 — Exportar a TIFF y elegir los colores de las imágenes

> **Estado:** in-progress — 2026-12-25 — implementada y probada en Linux; falta la aceptación del titular.

## Objetivo

Quien manda un diseño a una imprenta, a un laboratorio o a un archivo obtiene un TIFF con la resolución que le piden. Y quien recibe el encargo «en Adobe RGB» o «en Display P3» puede cumplirlo, sin que los demás tengan que saber qué es un perfil de color.

## Alcance / no alcance

- Formato TIFF (`.tif`, y también `.tiff` al escribir el nombre): resolución, transparencia, compresión y colores.
- «Perfil de color» en las opciones avanzadas de PNG, JPG, WebP, AVIF y TIFF, siempre con sRGB por defecto.
- Fuera de alcance: colores nuevos. El diseño se hace en sRGB: otro perfil guarda los mismos colores de otra manera. Tampoco hay perfiles ICC de imprenta (el CMYK es el directo del PDF), TIFF de varias páginas ni archivos ICC propios.

## Dependencias

Specs 030, 039, 087 y 164. Librerías `tiff` (nueva) y `moxcms` (ya estaba, por `image`), las dos en Rust.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S175-01 | Resolución. | 300 ppp por defecto; también 600, 240, 150, 120, 96, 90, 72 o una escrita, de 36 a 1200. El diseño mide lo mismo en papel: cambian los píxeles. |
| S175-02 | El archivo lo dice. | El TIFF lleva su resolución en pulgadas, para que otro programa lo coloque a su tamaño. |
| S175-03 | Compresión. | LZW por defecto, ZIP o ninguna; ninguna pierde un píxel, tampoco con transparencia. |
| S175-04 | CMYK. | En TIFF, con la misma regla que el PDF y sin transparencia. |
| S175-05 | sRGB. | Es lo que sale sin tocar nada, y el archivo lo dice: perfil ICC en TIFF, JPG y WebP; el bloque `sRGB` en PNG. |
| S175-06 | Fidelidad. | Leído con el perfil del archivo, cada color es el del diseño y un gris sigue siendo gris. |
| S175-07 | Canales y bits. | Un canal en grises; 16 bits en Rec. 2020 y ProPhoto RGB. |
| S175-08 | Imágenes para pantalla. | PNG, JPG y WebP incluyen el perfil elegido, también con «Comprimir» y sus paletas. |
| S175-09 | Páginas grandes. | Una página de más de 8192 px por lado, hasta 16 384, se exporta entera en cualquier formato de imagen, con los mismos píxeles que si se dibujara de una vez. |

## Diseño

| Perfil | PNG, JPG, WebP | AVIF | TIFF | Por qué |
| --- | --- | --- | --- | --- |
| sRGB | sí, por defecto | sí, por defecto | sí, por defecto | Es lo que suponen las webs, las redes y casi todas las pantallas. |
| Display P3 | sí | no | sí | Móviles y ordenadores recientes. |
| Adobe RGB | sí | no | sí | Lo piden algunos laboratorios e imprentas. |
| Escala de grises (Gray Gamma 2.2) | sí | sí | sí | Impresión en blanco y negro. |
| CMYK | no | no | sí | Faltaba en la lista pedida y es lo que más pide una imprenta. |
| Rec. 2020 y ProPhoto RGB | no | no | sí, 16 bits | Con 8 bits sus degradados se ven a franjas; no son para compartir. |

- AVIF solo ofrece sRGB y grises porque su librería no permite declarar otros colores. WebP y AVIF no tienen canal de gris: guardan los grises en sRGB.
- La conversión está en `color.rs` y la usan todos los exportadores de imagen. La opción es `color_space`.
- La transparencia del TIFF se escribe como cuarto canal del color. El canal extra de la librería calculaba mal la diferencia entre píxeles y estropeaba los archivos comprimidos (S175-03).

## Evidencia

- `cargo test -p gafira-io-image s175` y `cargo test -p gafira-ui s175`.
- Archivos de los siete perfiles, con y sin transparencia, abiertos con ImageMagick y Pillow: resolución, canales, bits y nombre del perfil correctos. Convertidos a sRGB con LittleCMS, el error medio de los TIFF es menor de 1 sobre 255.
- En pantalla, en Linux, en español y en inglés: el diálogo con TIFF, sus siete perfiles y los cuatro de PNG. Una página de 1920 × 1080 px a 600 ppp (12 000 × 6750 px) se calcula en unos 25-30 segundos, en segundo plano.
