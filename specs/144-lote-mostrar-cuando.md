# 144 — Creación en lote: «Mostrar cuando…»

> **Estado:** in-progress — 2026-12-19 — en implementación en `feat/144-mostrar-cuando`: modelo, comparación, resolución, comando e interfaz hechos (`s144_01`–`07`, `s144_09`; tarjeta «Mostrar cuando…» en «Conectar», menú contextual, etiqueta en lienzo y Capas, conteos y bloqueo en «Revisar»); faltan las capturas y la aceptación del titular.

## Objetivo

En «Crear en lote» (spec 104), un elemento o un grupo se muestra en una página resuelta solo cuando los datos de su fila cumplen una condición, como un «SI» de una hoja de cálculo: «Mostrar el sello cuando Aprobado es igual a Sí», «Mostrar la medalla cuando Nota es mayor que 9», «Mostrar el aviso cuando Teléfono está vacío». Así un solo diseño da variantes por fila sin que la persona escriba fórmulas.

## Alcance / no alcance

Alcance:

- Una regla «Mostrar cuando…» por elemento o grupo, con una o varias condiciones unidas por «todas se cumplen» (Y) o «alguna se cumple» (O).
- Condición: columna, operador y valor. Operadores: es igual a, no es igual a, contiene, no contiene, empieza por, termina en, está vacío, no está vacío, mayor que, mayor o igual que, menor que, menor o igual que, entre.
- Comparación numérica cuando los dos lados son números (coma o punto decimal, `1.234,5` y `1,234.5` según el separador de la tabla); si no, comparación de texto sin distinguir mayúsculas ni tildes.
- «Si no se cumple»: ocultar el elemento (por defecto) u ocultarlo y mostrar otro elegido («mostrar esto u otra cosa»).
- Indicador en el lienzo y en Capas para los elementos con regla, y en «Revisar» cuántas filas muestran cada uno.
- La regla viaja en el `.gaf`; el resultado del lote no la lleva (como los campos de la 104).

No alcance: fórmulas libres, funciones de hoja de cálculo, reajuste automático de la maquetación al ocultar (el espacio se conserva), condiciones sobre fechas como fechas (se comparan como texto o número).

## Dependencias

- Spec 104 (hecha) y 143 (conexión por clave de columna en `ElementBase`, resolución por fila en `gafira_bulk::resolve_files`).
- 104 §8, «Ampliación: reglas visuales Mostrar cuando…».

Supuestos: la regla se guarda en `ElementBase` y nombra columnas por su clave, así que renombrar una columna no la rompe. Una regla que nombra una columna que ya no existe se marca en «Revisar» y bloquea la ejecución como un campo desconocido.

## Requisitos

| ID | Requisito | Criterio de aceptación |
| --- | --- | --- |
| S144-01 | Modelo: `ShowWhen { all: bool, conditions: Vec<Condition>, otherwise: Option<NodeId> }` y `Condition { column: key, op, value }` en `ElementBase`, escrito solo cuando existe. | Ida y vuelta JSON igual; un `.gaf` anterior carga sin reglas. |
| S144-02 | Operadores de texto: igual, distinto, contiene, no contiene, empieza por, termina en, sin distinguir mayúsculas ni tildes y sin espacios en los bordes. | «  SÍ » es igual a «si»; «Ana María» contiene «maria». |
| S144-03 | Vacío y no vacío: una celda solo con espacios cuenta como vacía. | « » está vacío. |
| S144-04 | Operadores numéricos: mayor, mayor o igual, menor, menor o igual y entre (incluye los extremos). Si un lado no es número, la condición no se cumple y se avisa en «Revisar». | «9,5» > «9» se cumple; «abc» > «1» no se cumple y se cuenta como aviso. |
| S144-05 | Y y O entre condiciones; una regla sin condiciones siempre se cumple. | Tabla de verdad con dos condiciones. |
| S144-06 | Al resolver, un elemento cuya regla no se cumple no aparece en la página de esa fila (con sus hijos si es un grupo); si tiene «mostrar otro», ese otro se muestra solo cuando la regla no se cumple. | Tres filas: el sello aparece en las que cumplen y el elemento alternativo en las otras. |
| S144-07 | Editar la regla es un paso de deshacer (`SetProperty`), con prueba de propiedades V14. | Aplicar y deshacer devuelve el documento igual. |
| S144-08 | Interfaz: «Mostrar cuando…» en el menú contextual y en el panel del lote abre un editor de frases: «Mostrar cuando [columna] [operador] [valor]», «+ Añadir condición», «Todas / Alguna», «Si no: ocultar / mostrar otro elemento», con la vista previa de la fila actual. | Capturas del editor y de dos filas en la vista previa. |
| S144-09 | Indicador en el lienzo y en Capas para los elementos con regla; «Revisar» dice cuántas filas muestran cada elemento y lista reglas con columnas desconocidas. | Captura; un elemento con columna borrada bloquea la ejecución con «Ir». |
| S144-10 | La vista «Plantilla / Vista previa» y la exportación aplican la regla igual. | La vista previa de una fila coincide con su página exportada. |

## TDD

Casos que deben fallar primero (lógica crítica: modelo, comparación, resolución, comandos):

1. `s144_01`: ida y vuelta JSON y carga de un `.gaf` sin reglas.
2. `s144_02`–`s144_04`: tabla de casos de cada operador, con mayúsculas, tildes, espacios, decimales con coma y punto, y valores no numéricos.
3. `s144_05`: Y, O y regla vacía.
4. `s144_06`: resolución con elementos y grupos ocultos, «mostrar otro» y las ids del resultado válidas.
5. `s144_07`: comando con deshacer y prueba de propiedades V14.

## Evidencia esperada

- Pruebas `s144_*` en verde; gates de `AGENTS.md`.
- Capturas del editor de reglas, del indicador y de la vista previa de dos filas distintas.
- Una exportación en lote de prueba revisada a mano.

## Riesgos y decisiones abiertas

- **Separador decimal:** se deduce de la tabla (si la mayoría de los números usan coma, la coma es decimal). Alternativa: un ajuste por tabla.
- **«Mostrar otro»** apunta a un elemento por su id dentro de la misma página; si ese elemento se borra, la regla vuelve a «ocultar».
- Ocultar no reajusta la maquetación: el espacio queda vacío, como pide 104 §8.
