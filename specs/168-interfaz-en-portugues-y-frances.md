# 168 — La interfaz en portugués y francés

> **Estado:** in-progress — 2026-12-23 — base hecha (I18N-01 a I18N-06, I18N-08 e I18N-13), sin cambios a la vista; siguen el glosario y los textos en portugués de Brasil.

## Objetivo

Que una persona pueda usar toda la aplicación en portugués o en francés, igual que hoy en español o inglés, y que añadir después otro idioma sea sobre todo traducir: sin buscar por el código dónde se daba por hecho que solo había dos.

Se hace en dos partes, en este orden:

1. **Base**: el código deja de suponer «español o inglés». La aplicación se ve y se comporta igual que antes.
2. **Idiomas**: se añaden los textos en portugués y francés.

## Situación medida (2026-12-23)

Lo que ya sirve:

- Los textos de la interfaz están en un archivo por idioma (`assets/i18n/{es,en}.toml`), unos 3.800 textos y 13.500 palabras.
- La compilación falla si a un idioma le falta un texto o si cambian sus `{parámetros}`; una prueba exige las formas de plural de CLDR.
- El idioma se elige en Ajustes y en Ver → Idioma de la interfaz, y cambia sin reiniciar.

Lo que supone dos idiomas:

| Dónde | Qué hay hoy |
| --- | --- |
| `gafira-ports` (`Locale`, `LanguagePreference`) | dos valores; `Locale::ALL` ya da la lista al menú |
| `gafira-i18n` (`build.rs`, `translator`, `resolver`, `format`, `catalog`) | dos catálogos con nombre propio; solo se comparan `es` y `en`; el respaldo es «el otro idioma» |
| `gafira-ui` | textos elegidos con un `bool` («¿español?») en paquetes, ecuaciones, diagramas, mockups y temas |
| `gafira-ui`: tablas, tamaños y descargas | coma o punto decimal, VERDADERO/TRUE y «29,7» decididos por idioma, a mano |
| Paquetes (`Localized`) y mockups (descriptor) | formato de archivo con los campos `es` y `en` |
| Plantillas | la etiqueta de idioma solo admite `es` y `en`; con otro idioma no se vería ninguna de las que tienen idioma |

Contenido propio, fuera del catálogo:

| Contenido | Cantidad |
| --- | --- |
| Emojis: nombres y palabras de búsqueda | todos los de la biblioteca |
| Símbolos | 885 caracteres |
| Textos de los diagramas | unas 385 parejas |
| Ecuaciones, temas y mockups integrados | un catálogo de ecuaciones, los temas y unos 28 mockups |
| Plantillas | 124 por idioma |

## Alcance

- Toda la interfaz en portugués y francés: menús, paneles, diálogos, avisos, errores, atajos, privacidad y «Acerca de».
- Números, fechas, plurales y ordenación según el idioma.
- Detección del idioma del sistema.
- Nombres y búsqueda de emojis, símbolos, ecuaciones, temas, mockups integrados y diagramas.
- Instalador de Windows y ficha de Linux.

## Fuera de alcance

- **Plantillas en portugués y francés**: son 124 diseños por idioma, con textos que hay que ajustar a su espacio y revisar uno a uno. Mientras tanto se ofrecen las inglesas (I18N-08). Irán en otra especificación.
- El sitio web, los manuales y las fichas de tienda.
- Traducir los diseños de la persona.
- Idiomas de derecha a izquierda o con otra escritura.
- Descargar idiomas de interfaz: los cuatro van dentro de la aplicación.
- Reglas de puntuación y errores frecuentes del corrector en los idiomas nuevos. Sus diccionarios ya se descargan (spec 167).

## Dependencias

- D-08 (la aplicación se publica en español e inglés): hay que ampliarla con una decisión nueva al empezar.
- D-64 (formatos regionales), D-142 (diccionarios descargables).
- Spec 167 cerrada o, al menos, integrada: toca los mismos archivos.
- Guía de marca: el glosario de 03 §2 necesita la columna de cada idioma.

## Requisitos

### Base

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| I18N-01 | Una sola lista de idiomas publicados con su etiqueta, su nombre propio y su idioma de respaldo | Ajustes, el menú Ver, el resolutor y los formatos salen de esa lista; no hay otra |
| I18N-02 | Ningún texto se elige con un `bool` ni con «si no es español, inglés» | Un paso de comprobación en CI falla si reaparece fuera de los módulos permitidos |
| I18N-03 | La compilación compara todos los catálogos con el inglés | Quitar una clave o cambiar un parámetro en cualquier idioma detiene la compilación y nombra la clave |
| I18N-04 | El contenido propio puede no tener un idioma: se usa el respaldo, inglés | Un nombre sin francés se lee en inglés; nunca aparece vacío ni como clave |
| I18N-05 | Los paquetes y mockups existentes se abren igual; los campos de idioma nuevos son opcionales | Los paquetes publicados se instalan y conservan su firma; una versión anterior abre un paquete con campos nuevos |
| I18N-06 | La base no cambia nada a la vista | Las pruebas existentes en español e inglés pasan sin cambiar lo que esperan |

### Idiomas

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| I18N-07 | Con el sistema en portugués o francés, de cualquier región, la aplicación arranca en ese idioma; con otro idioma no publicado, en inglés | `pt-BR`, `pt-PT`, `fr-FR` y `fr-CA` se reconocen; `de-DE` da inglés |
| I18N-08 | Las plantillas sin versión en el idioma se ofrecen en inglés | Plantillas y la búsqueda de Inicio no salen vacías; cuando exista la versión propia, sustituye a la inglesa |
| I18N-09 | Decimales, miles y fechas siguen el idioma y la región | 29,7 en portugués y francés; los números de las tablas se leen y escriben con la misma marca |
| I18N-10 | Los plurales tienen todas las formas que pide CLDR | La prueba S15-04 cubre los cuatro idiomas |
| I18N-11 | La búsqueda no exige acentos y entiende el idioma de la interfaz | «coracao» encuentra «coração»; «etoile», «étoile» |
| I18N-12 | Ningún texto se corta ni se sale de su sitio | Revisión en pantalla de los diálogos y paneles en los dos idiomas, al 100 % y al 150 % |
| I18N-13 | Con más de dos idiomas, el atajo pasa al siguiente y el menú marca el actual | Alt+I recorre los cuatro y vuelve al primero |
| I18N-14 | El corrector propone el idioma de la interfaz para los diseños nuevos solo si su diccionario está instalado; si no, ofrece descargarlo | Sin diccionario no se marca nada como error |
| I18N-15 | Un glosario por idioma fija los nombres de herramientas y menús | Cada término del glosario se traduce igual en todo el catálogo |

## Traducción

1. Primero el glosario (página, capa, marco, guía, recorte, relleno, contorno…), que el titular puede revisar de una vez.
2. Después el catálogo por secciones, con el glosario fijado. Tono cercano: «você» en portugués de Brasil y «vous» en francés.
3. Emojis: nombres y palabras de las anotaciones de CLDR, con su licencia en `assets/LICENSES.toml`.
4. Revisión por una persona nativa antes de anunciar el idioma. Sin ella puede publicarse, indicado como «en revisión» en las notas de la versión.

## TDD

Casos que deben fallar primero:

1. I18N-03: un catálogo con una clave de menos, en un idioma que no es español ni inglés, no compila.
2. I18N-04: un nombre sin el idioma pedido devuelve el inglés; con todos vacíos salvo el español, devuelve el español.
3. I18N-05: ida y vuelta de un manifiesto de paquete con y sin los campos nuevos; un manifiesto antiguo produce los mismos bytes.
4. I18N-07: las etiquetas del sistema se resuelven al idioma esperado.
5. I18N-08: el filtro de plantillas con una lista que solo tiene español e inglés devuelve las inglesas; con una francesa equivalente, devuelve esa y no la inglesa.
6. I18N-09: lectura y escritura de `1234,5` y `1.234,5` en portugués, y con espacio fino en francés.
7. I18N-13: el idioma siguiente recorre toda la lista.

## Orden de trabajo

1. Lista única de idiomas y catálogos por lista (`gafira-ports`, `gafira-i18n`).
2. Textos propios con respaldo y sin `bool` (`gafira-ui`, paquetes, mockups, diagramas).
3. Plantillas y formatos; comprobación en CI. Aquí termina la base y puede integrarse sola.
4. Glosario y catálogo en portugués; revisión en pantalla.
5. Glosario y catálogo en francés; revisión en pantalla.
6. Contenido propio, instalador de Windows y ficha de Linux.

## Evidencia esperada

- Suite completa, clippy, formato y políticas de CI.
- Capturas de Inicio, el editor, Exportar, Ajustes, Ecuación y Atajos en los dos idiomas.
- Instalación de un paquete publicado antes de este cambio.
- Tamaño del ejecutable antes y después.

## Avance

**Base (2026-12-23).**

- **Lista única:** `Locale` en `gafira-ports` reúne etiqueta, orden, marcas de los números, contenido propio e idioma del que se toman las plantillas. Ajustes, el menú Ver, el resolutor, los catálogos y la opción `--lang` salen de ella.
- **Compilador como guía:** los textos por idioma se eligen con un `match` completo; al añadir un idioma, el compilador señala cada sitio que falta. Un paso de CI impide volver a comparar con un idioma o usar un `bool`.
- **Catálogos:** cada uno se compara con el inglés. Comprobado a mano: al quitar un texto del español, la compilación se detiene y nombra la clave.
- **Paquetes:** `Localized` conserva los idiomas que no conoce y escribe los mismos bytes cuando solo hay español e inglés.
- **Plantillas:** un idioma puede tomar las de otro, diseño a diseño, hasta que tenga las suyas. Español e inglés no toman ninguna.
- **Búsqueda:** ignora también los acentos del portugués y del francés.

Queda para la parte de idiomas: el contenido propio en portugués y francés (hoy son parejas español e inglés), que irá en un catálogo aparte con el inglés como clave.

## Riesgos

- **Traducción sin contexto**: «Relleno» o «Marco» tienen varias traducciones posibles. Lo reduce el glosario previo.
- **Textos más largos**: el francés suele ocupar más que el inglés; los botones de ancho fijo son lo primero que se rompe.
- **Mantenimiento**: cada función nueva necesitará cuatro textos en lugar de dos, y la compilación lo exigirá.
- **Formato de paquetes**: los paquetes están firmados; cambiar cómo se escribe su manifiesto invalidaría los ya publicados (I18N-05).

## Decisiones

1. **Variante de portugués** (titular, 2026-12-23): el de Brasil (`pt-BR`), también para quien tenga el sistema en portugués de Portugal, con números y fechas de su región.

No quedan decisiones abiertas.
