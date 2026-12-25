<p align="center">
  <!--<img src="docs/manuals/marca/assets/gafira-logo-primary.png#gh-light-mode-only" alt="Gafira" width="240"> #gh-dark-mode-only -->
  <img src="docs/manuals/marca/assets/gafira-logo-dark-background.png" alt="Gafira" width="240">
</p>

<p align="center">
  <a href="https://github.com/GustavoGutierrez/gafira/releases"><img src="https://img.shields.io/github/v/release/GustavoGutierrez/gafira?include_prereleases&sort=semver&label=versi%C3%B3n&color=3FBFA9" alt="Última versión"></a>
  <a href="https://github.com/GustavoGutierrez/gafira/releases"><img src="https://img.shields.io/github/downloads/GustavoGutierrez/gafira/total?label=descargas&color=3FBFA9" alt="Descargas"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licencia-GPL--3.0--or--later-18243B" alt="Licencia: GPL-3.0-or-later"></a>
  <a href="rust-toolchain.toml"><img src="https://img.shields.io/badge/Rust-1.93.1-18243B?logo=rust" alt="Rust 1.93.1"></a>
  <br>
  <img src="https://img.shields.io/badge/plataformas-Windows%20%7C%20macOS%20%7C%20Linux-18243B" alt="Plataformas: Windows, macOS, Linux">
  <img src="https://img.shields.io/badge/idiomas-Espa%C3%B1ol%20%7C%20English-18243B" alt="Idiomas: español, inglés">
  <a href="https://gafira.com/"><img src="https://img.shields.io/badge/web-gafira.com-FF6B57" alt="Web: gafira.com"></a>
  <a href="https://gafira.com/#support"><img src="https://img.shields.io/badge/ap%C3%B3yanos-paquetes%20de%20ilustraciones-FF6B57?logo=gumroad&logoColor=white" alt="Apoya a Gafira: paquetes completos de ilustraciones"></a>
</p>

<p align="center"><a href="README.md">English</a> · <b>Español</b></p>

# Gafira

**Haz visibles tus ideas. Bring your ideas to life.**

Gafira es un programa de diseño gráfico local para todas las personas y creadores de contenido, escrito en Rust (egui). Elige una plantilla, personalízala y compártela. Funciona en Windows, macOS y Linux, en español e inglés. Es software libre y de código abierto bajo la GPL, versión 3 o posterior.

Versión actual: `2.0.0` (ver `CHANGELOG.md`).

Web: <https://gafira.com> (español) · <https://gafira.com/en/> (inglés). Su código está en `website/`.

## Vista previa

<p align="center">
  <img src="assets/splash_screen.jpg" alt="Pantalla de inicio de Gafira" width="640">
</p>

## Qué hace

- **Empezar:** Inicio con búsqueda, diseños recientes y 124 plantillas por idioma (redes sociales, presentaciones, impresos, invitaciones, documentos, web y correo), o un diseño con tu propio tamaño.
- **Diseñar:** 265 formas en 20 secciones (líneas, polígonos, estrellas, flechas, diagramas, bocadillos, nubes, comillas, pinceladas grunge, salpicaduras y rasgaduras), líneas que se conectan a las formas, 46 diagramas prediseñados (flujo, carriles, organigramas, mapas mentales, DAFO, embudos, medidores) que abren hueco a los pasos nuevos, siguen el tema de la página y cuyos medidores tienen un valor, además de los diagramas que guardes, texto con 56 familias tipográficas incluidas (también de firma y góticas) y 43 combinaciones de fuentes artísticas, estilos en palabras elegidas (negrita, cursiva, tamaño, color y degradado), texto curvo, texto dentro de formas y efectos de texto, corrector ortográfico en español e inglés al escribir, dibujo a mano alzada con 16 pinceles, marcos (entre ellos de papel rasgado y páginas y cámaras vintage kawaii) y collage de fotos, tablas (importación de Excel y CSV), gráficos y códigos QR.
- **Color:** un mismo campo de color en todas partes, con cuentagotas y lupa, colores sólidos y degradados, colores del diseño y paletas predefinidas; fondos de página con color, degradado, patrón o imagen.
- **Iconos:** unos 5.100 iconos Tabler (línea y relleno) por categoría, con búsqueda, que se añaden como formas vectoriales.
- **Imágenes:** ajustes no destructivos, filtros, estilos de dibujo (grafito, lápiz de color, acuarela, carboncillo, tinta arquitectónica, ilustración técnica, plano arquitectónico, curvas topográficas, micropunto, grabado, papel raspado, xilografía, semitono, tinta noir), sombras y recortes con formas; quitar el fondo, aumentar la resolución, el borrador mágico y contornos decorados alrededor de las personas de una foto (tiza, crayón, lana, papel rasgado, hilo…) con modelos locales (CPU o GPU); fotos e ilustraciones libres desde el panel Elementos.
- **Degradados, desenfoque y vidrio:** coloca a mano un degradado lineal o radial en el lienzo, arrastra sus extremos y paradas, añade paradas con un clic y ajusta el color y la opacidad de cada una junto a ella; desenfoca un elemento por igual, de forma progresiva de una zona nítida a una suave, o con movimiento, giro o zoom; convierte una forma en vidrio líquido que curva y difumina lo que tiene debajo.
- **Gemas:** convierte cualquier forma en una gema tallada de su color, brillante o escalonada, y pinta con el pincel de gemas: hileras de piedras redondas, corazones, estrellas, gotas y más, de un color o variadas.
- **Actualizaciones:** al abrirse, Gafira avisa si hay una versión nueva; con un clic la descarga, comprueba su firma y su integridad, la instala sin tocar tus proyectos y se reinicia ya actualizada. Se puede desactivar en Ajustes → Acerca de.
- **Pluma y dibujo libre:** dibuja líneas y formas punto a punto (P), con curva suave o a mano alzada (N), ajustadas a pocas curvas editables: clic para esquinas, arrastrar para curvas, clic en el primer punto para cerrar; después se editan los puntos y tiradores de cualquier trazado. Los contornos admiten guiones, puntos, extremos redondos o cuadrados, esquinas redondas o biseladas y flechas o círculos en cada extremo, elegidos con muestras dibujadas en la barra de contexto.
- **Importar PDF:** un PDF entra como diseño editable: cajas de texto con su fuente, tamaño y color, formas, líneas y fotos, cada una como elemento propio; un PDF de varias páginas muestra sus páginas en Biblioteca para añadir una al lienzo o todas como páginas nuevas. Una fuente que Gafira no tiene se sustituye por la más parecida de su biblioteca.
- **Objetos 3D:** importa modelos `.glb` y `.obj` y colócalos como cualquier elemento; con doble clic los giras, mueves, escalas y rodeas con controles sobre el lienzo, vistas rápidas e iluminación, y aplicas. Se dibujan por CPU, se guardan dentro del `.gaf` y se exportan tal como los ve su cámara.
- **Trabajar:** varios proyectos abiertos a la vez en pestañas (reordenar, clic derecho, Ctrl+Tab), y un archivo abierto con Gafira en marcha llega como pestaña nueva de la ventana abierta; redimensionar a la vez varios elementos seleccionados desde la caja que los une y soltar una copia con clic derecho al arrastrar; redimensionar todo el diseño a un tamaño del catálogo o a medida, en el mismo diseño o en una copia, con la composición adaptada a las nuevas proporciones, escalada como una pieza o sin tocar, y una vista previa del resultado; ajustar la página a la selección; temas que cambian los colores y las fuentes de una página o de un diseño por rol, desde un catálogo de paletas y juegos de fuentes o desde una marca; paneles laterales plegables y Ctrl+. para ver solo el lienzo; «Ayuda» con todos los atajos.
- **Efectos:** un mismo panel «Efectos» para formas, textos, imágenes y líneas: veinte relieves con una luz que se gira en el lienzo, texturas y once materiales incluidos con una perspectiva que se ajusta a mano, un efecto artístico con doce medios (lápiz, acuarela, tinta, grabado…), dieciséis tipos de sombra y nueve estilos con nombre, y trece tipos de contorno (doble, discontinuo, ondulado, zigzag, formas, pegatina, neón…) que siguen la silueta real, también la de una foto recortada, y quedan como vectores en PDF y SVG.
- **Recolorear, inclinar, reflejar, pixelar y fundir:** lleva una foto a una paleta de uno a ocho colores, desde blanco y negro hasta duotonos, carteles y un solo color de acento; inclina imágenes, formas y marcos a lo ancho o a lo alto, con ajustes rápidos, controles o sus asas; reflejos pegados a lo visible, también en un PNG transparente; estilos de píxeles para fotos (clásico, luces, mosaico, panal, retro); funde una foto con lo que tiene debajo con una línea, un círculo o un pincel, y mezcla sus colores con 16 modos.
- **Marco con desborde:** un clic pone una imagen con fondo transparente sobre una forma de color y la deja sobresalir por un lado; cambia la forma, el color, el lado y el límite, o dibuja qué partes se ven.
- **Efectos de luz:** catorce luces personalizables, desde el destello de lente y el bokeh hasta la luz de luna, el foco, la aurora boreal, la estela de cometa, la fuga de luz y el anillo luminoso.
- **Organizar:** Capas con arrastrar y soltar, bloquear y ocultar; guías, columnas y filas de guías, márgenes de página, ajuste magnético, reglas, alinear y distribuir; versiones dentro del archivo `.gaf` y recuperación tras un cierre inesperado.
- **Imprimir:** imprime todas o algunas páginas en una impresora del sistema desde Archivo → Imprimir (Ctrl+P), con copias, papel, orientación, escala, escala de grises y doble cara; imprime el mismo PDF vectorial de la exportación.
- **Marca y paquetes:** kits de marca (logotipos, colores, estilos de texto, fuentes) que se comparten como `.gafkit`; paquetes de recursos (`.gafpack`, que también se crean en la app con tus diagramas), con autor firmado y verificado, que se instalan desde Inicio y se desinstalan desde Ajustes o desde su panel.
- **Crear en lote:** conecta una tabla CSV, Excel o pegada a un diseño, pon sus campos en los textos como `{{campo}}` (arrastrando, con botones, desde el clic derecho o con autocompletado) y genera un diseño por fila: un PDF con todo, un PDF por fila, imágenes en cualquier formato de exportación y un `.gaf` editable, en segundo plano con progreso y cancelación. La tabla se guarda dentro del `.gaf`.
- **Clic derecho y copiar estilo:** menú con las acciones comunes en cada elemento y un pincel para copiar el estilo, los efectos o las propiedades (Ctrl+Mayús+C / Ctrl+Mayús+V).
- **Animaciones:** los GIF, APNG, WebP, Lottie, dotLottie y SVG animados se mueven en la página, en los marcos y en pantalla completa; se reproducen, recortan, aceleran, repiten o dejan fijos, y tienen su propia pestaña en Biblioteca.
- **Gafira Clip:** una extensión para Chrome, Edge y Brave que guarda imágenes, SVG, PDF, modelos 3D y capturas de pantalla de la web directamente en Biblioteca, por un puente local sin conexión de red (`apps/gafira-clip`, `gafira-bridge --install`).
- **Exportar:** PNG, JPEG, WebP, AVIF, TIFF (a 300 ppp u otra resolución), SVG, PDF vectorial (CMYK, contraseña) y PowerPoint editable, en segundo plano; o una página cortada por sus guías en piezas numeradas, para carruseles y cuadrículas.

## Descargar

Los instaladores de cada versión están en las [versiones de GitHub](https://github.com/GustavoGutierrez/gafira/releases) y en <https://gafira.com/#download>: instalador y `.zip` portable para Windows, `.dmg` para macOS (Apple Silicon, sin notarizar), `.deb` y AppImage para Linux.

## Apoya el proyecto

Gafira es gratis. Si quieres apoyar su desarrollo, puedes comprar uno de los [paquetes completos de ilustraciones](https://gafira.com/#support): te llevas todas sus ilustraciones y nos ayudas a seguir construyendo Gafira. También puedes contribuir con código, traducciones o reportes de errores (ver `CONTRIBUTING.md`).

## Requisitos

- Toolchain de Rust fijado en `rust-toolchain.toml` (`rustup` lo instala automáticamente).
- Opcional: `cargo-deny`, para comprobar las licencias de terceros con `deny.toml`.

## Compilar y comprobaciones

```
cargo build --workspace --locked
```

Cada commit debe pasar estas tres comprobaciones:

```
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

## Iconos e instalación en Linux

Los iconos de la aplicación y de los archivos `.gaf` se generan a partir de los SVG de la marca (`specs/done/046-application-icon.md`):

```
cargo xtask gen-icons            # escribe assets/app-icon/hicolor/
cargo xtask gen-icons --check    # falla si un icono versionado está desactualizado
```

Instalación por usuario en Linux (no compila nada; `--uninstall` la elimina):

```
cargo build --release --locked -p gafira
packaging/linux/install.sh [ruta/a/gafira]
```

## Paquetes y versiones

| Sistema | Comando | Resultado en `dist/` |
|---|---|---|
| Linux | `packaging/linux/build-packages.sh` | `.deb` y AppImage |
| Windows (o Linux con `mingw-w64` y `nsis`) | `packaging/windows/build.sh` | instalador y `.zip` portable |
| macOS | `packaging/macos/build.sh` | `.dmg`, sin notarizar |

Una etiqueta `v<versión>` en `main` compila Linux y Windows en `.github/workflows/release.yml` y los publica con las notas de `CHANGELOG.md` (spec 090). Ejecuta antes ese workflow a mano sobre `develop`: comprueba los paquetes y deja la caché que usa la etiqueta. macOS (runner `macos-15`) solo se compila cuando el workflow se ejecuta a mano sobre la etiqueta con `macos: true`; añade el `.dmg` a la misma versión. Después de publicar una versión, vuelve a compilar y desplegar la web para que sus enlaces de descarga apunten a la nueva.

## Estructura del repositorio

| Ruta | Contenido |
|---|---|
| `crates/` | Crates de biblioteca `gafira-*` (capas hexagonales verificadas en CI); la interfaz de escritorio es `gafira-ui` |
| `apps/` | Binarios: `gafira` (la aplicación de escritorio) y `gafira-cli` |
| `website/` | La página de gafira.com (Astro, estática, Cloudflare Workers); ver `website/README.md` |
| `specs/` | Specs numeradas (en español): activas en `specs/`, sin empezar en `specs/backlog/`, cerradas en `specs/done/` (índice y siguiente ID libre en `specs/README.md`). Documentos de referencia del producto `00-..07-*.md` (`00-decisiones.md` reúne las decisiones del titular); los cambios, el historial y las capacidades del flujo anterior están en `specs/done/legacy/` |
| `assets/` | Pantalla de inicio, tokens de diseño (`theme/gafira.tokens.json`, que carga `gafira-theme`), catálogos de la interfaz (`i18n/es.toml`, `i18n/en.toml`, compilados en `gafira-i18n`), fuentes y otros recursos de diseño (los logotipos están en `docs/manuals/marca/assets/`) |
| `xtask/` | Tareas del repositorio (`cargo xtask gen-icons`) |
| `packaging/` | Paquetes e integración con el escritorio: `linux/` (`.deb`, AppImage, entrada de escritorio, tipo MIME `.gaf`, `install.sh`), `windows/` (instalador NSIS, `.zip`), `macos/` (`.dmg`) |
| `.agents/` | Skills y el agente `manual-writer`, la fuente única para todos los entornos; `.claude/`, `.opencode/` y `.pi/` enlazan a ella (`python3 tools/sync_agents.py`) |

## Flujo de desarrollo

El agente (Claude Code u otro) implementa las specs directamente, siguiendo `AGENTS.md` y el skill `gafira-specs`:

- Las specs tienen un ID de tres dígitos y un banner de estado (`backlog`, `in-progress`, `done`); `specs/README.md` es el índice.
- TDD para la lógica crítica (modelo de documento, serde y validación, comandos de edición e historial, tiempo, color, geometría y operaciones con trazados, límites, lectura de formatos); pruebas de integración por función para el resto; suite completa y comprobaciones al cerrar la spec.
- El trabajo se hace en una rama corta creada desde `develop` y se fusiona en `develop` cuando pasa sus comprobaciones; el único PR es `develop` -> `main`, que se abre solo cuando el titular lo pide o en un punto digno de versión, y el titular lo revisa y lo fusiona (`docs/adr/0003-develop-integration-branch.md`, `docs/adr/0018-simple-spec-flow.md`).
- `cargo-mutants` es una herramienta opcional para la lógica crítica.

Primera configuración: genera el registro de skills, que no se versiona (`.atl/skill-registry.md`):

```
.agents/skills/skill-registry/refresh.sh
```

La metodología completa (reglas, TDD, comprobaciones, ramas) está en `AGENTS.md` (en inglés).

## Recursos

El audio de `assets/musics/` no se guarda en git (decisión D-10 del titular en `specs/00-decisiones.md`). Guarda ahí tus copias locales y no las incluyas en los commits.

## Licencia

Gafira es software libre: puedes redistribuirlo y modificarlo según los términos de la Licencia Pública General de GNU publicada por la Free Software Foundation, ya sea la versión 3 de la licencia o (a tu elección) cualquier versión posterior (`GPL-3.0-or-later`; ver `LICENSE`, el texto oficial en inglés). Se distribuye sin ninguna garantía.

El nombre, el logotipo y el icono de Gafira no están cubiertos por esa licencia; ver `TRADEMARKS.md`. Los paquetes de ilustraciones (`.gafpack`) llevan su propia licencia dentro de cada paquete. Los crates de terceros deben tener licencias permisivas (`deny.toml`).

¿Quieres ayudar? Lee `CONTRIBUTING.md` (en inglés).
