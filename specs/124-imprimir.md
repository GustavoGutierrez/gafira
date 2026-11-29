# 124 — Imprimir

> **Estado:** in-progress — 2026-11-29 — en curso en `develop`.

## Objetivo

Imprimir el diseño desde «Archivo → Imprimir…» (Ctrl+P) en la impresora
configurada del sistema, con un diálogo para ajustar la impresión, todas o
algunas páginas y el mismo resultado que el PDF exportado.

## Alcance / no alcance

Alcance:

- «Archivo → Imprimir…» y Ctrl+P (Cmd+P en macOS).
- Diálogo: impresora (la predeterminada primero), «Configurar impresoras…»,
  copias, páginas (todas, actual, rango), papel, orientación, escala
  (ajustar al papel o tamaño real), color o escala de grises, doble cara y
  una vista previa de la primera página en el papel.
- Fidelidad: se imprime el PDF vectorial de la exportación (mismo motor, una
  hoja por página, las páginas ocultas no se imprimen).
- Linux y macOS por CUPS (`lpstat`, `lp`); Windows por la impresora del
  sistema con el programa de PDF instalado.

No alcance:

- Marcas de corte, sangrado e imposición (varias páginas por hoja).
- Gestión de color de la impresora y perfiles ICC.
- Ajustes propios del controlador de cada impresora.

## Dependencias

- `gafira-io-pdf` y `ExportService` (spec 035, FD-57): el PDF y las páginas.
- `gafira-platform`: el sistema (lista de impresoras, envío, ajustes).
- `export.rs`: rango de páginas (`parse_range`) y la tarea en su hilo.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S124-01 | Impresoras | La lista sale del sistema; la predeterminada va primero y elegida; sin impresoras, el diálogo lo dice y ofrece «Configurar impresoras…» |
| S124-02 | Opciones | Copias, papel, orientación, escala, color y doble cara pasan al trabajo como opciones de CUPS |
| S124-03 | Páginas | Todas, actual o rango (`1-3, 5`); las ocultas no se imprimen; un rango inválido no imprime |
| S124-04 | Fidelidad | Se imprime el PDF de la exportación, vectorial, una hoja por página |
| S124-05 | Configurar | «Configurar impresoras…» abre los ajustes de impresoras del sistema |
| S124-06 | Resultado | Al enviarse avisa «Enviado a …»; un fallo dice qué pasó |

## TDD

1. `s124_01_printers_are_read_from_lpstat` (lista y predeterminada).
2. `s124_02_options_become_lp_arguments`.
3. `s124_05_settings_command_per_system`.

## Evidencia esperada

Pruebas en verde y gates de `AGENTS.md`; prueba del titular con su
impresora.

## Riesgos y decisiones abiertas

- Windows imprime el PDF con el programa asociado (verbo «PrintTo»): sin
  un lector de PDF instalado no imprime y se avisa.
- La salida de `lpstat` se lee con `LC_ALL=C` para no depender del idioma.
