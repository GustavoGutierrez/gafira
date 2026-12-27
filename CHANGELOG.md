# Changelog

All notable changes to Gafira are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- A note beside the maps, in «Infografías» and in the settings of a map: the borders are those of Natural Earth and take no position on the sovereignty of any territory.

## [2.7.0] - 2026-12-26

Turn a sheet of numbers into an infographic: figures, maps, mini charts and lists that you update next month without redoing the design.

### Added

- «Infografías» in Elementos (spec 177): result cards, progress bars, rings, gauges, pictograms and comparisons, with a goal, a unit and the change against a reference. The search finds charts and diagrams too, and «Ver todo» opens their panels.
- Maps coloured by data: the world, seven regions and 23 countries by their divisions, 31 in all. Each place is known by its code or its name in Spanish or English; the ones without a value are shown in grey, never as a zero. The borders are those of Natural Earth.
- Heat maps, and six mini charts (line, area, bars, balance, ring and share) to go beside a number.
- Eight list blocks: numbered steps, tips, cards, big numbers, steps in a row, tasks, bands and reasons. «Añadir elemento» and «Quitar el último» change how many items there are, and the rest makes room.
- Charts linked to a sheet: choose an Excel or CSV file, a key and a field. Next month «Actualizar datos» shows what changes before applying it, in one step. The design keeps a copy, so it opens without the file, and «Guardar copia para compartir…» leaves the sheet and its path out.
- Tall pages in sections: when one grows, the ones below move down. Divide them into pages or a carousel without cutting an element in two.
- Charts take a reference line, notes about difficult data and a colour for each name that stays when the rows are reordered.
- Twelve infographic templates in Spanish and in English.

### Changed

- The website has a new home page, with editable examples, guides and pages of news and resources, and two new free packs of icons for architecture diagrams.

### Fixed

- Icons of several colours, and any group, take connectors as the others do: arrows come out of their four sides, a connector let go over one sticks to the whole icon, and it follows it.
- An installed package with many icons can be scrolled to its last one in Elementos → Iconos: its list was cut at the end of the panel.
- The colour and the eyedropper of the columns and rows in the data table of a chart are seen whole.

## [2.6.0] - 2026-12-25

Bring your designs to life with animated images and page transitions, make text follow a curve, and export TIFF for the print shop.

### Added

- «Convertir letras en forma» (spec 170): right-click a text box and its letters become vector shapes you can reshape, join and cut. They keep their place, colours, gradients and effects. Also in the bar, in Edición and with Alt+Shift+L.
- «Añadir texto al trazo» (spec 171): draw a curve, an arc, a polyline or a path, or pick any shape, and put a text on it that follows it. The text can still be written and keeps its font, colours and effects; move it along the line, away from it or to the other side, show the line, edit its points or take the text off. With the right click, in the bar and with Alt+Shift+P.
- Page thumbnails (spec 172): «Páginas», next to the zoom, shows every page in a strip under the canvas. Click to go to one, drag to reorder, add a page between two or at the end. Presentations open with it. Also in Ver and with Alt+Shift+M.
- Page transitions (spec 172): between two thumbnails choose one of eleven transitions: dissolve, slide, three reveals, «Animar grupo», flow, stack, helicopter, zoom and blinds. Pointing at one plays it on the page; each has its own duration, direction, colours or origin, and one button puts it on every page. They play in full screen and go to PowerPoint.
- Animated images (spec 173): bring in animated GIF, APNG, WebP, Lottie, dotLottie and SVG files like any image. They play on the page and in full screen, also cropped, with effects, in frames and in groups. The panel plays, pauses, trims, repeats and changes the speed, holds one moment still or makes a still copy. The file is kept as it came. Exports show the moment you see, or the start.
- «Animaciones» in Biblioteca (spec 173): the files that move have their own tab, with their format and length, and play under the pointer. «Pausar animaciones» in Ver, or Alt+Shift+R, stops them all.
- «Guardar en una marca…» (spec 174): right-click anything on the page and keep it in a brand kit, among its graphics, icons, photos or logos. Shapes and texts are kept as vectors, photos with all their pixels. Also in Capas, in Edición and with Alt+Shift+B.
- TIFF export (spec 175): for print shops and archives, at 300 dpi or at 600, 240, 150, 120, 96, 90, 72 or your own, with LZW, ZIP or no compression, transparency and CMYK.
- «Perfil de color» in the advanced options of every image export (spec 175): sRGB unless you choose Display P3, Adobe RGB or grayscale; TIFF adds CMYK, and Rec. 2020 and ProPhoto RGB in 16 bits. AVIF has sRGB and grayscale.

### Changed

- JPG and WebP files now say that their colours are sRGB, so programs that ask show them right.
- While presenting, a disc follows the pointer as it moves and fades when it rests, and near the left and right sides the pointer is an arrow: a click goes back or on. A click in the middle, or at a side with no more pages, does nothing.
- While presenting, the laser leaves one smooth trail, drawings have no corners, and the pen, marker, highlighter and eraser are seen in hand instead of a cross.
- Presenting draws its pages in the background and keeps only the ones nearby, so it opens and turns without a wait and takes less memory. A page without a transition now changes at once.

### Fixed

- A page larger than 8192 px a side at the scale chosen can be exported as an image, up to 16,384 px.
- The box of a text in a font of the system, or one uploaded to a brand kit, takes the width and height of its own letters: it was measured in another font and cut the text short. The same for curved texts, tables, charts and letters turned into shapes. A brand style applied to several texts at once fits every box.
- With a dialog open, Delete and Esc no longer delete or deselect what is behind it.

## [2.5.0] - 2026-12-23

Join, subtract and cut shapes and drawings to make a logo in a few clicks, and write without mistakes in more than 60 languages.

### Added

- The spell checker (spec 167) shows its suggestions with a click on a marked word, each on its own line, and can ignore a word or add it to your dictionary.
- «Idioma de revisión» at the bottom left: choose the language of the letters you select, of a text or of the whole document, and download the dictionary of another 60 languages. Gafira also recognises the language a text is written in.
- Punctuation and common mistakes are marked in green: spaces, repeated words, a missing «¿» or «¡», «haber si», «could of».
- The bottom bar counts the possible mistakes of the document; a click or F7 goes to the next one.
- «Idioma de la interfaz» in the Ver menu: Spanish or English without opening Ajustes, also with Alt+I.
- «Operaciones vectoriales» (spec 169): join, subtract, intersect or exclude shapes with one click in the bar, split them, cut their outlines, combine them, or turn every visible area into a piece. They take shapes, lines and everything you draw in Dibujo, show the result before you choose it and are undone in one step. Also in Edición, the right click and Alt+Shift shortcuts you can change.
- «Convertir trazo en forma»: a line, a curve or the outline of a shape becomes a filled shape you can join or cut.

### Changed

- A long text pasted on the page becomes a paragraph that fits it, instead of one endless line.

### Fixed

- Large circles and ellipses have smooth edges on the canvas; they were drawn with short straight sides.
- Esc with a menu open only closes the menu: what you had selected stays selected.

## [2.4.0] - 2026-12-23

Emojis in colour, special characters and equations arrive in Elementos, for documents with formulas and posts with feeling. Exporting shows every page and its size before you save, and the keyboard shortcuts are yours to change.

### Added

- «Emojis» in Elementos (spec 165): 1,923 emojis in full colour, with skin tones, in nine groups, and a search in Spanish and English. A click adds one, a drag drops it where you want.
- «Símbolos» in Elementos (spec 165): 885 special characters in fourteen categories (currency, arrows, Greek, fractions, music and more). They go into the text you are writing, at the cursor, and show whatever its font is.
- «Ecuaciones» in Elementos (spec 166): 121 formulas of mathematics, physics, chemistry, statistics and finance. Click a part and write as you would by hand, «x^2» or «2x/3»; fractions, roots, sums and integrals keep their place. Five kinds of letters and a frame; in SVG and PDF they go out as vectors.
- «Atajos de teclado» (spec 163): see, search and change the shortcuts by pressing the new keys, with a warning when they are taken. Every option of the menus, «Exportar» and the tabs of tools have one: Alt+1 to Alt+8 open the tabs and Ctrl+E exports.
- Exportar (spec 164): the preview follows the pages you choose, one by one, with their approximate size. «Opciones avanzadas» sets the compression of JPEG, PNG, WebP, AVIF and PDF.

### Changed

- «Acerca de Gafira» opens over your design, with the start picture, the version and the updates.
- Reflections are drawn much faster.

### Fixed

- Images and emojis placed small keep smooth edges, on the canvas and in PNG, JPEG, WebP and AVIF.
- Turning a frame whose picture pops out no longer spins it.
- The reflection of an image stays while it is turned.

## [2.3.0] - 2026-12-22

Pictures pop out of their frame, and photos get new colours, pixels, reflections and blends. A page can also be exported in pieces cut by its guides.

### Added

- «Dividir por guías» in Exportar (spec 156): a page goes out in numbered pieces, one per area between its guides, in PNG, JPEG, WebP, AVIF, SVG and PDF. A «Guías» card adds, moves, repeats, locks and deletes guides, or splits the page into equal parts.
- «Inclinar» (spec 157): slant images, shapes, texts and frames sideways or up and down, from the context bar or with Ctrl+Shift on a side handle.
- «Reflejo» (spec 158): reflections with four styles, on any side, that start where the visible part ends.
- «Pixelado» (spec 159): five pixel styles for photos, with shape, size, gap and number of colours.
- «Fusión» (spec 160): fade an element with a line, a circle or a brush, and mix it with what is under it with 16 blend modes and its opacity.
- «Recolorear» in Editar imagen (spec 161): a photo in the colours of a palette of one to eight, with eleven ready-made ones, exact colours for flat graphics and the light of the photo kept as much as you want.
- «Marco con desborde» (spec 162): one click puts a cut-out picture on a coloured shape and lets its head pop out. Choose the shape, the colour, the side and how far, or draw by hand which parts show; it exports as vectors in SVG and PDF.

## [2.2.0] - 2026-12-22

Diagrams arrive in Elementos: flowcharts, mind maps, comparisons and gauges, all editable, joined by connectors that bend and carry words. Files weigh much less, and the labels of the mockups wrap around the container.

### Added

- Connectors (spec 152): with a shape selected, drag one of the handles at its sides to join it to another shape. A line can be straight, curved or with elbows; drag the points in the middle of its parts to bend it, and double-click it to write on it.
- «Diagramas» in Elementos (spec 153): 46 ready-made diagrams in nine groups (processes, swimlanes, hierarchy, ideas, analysis, comparison, stages, education and gauges), made of shapes, text and connectors that you can edit and ungroup.
- Diagrams that make room (spec 154): «Añadir paso», «Añadir rama» and «Quitar paso» move the rest of the diagram; the colours follow the theme of the page, which can be turned off for each one; and a gauge has a value that moves its needle.
- «Guardar como diagrama…» keeps your own diagrams, and «Crear paquete…» makes a `.gafpack` with them. Packages of diagrams install into the same category; they need Gafira 2.2.0.

### Changed

- A `.gaf` keeps only the images and resources that its pages and versions use, and a lighter thumbnail (spec 155). In files with deleted or replaced images the size drops a lot, with no loss of quality. A file gets lighter the next time it is saved.

### Fixed

- The labels of the cylindrical mockups follow the curve and the perspective of each container.
- The previews of the mockups keep their proportions in the cards and while they are dragged.
- Shapes made of overlapping parts have a single outline around them.
- The canvas draws the dash and the corners of the outline of rectangles and ellipses.
- The cursor of an empty shape starts where its first letter goes.
- Copies of connected shapes stay joined to each other, not to the originals.
- The white background of a page follows its theme.

## [2.1.0] - 2026-12-20

Photo mockups arrive in Elementos: put your design on bottles, mugs, bags, shirts and boxes with their real light, shadows and folds. Frames take the image editor, and shapes fill with patterns.

### Added

- «Mockups» in Elementos (spec 151): 28 built-in product photos (apparel, home, containers, packaging) where a design takes the curve, the folds, the light, the shadows and the highlights of the photo. Search and filters by category; a click inserts one, a drag drops it where it is let go, and an image dragged onto the print area becomes its design.
- An editing panel for the design of a mockup: a preview to drag and scale it, «Aumentar» and «Ajustar», alignment, «Voltear», a colour under the design, position, scale, rotation, opacity, folds, highlights and texture, «Restablecer» and «Desadjuntar imagen»; «Editar imagen» gives the design the adjustments and effects of images.
- 360° sleeves: a label wraps all round a bottle and turns with «Giro alrededor».
- «Rasterizar mockup» in the right-click menu turns a mockup into an image in its place.
- Mockup packages: `.gafpack` 1.2 packages of type «mockups» install new mockups into the same category.
- «Editar imagen» for the photo of a frame (spec 148): its adjustments, filters and effects, as an image has.
- Shapes filled with patterns (spec 149): the patterns of the page background, solid or in a gradient, in the fill of any shape; the canvas, PNG, PDF, SVG and PowerPoint draw them.
- Tables: white cells by default, the colours of «Planificar» and a group of Gantt charts.
- The outline width of a frame in its context bar.

### Fixed

- The «Grosor» field of a frame lines up with its label.
- The item menu of Biblioteca keeps a narrow width.

## [2.0.0] - 2026-12-19

Bulk create connects images and SVGs to your data and shows elements only when their row meets a rule; posters print over several sheets; outlines and lines take gradients; and a selection copies as an image into other applications.

### Added

- Bulk create connects frames and shapes to file columns (spec 143): a column can name an image or SVG file, a folder and a naming rule find each row's file, and «Revisar» counts the files found before the designs are made.
- «Mostrar cuando…» in bulk create (spec 144): an element is shown only when its row meets a rule (is equal to, is not, contains, starts or ends with, is empty, greater than, less than, between…), all or any of several, with what to show otherwise.
- «Exportar póster en varias hojas» in the File menu, Ctrl+Shift+P (spec 145): a page printed large over several sheets of paper, with overlap and cut marks, as one PDF.
- «Ajustar la página a la imagen» and «Ajustar la página a la selección» (spec 146): the page takes the size of the selected image or of what is selected, from the context bar and «Redimensionar».
- Outlines and lines in a gradient (spec 147): the outline of a shape, of what is drawn with the shape tools and of a line can be «Color sólido» or «Degradado», with the preset gradients and the colour editor of the fill; the canvas, PNG, PDF and SVG draw it.
- «Copiar como imagen» in the right-click menu and the Edit menu: what is selected goes to the clipboard as a picture, to paste into chats, documents and other applications.
- A right click on the page opens its menu: paste, select all, add, duplicate, delete, lock or hide the page, resize, guides and rulers, export, poster and print.
- The width of a line in its context bar.

### Changed

- «Luz» moves from the shape's panel to its context bar, so the panel keeps only the fill and outline colours.

### Fixed

- The outline effect of a shape with a thick outline of its own is no longer cut off on the canvas.
- «Exportar póster» opens its dialog.

## [1.9.0] - 2026-12-18

Six new drawing tools in Elementos → Formas, and device frames that behave like the other frames.

### Added

- New drawing tools in Elementos → Formas (spec 142): «Curva» runs smoothly through the points you click, without handles; «Polilínea» joins them with straight segments (Shift turns in 45° steps); «Arco» is made by three clicks, its start, its end and a point it passes through; «Espiral» is a drag from its centre, with 1 to 10 turns; «Dibujo inteligente» turns a hand-drawn line, circle, ellipse, rectangle or triangle into the exact figure; «Pincel vectorial» paints filled strokes of varying width that taper to points. The tools of Formas sit in a grid of four, with their icon over their name.
- «Dibujo libre» draws a straight horizontal or vertical line while Shift is held (spec 128, S128-15); what was drawn before stays, and letting go of Shift goes on by hand from the end of the line.

### Fixed

- After «Dibujo libre» or «Pluma», the brushes and the eraser of Dibujo work again: taking one of them puts the other tool down, which kept the canvas. Taking a tool of Formas keeps the brush chosen in Dibujo.
- The devices of Elementos → Marcos and those of packages are one sealed group, like the picture frames: «Desagrupar» no longer takes them apart.
- «Propiedades» and Capas name a device or picture frame of Marcos «Marco» and a collage «Collage», instead of «Grupo».

## [1.8.0] - 2026-12-18

Packages can now bring device frames with a photo frame in the screen, and SVGs brought in as they are keep their clip paths and even-odd holes.

### Added

- Device frames in packages (spec 097, S97-15): a `gafira.device` asset brings a device drawing with a photo frame in its screen, inserted like the devices of Elementos → Marcos (one group that scales together, the sample photo until an image is dropped). `scripts/gafpack.py` builds and checks them; such packages need Gafira 1.8.0.

### Fixed

- SVGs brought in «tal cual» honour `clip-path` and `fill-rule="evenodd"` (S67-07): a clipped watch strap no longer covers the screen and the screen hole of a device drawing stays empty.

## [1.7.0] - 2026-12-18

Gafira Clip now works on Windows and macOS out of the box: the installers bring its bridge and Gafira registers it with the browsers.

### Added

- The Windows installer and the macOS app now carry `gafira-bridge`, the helper Gafira Clip talks to (spec 140, S140-09). The Windows installer registers it with Chrome, Chromium, Edge and Brave and the uninstaller takes it out; on both systems Gafira also registers it at its first start, once, so an `--uninstall` stays. The portable Windows `.zip` carries it too.
- The website presents Gafira Clip, with an «Add to Chrome» button that opens once the extension is published, and the privacy policy describes it.

### Fixed

- Gafira Clip: the scan of the page's images keeps its three columns inside the popup; the third one was cut off behind a horizontal scrollbar.
- On Windows the bridge's browser manifest points at a plain path (without the `\\?\` prefix), and registering it opens no console window.

## [1.6.0] - 2026-12-18

Five more drawing styles for photos (engraving, scratchboard, woodcut, editorial halftone and noir ink), files opened while Gafira runs now open as tabs of the open window, and Gafira Clip saves images and captures from the browser into Biblioteca.

### Added

- Five more drawing styles for photos in «Estilos de dibujo» (spec 139): engraving (curved lines that follow the picture and cross in the shadows), scratchboard (white lines scraped out of black), woodcut (black masses with broad cuts), editorial halftone (a regular screen of dots) and noir comic ink (grouped black shadows and strong outlines), each with three settings of its own.
- Opening a `.gaf`, `.gafpack` or `.gafkit` while Gafira is open now opens it in the window already open, in a new tab (or the tab it already has, or the package dialog), and brings that window to the front, instead of starting a second Gafira (spec 141). Starting Gafira again without a file brings the open one to the front; `--new-instance` still opens a separate one.
- Gafira Clip, the browser extension for Chrome, Edge and Brave (spec 140): save images, SVG, PDF and 3D models from the web to Gafira with the context menu, a «Guardar» button on images or a scan of the page's images; capture the visible screen or a selected area (Alt+Shift+V, Alt+Shift+A). What you save lands in Biblioteca. Images in formats Gafira does not open (GIF, BMP, ICO) are converted to PNG.
- `gafira-bridge`, the native messaging host the extension talks to: it saves the files under the data folder's `clips/` and lists them in Biblioteca, with no network connection (D-141). `gafira-bridge --install` registers it with the browsers.
- Gafira Clip has its own version (1.0.0) and is released from `extension-vX.Y.Z` tags: a workflow packages it and attaches the zip to a GitHub Release, to be uploaded to the Chrome Web Store by hand.

### Changed

- Biblioteca refreshes while it is open, so files saved from the browser show up without moving the mouse.
- The Linux packages (AppImage and `.deb`) ship `gafira-bridge` next to `gafira`; with the AppImage, `--install-clip-bridge` registers it. When a newer AppImage starts, it brings the bridge copy the browsers launch up to date, if the bridge was installed; the Gafira Clip popup warns when the bridge is too old.

### Fixed

- Two programs adding to Biblioteca at the same time no longer lose an entry.

## [1.5.0] - 2026-12-03

A photo can now be turned into a drawing: «Estilos de dibujo» in «Editar imagen» draws it as graphite, coloured pencil, watercolour, charcoal, architectural ink, technical illustration, a blueprint, topographic lines or stippling, and a filter can tint the drawing.

### Added

- «Estilos de dibujo» (specs 137 and 138), a section of «Editar imagen» with ten media, each with its own settings below the tiles:
  - Esbozo and Sombreado: graphite with traced contours and strokes that follow the form.
  - Lápiz de color: coloured strokes that keep the colours of the photo.
  - Acuarela: layered washes with vivid colour, pooled edges and paper grain.
  - Carboncillo: broad strokes, velvety blacks, smudged half tones and lifted lights.
  - Tinta arquitectónica: a pen sketch of a building, with few straight lines that run past the corners, upright hatching in the shadows and solid black in the deepest shade.
  - Ilustración técnica: a fine pen drawing with firm contours and ruled hatching that thickens with the shadow.
  - Plano arquitectónico: drafted lines over a grid, in seven palettes (classic blue, black and white, navy, black, green, sepia and blue line).
  - Curvas topográficas and Micropunto técnico.
- The paper and the strokes are anchored to the photo, so a cropped photo keeps the same drawing, and the canvas and the export match.

### Fixed

- A filter applied over a drawing style now tints the drawing instead of being hidden by it.

## [1.4.0] - 2026-12-02

Resizing a design now rearranges it for the new proportions, a page takes a theme of colours and fonts in one click (from the catalogue or from a brand), and the templates grow with Instagram stories and certificates with seals.

### Added

- «Redimensionar» (spec 135) asks how the content follows the page: «Adaptar» keeps backgrounds and bands covering the new page and places the blocks for the new proportions, «Escalar» scales everything as one piece and «Solo página» changes the page alone, with an anchor for the last two. The panel shows the page before and after, and tells when an element ends outside the page or its letters too small.
- «Ajustar la página a la selección» cuts the page to the selected elements.
- «Temas» (spec 136): a tab of the rail with fifty-four palettes, six variants and eight font sets. «Asignar roles sugeridos» links the background, surfaces, accents and texts of a page to what they are for; after that, one click on a card changes its colours, its fonts or both, on the page or on the whole design, in one undo step. A theme changes what a page shows and rewrites nothing of its elements: a colour set by hand stays, and so do photos and gradients.
- «Tema de la marca» in the Marca panel: each palette of a brand kit as a light and a dark theme with the fonts of its text styles, applied to the page or the whole design in one step.
- The welcome screen starts a design at its most used sizes with one click (Instagram post, portrait and story, Facebook post, YouTube thumbnail, 16:9 presentation, A4, letter and business card), above the shortcuts to the categories of «Crear un diseño».
- Nine more Instagram story templates (greetings, a travel diary, a new collection, a reminder, a photo album, the deals of the day, a quote and a new month) and five more A4 landscape certificates. The five earlier certificates and diplomas are redrawn with frames, signatures and dates, and all ten carry a seal: fifteen medals with ribbons in gold, blue, deep blue, green and navy with gold.
- Templates: icons on a disc or a strip are centred on it (podcast episode, marketing résumé, architect, realtor and executive cards), and the round photo of the designer résumé, the welcome email and the tip of the day shows the whole head.

### Fixed

- Resizing a design to other proportions no longer leaves its background and bands as a centred patch with empty strips beside it.
- Tables, frames, shadows, outlines, blurs and glass now keep their proportions when a design is resized.
- Resizing a design to the size it already has no longer adds an undo step, and the selection is kept.

## [1.3.0] - 2026-12-01

Gafira now tells you when a new version is out and installs it for you, and the template catalogue gets fifty-six new and redesigned designs with real photos and illustrations.

### Added

- Updates (spec 131): when it opens, Gafira reads a signed manifest from gafira.com and, if a newer version is out, offers it in a card with «Actualizar ahora», «Novedades», «Ahora no» and «Omitir esta versión». The installer is downloaded with its progress, checked against its size and SHA-256, and put in place according to how Gafira was installed (AppImage, .deb, Windows setup or macOS app); «Reiniciar ahora» closes Gafira and opens the new version. A copy that cannot update itself opens the download page. Settings → About can turn the check off and look for updates by hand. Nothing about the person is sent.
- Résumés (spec 132): eight new A4 designs (executive, chef, developer, accountant, designer, psychologist, financial adviser, marketing) with a real photo in a replaceable frame, locked grounds, icons and Gafira's fonts.
- Thirty-six new templates (spec 133): four Facebook posts, four LinkedIn posts, four YouTube thumbnails, four A4 flyers (grill, pizzeria, florist, café), four email headers, four web banners and twelve business cards, with photos and illustrations of the Gafira packages.

### Changed

- The twelve square Instagram posts are redesigned with photos, illustrations and icons (spec 134).
- The four previous résumés and the five previous business cards are replaced by the new ones.

### Fixed

- Editing a text box keeps its letter spacing, line height and place: the words no longer jump, shift sideways or get cut when you start writing, and the box grows with the text as you type.
- While a text box is being written, a click on another text box below it selects that box.

## [1.2.0] - 2026-12-01

A pen to draw vector paths, gradients placed by hand on the canvas, blur and liquid glass, and gems: an effect that cuts any shape as a stone and a brush that paints with them.

### Added

- Pen (spec 128): «Pluma» (P) in the Formas panel draws paths of straight and curved segments; «Curva suave» rounds them as you click, a double click or Esc ends the path, a click on the first point closes it. «Dibujo libre» (N) turns a hand-drawn line into a smooth path. The pen cursor is a black nib; V or the arrow button goes back to selecting.
- Edit the points of a path: move points and handles, add and remove points, make a point a corner or smooth, open the path at a point, reverse it, continue a line from its end, and set a point's X and Y.
- Stroke style in the context bar, with dropdowns that draw each option: width, solid, dashed, dotted or dash-dot (with dashes fitted to the length), caps, joins, a mark at each end (arrows, circles, squares, diamonds…) and their size, and a button to swap the ends.
- Gradients placed by hand (spec 129): «Ajustar degradado» shows the gradient on the element; drag its ends or the radii of a radial one, slide its stops, click on the line to add a stop and set its colour and opacity in a bar beside it. The context bar reverses, turns 90°, makes it circular, resets it and removes a stop; «Desvanecer» fades a colour to clear.
- Blur in «Efectos»: uniform, linear and radial progressive, motion, spin and zoom; edges extended or cut to the shape, invert, sharp zone, least blur and fade; the sharp and soft zones move on the canvas with «Ajustar desenfoque».
- Liquid glass in «Efectos»: a shape bends, frosts and tints what is under it, photos included, with a rounded bevel, colour dispersion, reflections and light on its edge. Presets «Cristal claro», «Vidrio esmerilado», «Vidrio tintado», «Gota de agua» and «Vidrio ahumado»; distortion, frost, edge light, tint, edge width and light direction.
- Gems (spec 130): «Efectos» → «Relieve» → «Gema brillante» and «Gema tallada» cut any shape as a polished stone of its own colour, with flat facets lit by the relief's light.
- «Gemas» brush in Dibujo: drag to lay a row of gems, click to place one. Round, oval, square, hearts, stars, drops, diamonds or mixed; one colour or nine gem colours; brilliant or step cut; size and spacing. Each gem is cut once and reused, and a stroke becomes one image, so long strokes stay light.

### Changed

- The «Girar y voltear» menu is as wide as its longest entry, one line each.
- Effect cards keep their labels on two lines so long names do not shift the grid.

### Fixed

- Stroke outlines of long paths are built about a hundred times faster.

## [1.1.0] - 2026-11-30

PDFs that come in as editable designs, a context bar with the common actions of the selection, and a zoom that is easier to drive.

### Added

- Import a PDF as an editable design (spec 126): «Importar archivo…», dropping it or adding it from Biblioteca brings each page as text boxes (with their font, size, colour, bold, alignment, line height and letter spacing), shapes and lines, photos (cut to what is shown, with their transparency) and its background colour, each its own element. A PDF of one page goes on the page in view, selected; one of several pages comes in as new pages; both in one undo step. A font Gafira lacks is set in the closest family of the library, by kind and by the width of its letters, and a note names it; a font of symbols comes in as shapes. Only «Importar forma» still makes a frame of a PDF.
- Biblioteca shows how many pages a PDF has, turns its pages under the pointer, and opens a grid of its pages to add one or «Aplicar N páginas».
- Context bar under the project tabs (spec 127): for a text its font, size (with common sizes), bold, italic, alignment, letter spacing, line height and curve; «Editar imagen» and «Efectos»; opacity; group or ungroup; align, distribute and order; X, Y, W, H, the turn and a menu to turn and flip. With nothing selected, the page and its size, rulers, guides, magnet and «Agregar guías…».
- Zoom tool «Lupa» in the bottom bar (Z): a click zooms in at the point, Alt + click or a right click zooms out, a drag frames an area that then fills the view.
- A click on «n de N» in the bottom bar opens a field to go to a page.
- Ajustes → Paquetes shows how many packages are installed and how much room they take, and takes a package dropped on it.

### Changed

- The canvas zoom goes from 10 % to 500 % (D-137), and its menu offers 500, 400, 300, 200, 125, 100, 75, 50, 25 and 10 %; the zoom menu and the zoom slider keep their size, and the slider shows a hand.
- Propiedades no longer holds position and size, turn, opacity, align and order (they are in the context bar); a text's colour and gradients are at the top. Side panels keep only their inner edge.
- Page headers keep a least width when zoomed far out: their buttons never run over the title, which is cut short.
- «Exportar» and «Versiones» in the top bar have room around them and a clear hover; «Modelos…» of Editar imagen looks like a button.

### Fixed

- A PNG export compresses with one backend in every build (CAL-11).

## [1.0.0] - 2026-11-30

Decorated outlines around the people of a photo, paper and vintage kawaii frames that take photos, and frames and collages that stay one element.

### Added

- People outline (spec 125): Edit image → «Contorno de personas» finds the people in a photo with a small model that runs on the computer (downloaded once, on first use) and draws decorated outlines around them: chalk, crayon, wool, cotton, dry brush, speckled ink, fine and broken chalk, solid, dotted, dashed, double, torn paper and wool yarn. Each person or the whole group, one or two strokes, with colour, width, distance, texture size and opacity; a click on a person in the photo takes them out or puts them back. Progress shows each step (downloading, finding people, drawing outlines) and the photo updates as you change it.
- Elementos → Marcos → «Marcos de papel»: eight torn paper frames whose middle takes a photo.
- Elementos → Marcos → «Vintage kawaii»: twenty-two scrapbook pages and cameras with one to five windows that take photos.
- «Separar imagen» in the right-click menu of a frame with a photo: the photo comes out as an image where it is seen, and the frame is left empty.

### Changed

- Picture frames and photo collages are one element: «Desagrupar» no longer splits them.

### Fixed

- A photo dropped from the library or from a file onto a frame under a picture goes into the frame.

## [0.9.0] - 2026-11-29

Printing, page margins, column and row guides, and clearer guides and pages on the canvas.

### Added

- Print (spec 124): File → Print… (Ctrl+P) sends the pages to a printer of the system: the default printer first, copies, all pages, the current one or a range, paper, orientation, fit to paper or actual size, colour or greyscale and two-sided, with a preview of the sheet; «Set up printers…» opens the system's printer settings. It prints the same vector PDF as the export, one sheet per page. Linux and macOS print through CUPS; Windows through the program PDFs open with.
- View → Margins: the page margins as a dashed box (a tenth of the shorter side when the page has none); the magnet snaps to them and the box lights up in coral.
- View → Add guides…: 12 columns, 3 columns, a 3×3 grid or your own columns and rows with gap and margin, previewed dashed on the page and fitted to its width; View → Delete guides and Lock guides once the page has guides.
- A guide holding an element turns mint and shows its position on the ruler, locked or not.
- An icon of one colour comes in as one shape, with its colour and effects in Properties.

### Changed

- Guides are brand coral in both themes, a plain line without the light band beside it, locked ones too.
- The active page and the page under the pointer are ringed in coral.

### Fixed

- A calligraphy stroke crossing itself is filled at the crossing.

## [0.8.0] - 2026-11-29

Effects for every element: relief, texture, an artistic look, sixteen kinds of shadow and thirteen kinds of outline, in one «Efectos» panel; clearer side panels and new drawing tools.

### Added

- «Efectos» (specs 117 and 119): one panel at the left for shapes, texts, images and lines, opened from Propiedades or from the bar over the selection; a home with a row of each effect and «Ver todo», and «Copiar estilo» carries the effects.
- Relief (spec 118): twenty kinds in four families (edges, 3D, motion, light) with depth, width, softness and a light you turn from a dial around the element on the canvas.
- Texture (spec 119): twelve textures and eleven bundled materials (watercolour paper, linen, oak, concrete, aluminium, gold, silver, bronze, copper, brass, steel) with their relief heights, or an image of your own; eight modes from colour to transparency, and a four-corner perspective set by hand on the canvas.
- Artistic effect (spec 120): an element drawn by hand in twelve mediums (pencil, charcoal, watercolour, oil, marker, crayon, ink, engraving, gouache, coloured pencil, dry brush, ink and water), with stroke, fill, paint, paper and wave; for the selection, the whole page or the elements you make next.
- Shadows (spec 121): sixteen kinds in four groups (soft, directional, glow, outline, echo, gradient, contact, sunken, halo, cut, shadow only, perspective, ambient, layered, split) and nine named styles; the shadows of images and the letter shadow of texts from earlier versions convert to them; a text with a shadow keeps its text in PDF.
- Outlines (spec 123): thirteen kinds (line, double, inner, offset, dashed, dotted, stitched, wavy, zigzag, shapes, sticker, bands, neon) with colour or gradient, width, position and distance; they follow the real silhouette, also of a photo with its background removed, and stay vectors in PDF and SVG.
- Drawing: Shift draws a straight line across or down; the tools have new icons.
- Lines take their colour in Propiedades.

### Changed

- Side panels: section titles in bold over room to breathe, without divider lines, the same in every panel; sliders follow the hand from where they are, Shift for fine steps and the arrow keys when focused, and long lengths have their small values first.
- «Editar imagen»: one shadow, the one of «Efectos»; «Sin filtro» comes first among the filters.

### Fixed

- An image with filters or a shadow no longer disappears on the canvas when it also has a relief, a texture or an artistic effect.

## [0.7.0] - 2026-11-28

Spell checking while you write, resizing several elements at once, dropping a copy with a right click, easier text editing and signed packages.

### Added

- Spell checking (spec 116): while writing in a text box or a shape, the words the dictionary does not know get a wavy red line, in Spanish or English after the language of the interface. A right click on one offers up to five spellings and «Ignorar»; choosing one replaces the word and writing goes on. The Spanish (LibreOffice) and English (SCOWL) Hunspell dictionaries are part of the app.
- Resize a multi-selection (spec 113): with several elements selected, the box around them has handles that scale the whole set as a group, without grouping first. Corners keep the proportions, Shift frees them, Alt resizes from the centre, Ctrl lets go of the magnet and the letters scale with the box; one undo step.
- Drop a copy with a right click (spec 114): while dragging elements, a right click makes the drop leave copies where you release and the originals where they were, in one undo step; a second right click takes it back.
- Signed packages (spec 112): `.gafpack` packages can carry an Ed25519 signature; the package window and Ajustes → Paquetes show a verified publisher, and a broken signature is refused.

### Changed

- Writing in a text box (spec 115): a double click starts writing with all its words chosen, so typing replaces them, and the next click puts the caret where it lands. A click on another element ends the writing and selects it, and a click on the empty canvas selects nothing.

## [0.6.0] - 2026-11-27

Document tabs, resizing the whole design, grunge shapes, fourteen light effects, artistic font pairings, foldable panels and a Help menu.

### Added

- Document tabs (spec 111): several projects open at once, each in a tab with its file name and a mark when it has unsaved changes. Opening, creating or «Copiar y redimensionar» open a new tab; a file already open shows its tab; Inicio keeps the tabs; closing a tab with changes asks first. Ctrl+Tab and Ctrl+Shift+Tab move between tabs, Ctrl+W closes one; each tab keeps its zoom, scroll and selection.
- «Ayuda» in the editor's top bar: keyboard shortcuts (Ctrl+/), the licence of Gafira and of what it ships, the website, reporting a problem and «Acerca de».
- Nine more lights (spec 110): «Luz de luna», «Foco», «Resplandor», «Estrellas», «Polvo de estrellas», «Estela de cometa», «Aurora boreal», «Fuga de luz» and «Anillo luminoso», customisable like the others.
- Grunge shapes in Formas (spec 109): 26 brush strokes, 13 splatters and 11 claw marks, ten of them drawn by hand, as vector paths you can colour, resize and turn.
- «Redimensionar» in the editor's top bar (spec 108): search the size catalogue, pick a suggestion, a category or a custom size, and resize every page or the one in view with their content scaled and centred to fit, in one undo step, or open a resized copy of the design.
- Eight more font families, now 56: high-contrast display serifs (Abril Fatface, Yeseva One), scripts (Lobster, Pinyon Script), a rounded heavy face (Lilita One), a stencil (Black Ops One), a textured face (Rubik Dirt) and a marker (Permanent Marker).

### Changed

- Fotos: the lists of the filters cut their text and the photos keep two whole columns with Openverse too.
- The side panel of the tools keeps a fixed width (Fotos no longer widens it), and both side panels fold away with a handle on their edge; Ctrl+. hides or shows both for the canvas alone, and Ctrl+2 («Ajustar al ancho», also in Ver and the zoom menu) makes the page as wide as the canvas.
- «Luces y efectos» is now «Efectos de luz», and its list shows each light on a plain card (spec 110).
- «Combinaciones de fuentes» redesigned: forty-two compositions of two or three texts with display, script, brush, blackletter, sketched, stencil and outlined families, letter spacing, line height, curves and effects, some with a full headline, subtitle and paragraph to rewrite. The panel shows them in two columns, drawn as the canvas draws them, and loads more as it scrolls. Added to a page, each keeps the alignment and proportions its card shows.

## [0.5.0] - 2026-11-26

Bulk create from a spreadsheet, styles on chosen words, a right-click menu with a style painter, and fifteen more fonts.

### Added

- Bulk create (spec 104): a «Crear en lote» tab connects a CSV, Excel or pasted table to a design. Its columns become fields written in the texts as `{{field}}`, by dragging a card, with buttons, from the right-click menu or with autocomplete while typing `{{`. The «Revisar» step shows each row as it will look, also enlarged, and «Exportar en lote» writes one design per row in any export format, with its options: one PDF with every row, a PDF per row, images, and an editable `.gaf`. Progress, cancel and the result show in a card like the one of «Exportar». A spreadsheet dropped on the panel loads it, and the table is kept inside the `.gaf`.
- Styles on chosen words (spec 106): choose some letters while writing and change their colour, gradient, font, size, bold or italic from Propiedades and «Fuente», keeping the rest of the box. They are drawn, written and exported in their own style.
- Right-click menu (spec 105): every element on the canvas has a menu with cut, copy, paste, duplicate, delete, order, align, lock, hide, group and ungroup, and «Conectar datos» on texts. «Copiar estilo», «Copiar efectos» and «Copiar propiedades» turn the pointer into a painter: the next click pastes them on another element (Ctrl+Shift+C / Ctrl+Shift+V).
- Fifteen more font families (OFL), now 48: signatures (Mrs Saint Delafield, Herr Von Muellerhoff, Monsieur La Doulaise, Meddon), blackletter for diplomas (UnifrakturMaguntia, UnifrakturCook, Pirata One), brush scripts (Mr Dafoe, Damion) and display faces (Londrina Outline, Rubik Bubbles, Sniglet, Cabin Sketch, Michroma, Rye).
- Ten more font pairings with text effects (neon, gold, retro, sticker, screen, outline, echo, label, laser, night), shown with their effects in the Texto panel.

### Changed

- Font pairings come in as wide as their words, and grow sideways as they are written.
- Menus show their shortcuts and arrows on the right edge, and a long label of the rail takes two lines.
- The data grid of charts is shared with bulk create.

## [0.4.0] - 2026-11-25

Present your designs full screen, see all the pages in a grid, and six lights for 3D objects.

### Added

- Icons (spec 103): Elementos → Iconos now includes about 5,100 Tabler icons (MIT) in line and filled styles, grouped in 40 categories with a search in Spanish and English; an icon is added as vector shapes that scale and take any colour. Icons from installed packs stay under «De tus paquetes».
- Biblioteca: the details of a 3D model show its preview, and the file menu has the list style of the other menus.
- 3D lighting: six presets — Studio (brighter, now the default), Warm, Cool, Dark (formerly Dramatic; older files open with it), Soft and Natural — each shown as a small picture of the model under that light.
- Grid view (spec 102): a button in the bottom bar shows every page as a thumbnail; pages are picked, reordered by dragging (the others make room and a gap shows where it lands), added with a «+» between two pages, duplicated, deleted and hidden; each page has a «⋯» menu with its title, size and these actions plus lock. Closing the grid shows the page chosen.
- Present full screen (spec 101): a button in the bottom bar and Ctrl+Alt+P show the pages one at a time on the whole screen. The arrow keys, Space and a click move between them, Esc leaves, and the bar with the page number and the arrows hides when the pointer leaves the bottom edge. Pages change with a cross-fade, and a laser pointer (L) and drawing tools (pen, marker, highlighter, eraser, six colours) work over the slides.

## [0.3.0] - 2026-11-25

3D objects in your designs, and Gafira becomes free and open source software.

### Added

- 3D objects (spec 100): import `.glb` and `.obj` models from «Importar archivo…», by dragging them onto the canvas or from Biblioteca, where a new 3D tab shows a rendered preview of each imported model. A model is an element like any other; double-click it or choose «Editar 3D» to rotate, move and orbit it with gizmos with volume on the canvas, resize it in the design with its frame handles without distorting it, an orientation cube, quick views (front, sides, top, bottom, back, isometric) and Soft, Studio and Dramatic lighting, then apply it as one undo step or cancel. The «Objeto 3D» panel has the same controls as numbers. Models are drawn by a CPU renderer (D-130), kept inside the `.gaf` and exported as the view their camera sees, with a transparent background.

### Changed

- Gafira is now free and open source software under the GNU General Public License, version 3 or later (`LICENSE`). The name, logo and app icon stay reserved (`TRADEMARKS.md`), and contributors have a guide (`CONTRIBUTING.md`).

## [0.2.0] - 2026-11-24

One way to choose colours everywhere, a new Layers panel, and quotes and speech bubbles.

### Added

- An eyedropper beside every colour picker of the editor: it shows a loupe of the pixels under the pointer with their code, and a click takes the colour of anything in the window.
- A colour picker of its own: a round swatch that opens a saturation square, hue and transparency bars, the hexadecimal code and a second eyedropper.
- One colour field for the text colour, a shape's fill and outline and the page background: the picker, the brand and design colours, and the preset colours as round swatches with «Ver todo» for a palette of 133 colours and gradients by group (cool, warm, monochrome, all).
- Capas: each element is a card with a grip, a preview, its name on one line, eye, lock and a «⋮» menu (copy, paste, duplicate, delete, layer order, align to page, rename, lock, hide, image as background); rows are dragged with a floating copy and an insertion line, and the list scrolls.
- Formas: a Quotes section of 30 quote marks (round, heavy, block, soft, slanted, wedge, thin, straight, angle and square, double and single, opening and closing, and round and square badges), and 12 more speech bubbles: clouds with soft puffs, curved tails and thought dots, hand-drawn bubbles, an oval with a curved tail and a double bubble.
- The quote templates use the quote shapes instead of a letter.
- A package can be uninstalled from its panel: «⋮» or a right click on its header, then confirm.

### Changed

- Every slider of the editor, the bottom-bar zoom included, has the style of «Editar imagen».
- Properties of texts, shapes and the rest scroll, and show position and size, rotation, opacity and arrange as an image does.
- The menus of the top bar are lists; Ver ticks what is on. «Tamaño» and «Notas» are hidden until they work.
- Installed packages fold under their header in their panels, closed by default and opened by a search.

### Fixed

- Signs the interface font lacks (arrows, ticks, warnings) showed as «?»; they are icons now.
- The cloud speech bubble looks like a cloud, and no tail sticks out between its puffs.
- Long names in Capas no longer break the panel.

## [0.1.0-beta.4] - 2026-11-23

A new Inicio with templates, and brand kits.

### Added

- A new Inicio: search design types and templates, shortcuts to each category of «Crear un diseño», recent projects and templates by type.
- Plantillas: browse every template by category and type, with search in Spanish or English; a template opens as a new design, fully editable.
- Plantillas in the editor: the templates that suit the page's proportions; one replaces the page's content, adds its other pages after it, and undoes in one step.
- 75 templates in Spanish and English, each with its own palette: Instagram posts (square and 4:5) and other social media, invitations, presentations, trifold brochures, business cards, certificates and diplomas, resumes, flyers, web and video. Their photos are frames you can drop a picture on; they carry the guides of their size, the folds of a brochure among them, and printed ones a 3 mm bleed.

- Template details: a click on a template shows it large with its size, «Customise this template» and similar templates.

- Marca: a brand kit is exported to a .gafkit file with all its colours, styles, fonts, files and templates, and imported in another Gafira (opening a .gafkit imports it); when a kit of that name exists, Gafira asks whether to replace it. The .gafkit type has its own icon on Linux, Windows and macOS.
- Marca: fonts are uploaded (several at once) from the Fuentes tipográficas section or a style's font list, shown in their own face, available in every font list of Gafira, and uninstalled whole by family.
- Marca: a palette can take colours from an image of the kit or of the computer; Gafira finds its main colours and the person chooses which ones to add.
- Marca: brand kits with logos, colour palettes (HEX and CMYK), text styles, uploaded fonts, photos, graphics and icons, managed on their own screen and used from the Marca panel of the editor and in the colour pickers; a design can be saved as a brand template, or a .gaf uploaded as one.

### Changed

- Dibujo: «Seleccionar» uses Gafira's own cursor icon.
- A new text box is as wide as its longest line and follows it while you write or delete; dragging a side fixes its width.
- A curved text always fits inside its box.
- Moving an element shows Gafira's move pointer.
- Asset packages (`.gafpack`): install one from Home → Install package or by opening the file; Gafira shows its thumbnail and details and checks it before installing. Its illustrations, icons, shapes, frames and PowerClips (as frames that take a photo), collages and templates appear in their sections, filterable by package, and Settings → Packages lists and uninstalls them. The `.gafpack` file type has its own icon. Large packages are checked and installed in the background with a progress bar, a few files at a time; `scripts/gafpack.py` builds valid packages from a folder.
- Formas: 173 shapes (from 48), new Abstract shapes and Hang tags sections, rows of five with arrows and «Ver todo», and dashed and dotted lines with filled circle, filled square and bar ends.
- System file dialogs open in front of Gafira's window.
- The top bar shows the Gafira logo and icons for Inicio, Plantillas and Ajustes; Proyectos, not yet available, is gone.
- Ajustes: sections with icons, the language as cards and each theme with a small picture of the interface; Privacidad says when Gafira goes online.
- «Crear un diseño» opens from the shortcuts of Inicio, on the chosen category, and leads back to Inicio and to Plantillas.

## [0.1.0-beta.3] - 2026-11-22

The first version with the desktop application and with binaries for Linux and Windows.

### Added

- The editor: pages, shapes, lines, texts, images, frames, lights, freehand drawing, guides, rulers, layers, versions and undo, in Spanish and English.
- Projects in `.gaf` files, with their own icon and opened by a double click.
- Export to PNG, JPEG, WebP, AVIF, PDF, SVG, PowerPoint and Excel (tables).
- Import of images (PNG, JPEG, WebP, AVIF), SVG, PDF, Excel and CSV.
- Tables, charts and QR codes; photos and illustrations from open catalogues.
- Image editing that keeps the original: adjustments, filters, shadows, crop with shapes, background removal, resolution improvement, magic eraser and watermark removal, with models that run on the computer.
- Text effects and curved texts.
- Packages: `.deb` and AppImage for Linux; installer and portable `.zip` for Windows.

### Fixed

- Duplicating a page now reports the copied elements as changed.

### Security

- `zip` updated to 9.8 and `url` to 2.5.9 for their security advisories; a `.gaf` file with an entry name that is not text is refused.

### Notes

- Pre-release: the Windows installer is not signed, so Windows warns of an unknown publisher.

## [0.1.0-beta.1] - 2026-10-24

### Added

- Cargo workspace and CI, with the layering policy steps (V5, V11, V12, V13) and `cargo deny` license checks.
- `gafira-geom`: geometry primitives.
- `gafira-color`: color model, including `ColorTransform`.
- `gafira-doc`: document model, canonical JSON with validation on load, and `EditToken` / `DocMut` for controlled mutation.
- `gafira-edit`: skeleton with the `Command` contract and `Transaction`, an all-or-nothing composite command.
- `gafira-cli --version`.
- Product specs and the owner decisions D-01 to D-13, including the D-10 audio exception and the D-12 licensing model.
- OpenSpec changes archived: `workspace-scaffold`, `domain-color`, `domain-doc`. The `edit-history` change is in progress (D1 done).

### Notes

- Pre-release: there is no GUI, no installer and no binaries are attached.
- The API is unstable and may change without notice.
- Gafira is proprietary software; see `LICENSE`.
