// Every text of the landing page in Spanish and English (D-08). Both
// languages share the `Copy` shape, so a missing text fails `astro check`.
// Voice: short sentences, clear verbs, only functions Gafira has (brand
// manual §voice).

export type Locale = 'es' | 'en';

export const locales: Locale[] = ['es', 'en'];

export interface FeatureHighlight {
  title: string;
  text: string;
  alt: string;
}

export interface Feature {
  icon: string;
  title: string;
  text: string;
}

export interface Copy {
  meta: { title: string; description: string; ogAlt: string };
  nav: {
    features: string;
    how: string;
    download: string;
    packs: string;
    support: string;
    /** The extension's name in the mobile menu. */
    clip: string;
    skip: string;
    language: string;
    menu: string;
    /** Closes the mobile menu. */
    close: string;
    theme: string;
    /** Short visible label of the theme switch in the mobile menu. */
    themeShort: string;
    top: string;
  };
  hero: {
    title: string;
    lead: string;
    download: string;
    downloadFor: string;
    features: string;
    platforms: string;
    screenAlt: string;
    slides: {
      label: string;
      editor: string;
      mockups: string;
      mockupsAlt: string;
      packs: string;
      packsAlt: string;
      flowers: string;
      flowersAlt: string;
      model3d: string;
      model3dAlt: string;
      pause: string;
      play: string;
    };
    chips: { effect: string; colors: string; exported: string };
  };
  how: {
    title: string;
    steps: { title: string; text: string }[];
    motion: { label: string; play: string; pause: string; jump: string };
  };
  features: {
    title: string;
    lead: string;
    /** Themes, gem relief, text effects and brushes, in that order. */
    highlights: FeatureHighlight[];
    compare: { before: string; after: string; label: string; beforeAlt: string; afterAlt: string };
    more: { title: string; groups: { title: string; items: { icon: string; label: string }[] }[] };
  };
  next: {
    badge: string;
    title: string;
    lead: string;
    points: Feature[];
    /** The other news of the version, one line each. */
    also: string;
    cta: string;
    /** The words of the sample design. */
    sample: string;
    alts: { motion: string; brand: string };
  };
  shapes: {
    badge: string;
    title: string;
    lead: string;
    points: Feature[];
    /** The other news of the version, one line each. */
    also: string;
    cta: string;
    alts: { cloud: string; menu: string };
  };
  documents: {
    badge: string;
    title: string;
    lead: string;
    points: Feature[];
    /** The other news of the version, one line each. */
    also: string;
    cta: string;
    alts: { equation: string; emojis: string };
  };
  popout: {
    badge: string;
    title: string;
    lead: string;
    points: Feature[];
    /** The other news of the version, one line each. */
    also: string;
    cta: string;
    /** In the order of the grid: hibiscus, fox, ice cream, robin, orchid, cupcake. */
    alts: string[];
  };
  diagrams: {
    badge: string;
    title: string;
    lead: string;
    points: Feature[];
    /** The other news of the version, one line each. */
    also: string;
    cta: string;
    /** In the order of the grid: decision, gauge, cycle, SWOT, ideas, funnel. */
    alts: string[];
  };
  infographics: {
    badge: string;
    title: string;
    lead: string;
    points: Feature[];
    note: string;
    cta: string;
    /** Map, survey, monthly report, cards, big numbers, bands. */
    alts: string[];
  };
  mockups: {
    badge: string;
    title: string;
    lead: string;
    points: Feature[];
    cta: string;
    /** In the order of the grid: honey jar, sleeve, T-shirt, pouch, jar, bottle. */
    alts: string[];
  };
  model3d: {
    title: string;
    lead: string;
    points: Feature[];
    alt: string;
    detailAlt: string;
    cta: string;
    zoom: string;
    close: string;
  };
  showcase: {
    title: string;
    items: { title: string; text: string; points: string[]; alt: string }[];
  };
  download: {
    title: string;
    lead: string;
    version: string;
    published: string;
    /** Shown when the site was built without the live release. */
    pinned: string;
    recommended: string;
    windows: { name: string; installer: string; installerNote: string; zip: string; zipNote: string; note: string };
    macos: { name: string; dmg: string; dmgNote: string; note: string };
    linux: { name: string; deb: string; debNote: string; appImage: string; appImageNote: string; note: string };
    checksums: string;
    notes: string;
    all: string;
    support: { text: string; done: string; link: string };
  };
  packs: {
    title: string;
    lead: string;
    free: string;
    soon: string;
    count: string;
    download: string;
    started: string;
    upcoming: string;
    /** `unit` replaces `count` for a pack whose items are not illustrations. */
    items: { name: string; text: string; alt: string; unit?: string }[];
    install: { title: string; steps: { title: string; text: string }[] };
    license: string;
  };
  /** Gafira Clip, the browser extension (spec 140). */
  clip: {
    title: string;
    lead: string;
    points: Feature[];
    cta: string;
    /** Under the store button: where the extension is and what it costs. */
    store: string;
    requires: string;
    requiresLink: string;
    newTab: string;
    /** How to connect the extension to Gafira, step by step. */
    setup: {
      title: string;
      steps: { title: string; text: string }[];
      linuxTitle: string;
      linuxText: string;
      appimage: string;
      deb: string;
      copy: string;
      copied: string;
    };
    /** The browser mock: the extension's own context-menu and toast labels. */
    mock: {
      label: string;
      menu: string[];
      saved: string;
      savedDetail: string;
    };
  };
  support: {
    title: string;
    lead: string;
    added: string;
    illustrations: string;
    includes: string;
    minimum: string;
    pwyw: string;
    /** Under the price of a fixed-price bundle. */
    fixed: string;
    buy: string;
    /** The button of a pack that is not on sale yet. */
    soon: string;
    newTab: string;
    gallery: {
      open: string;
      prev: string;
      next: string;
      close: string;
      of: string;
      zoomIn: string;
      zoomOut: string;
      slides: string;
    };
    /**
     * `includes` replaces the shared line for a pack that holds only part of the free version.
     * `unit` and `added` replace `illustrations` and `added` for a pack whose items are not illustrations.
     */
    items: {
      name: string;
      text: string;
      alt: string;
      samples: string[];
      includes?: string;
      unit?: string;
      added?: string;
    }[];
    points: string[];
    note: string;
  };
  cta: { title: string; text: string; button: string };
  footer: {
    tagline: string;
    product: string;
    releases: string;
    rights: string;
    language: string;
    legal: string;
    privacy: string;
    terms: string;
    cookies: string;
  };
  consent: { title: string; text: string; policy: string; accept: string; reject: string };
  notFound: { title: string; text: string; home: string };
}

const es: Copy = {
  meta: {
    title: 'Gafira | Diseño gráfico para Windows, macOS y Linux',
    description:
      'Crea etiquetas, diagramas, presentaciones y diplomas desde Excel. Guarda tus diseños en tu equipo y exporta imágenes, PDF o PowerPoint.',
    ogAlt: 'Gafira, haz visibles tus ideas: programa de diseño gráfico para Windows, macOS y Linux, junto al editor con una plantilla abierta',
  },
  nav: {
    features: 'Funciones',
    how: 'Cómo funciona',
    download: 'Descargar',
    packs: 'Paquetes gratis',
    support: 'Apóyanos',
    clip: 'Gafira Clip',
    skip: 'Saltar al contenido',
    language: 'Idioma',
    menu: 'Menú',
    close: 'Cerrar menú',
    theme: 'Cambiar entre modo claro y oscuro',
    themeShort: 'Claro / oscuro',
    top: 'Volver arriba',
  },
  hero: {
    title: 'Haz visibles tus ideas.',
    lead: 'Gafira es un programa de diseño para crear publicaciones, presentaciones, invitaciones e impresos en minutos. Elige una plantilla, personalízala y compártela, desde tu equipo.',
    download: 'Descargar Gafira',
    downloadFor: 'Descargar para',
    features: 'Ver funciones',
    platforms: 'Windows · macOS · Linux',
    screenAlt: 'El editor de Gafira con un anuncio de pizzería: el titular «PIZZA 2×1» brilla con el efecto Neón elegido en el panel Efectos',
    slides: {
      label: 'Capturas de Gafira',
      editor: 'Editor',
      mockups: 'Mockups',
      mockupsAlt:
        'Gafira con la etiqueta plana de un jabón de manos a la izquierda y la misma etiqueta puesta en un frasco ámbar a la derecha',
      packs: 'Ilustraciones',
      packsAlt:
        'Gafira con paquetes de ilustraciones instalados y una página llena de ellas: lazos, esquineros, un farol, un pastel, rosas, globos y un osito',
      flowers: 'Flores',
      flowersAlt:
        'Gafira con el paquete Flores botánicas abierto y una página llena de flores: rosas de varios colores, girasoles, un anturio, una fucsia y una heliconia',
      model3d: 'Modelos 3D',
      model3dAlt: 'Gafira girando un modelo 3D de un dragón de cristal, con las vistas rápidas y los controles de cámara',
      pause: 'Pausar las capturas',
      play: 'Reanudar las capturas',
    },
    chips: { effect: 'Efecto Neón aplicado', colors: 'Colores del diseño', exported: 'Exportado en PDF' },
  },
  how: {
    title: 'De la idea al diseño en tres pasos',
    steps: [
      {
        title: 'Elige',
        text: 'Empieza con una plantilla para redes sociales, presentaciones, impresos, invitaciones, documentos o web, o con un tamaño propio.',
      },
      {
        title: 'Personaliza',
        text: 'Cambia textos, colores, fotos y formas. Arrastra, alinea y ordena las capas hasta que se vea como lo imaginas.',
      },
      {
        title: 'Comparte',
        text: 'Exporta en PNG, JPEG, WebP, AVIF, TIFF, SVG, PDF o PowerPoint, listo para publicar o imprimir.',
      },
    ],
    motion: {
      label: 'Video sin sonido: se elige la plantilla Taller de IA, cambia de tema, recibe el efecto Neón en el titular y una corona de gemas, y se exporta en PDF.',
      play: 'Reproducir video',
      pause: 'Pausar video',
      jump: 'Ver en el video',
    },
  },
  features: {
    title: 'Todo lo que necesitas para diseñar',
    lead: 'Efectos, temas y pinceles que convierten una idea sencilla en una pieza que se recuerda. Todo lo que ves aquí está hecho con Gafira.',
    highlights: [
      {
        title: 'Un tema, otro carácter',
        text: 'Arrastra para comparar. Un clic en Temas cambia los colores y las fuentes de todo el diseño a la vez; las fotos no se tocan.',
        alt: '',
      },
      {
        title: 'Relieves que se tallan',
        text: 'Gema, cristal, esfera o bloque: volumen, texturas y materiales como el oro para formas e imágenes.',
        alt: 'Una estrella fucsia con el relieve Gema brillante, tallada en facetas como un rubí',
      },
      {
        title: 'Letras que se hacen notar',
        text: 'Neón, eco, contorno, desalineado o texto curvo, con 56 familias tipográficas para combinarlos.',
        alt: 'El titular «Hecho es mejor que perfecto» con el efecto Desalineado en turquesa sobre coral',
      },
      {
        title: 'Pinceles con carácter',
        text: 'Dibuja a mano con tinta china, acuarela, tiza o neón, o deja un camino de gemas con un solo trazo. Cada trazo se puede editar.',
        alt: 'Retrato de una mujer sonriente intervenido a mano: un sol amarillo de pincel seco, una corona rosa con gemas, rayos de tiza, ramas, estrellas y corazones',
      },
    ],
    compare: {
      before: 'Original',
      after: 'Marea de Jade',
      label: 'Comparar el diseño original con el tema Marea de Jade',
      beforeAlt: 'Portada de revista «Voces que crean»: retrato en un arco sobre crema y terracota, con título en letra con serifa',
      afterAlt: 'La misma portada con el tema Marea de Jade: fondo verde petróleo, franja jade y título en letra sin serifa',
    },
    more: {
      title: 'Y además',
      groups: [
        {
          title: 'Efectos y estilo',
          items: [
            { icon: 'sparkle', label: '14 efectos de luz' },
            { icon: 'selection-background', label: '16 tipos de sombra' },
            { icon: 'circle-dashed', label: '13 contornos' },
            { icon: 'shapes', label: '265 formas' },
            { icon: 'text-b', label: 'Estilo en parte del texto' },
            { icon: 'eyedropper', label: 'Gotero y degradados' },
          ],
        },
        {
          title: 'Imágenes y recursos',
          items: [
            { icon: 'magic-wand', label: 'Quitar fondo con IA en tu equipo' },
            { icon: 'images', label: 'Fotos, iconos e ilustraciones' },
            { icon: 'file-arrow-down', label: 'Importa SVG y PDF' },
            { icon: 'chart-bar', label: 'Tablas, gráficos y QR' },
            { icon: 'tree-structure', label: 'Diagramas y conectores' },
            { icon: 'smiley', label: 'Emojis y símbolos' },
            { icon: 'function', label: 'Ecuaciones' },
            { icon: 'package', label: 'Paquetes de recursos' },
            { icon: 't-shirt', label: 'Mockups fotorrealistas' },
            { icon: 'dots-nine', label: 'Formas con patrones' },
          ],
        },
        {
          title: 'Para trabajar rápido',
          items: [
            { icon: 'layout', label: '75 plantillas' },
            { icon: 'arrows-out', label: 'Redimensionar' },
            { icon: 'table', label: 'Crear en lote desde Excel' },
            { icon: 'palette', label: 'Kits de marca' },
            { icon: 'tabs', label: 'Pestañas' },
            { icon: 'stack', label: 'Capas, guías e imán' },
            { icon: 'cursor-click', label: 'Copiar estilo' },
            { icon: 'keyboard', label: 'Atajos personalizables' },
            { icon: 'text-t', label: 'Corrector ortográfico' },
            { icon: 'printer', label: 'Imprimir' },
            { icon: 'export', label: 'PNG, SVG, PDF y PowerPoint' },
          ],
        },
      ],
    },
  },
  next: {
    badge: 'Nuevo en Gafira 2.6',
    title: 'Dale movimiento a tus diseños',
    lead: 'Añade un GIF o una animación como cualquier otra imagen y mira cómo se mueve en la página y al presentar.',
    points: [
      {
        icon: 'film-strip',
        title: 'Imágenes animadas',
        text: 'GIF, APNG, WebP, Lottie y SVG. Recórtalas, ponlas en un marco y cambia su velocidad. En Biblioteca tienen su propia pestaña.',
      },
      {
        icon: 'palette',
        title: 'Guarda en tu marca con el clic derecho',
        text: 'Lo que creas en la página pasa a los gráficos, iconos, fotos o logos de tu marca, listo para el siguiente diseño.',
      },
      {
        icon: 'presentation',
        title: 'Presenta con transiciones',
        text: 'Elige entre once transiciones y pasa de página con un clic a los lados. Lo que dibujas al presentar queda suave.',
      },
      {
        icon: 'text-t',
        title: 'Textos que siguen una curva',
        text: 'Escribe sobre un trazo o alrededor de una forma, o convierte tus letras en formas para darles tu estilo.',
      },
    ],
    also: 'También en la 2.6: exporta en TIFF a 300 ppp para la imprenta y elige el perfil de color de tus imágenes. Al exportar, una animación queda como imagen fija.',
    cta: 'Descargar Gafira',
    sample: 'Hoy hay café',
    alts: {
      motion: 'Un diseño con una taza de café de la que sale vapor en movimiento',
      brand: 'El diálogo «Guardar en una marca» de Gafira: la marca, dónde guardar y el nombre',
    },
  },
  shapes: {
    badge: 'Nuevo en Gafira 2.5',
    title: 'Crea tu logotipo uniendo formas simples',
    lead: 'Cuatro formas se convierten en una nube con un clic. Une, resta y corta formas, líneas y tus propios dibujos, sin saber de diseño.',
    points: [
      {
        icon: 'unite',
        title: 'Une y resta con un clic',
        text: 'Selecciona dos o más formas y elige Unión, Diferencia, Intersección o Exclusión en la barra.',
      },
      {
        icon: 'eye',
        title: 'Mira el resultado antes',
        text: 'Deja el puntero sobre una operación y verás cómo queda. Si no te convence, se deshace en un paso.',
      },
      {
        icon: 'pencil-simple',
        title: 'También con lo que dibujas',
        text: 'Las pinceladas, las curvas y las líneas de Dibujo se unen y se cortan tal como las ves.',
      },
      {
        icon: 'text-aa',
        title: 'Escribe sin errores',
        text: 'El corrector marca la ortografía y la puntuación mientras escribes. Funciona en tu equipo, en español e inglés, y puedes descargar otros 60 idiomas.',
      },
    ],
    also: 'También en la 2.5: los textos largos que pegas se acomodan en un párrafo, y cambias el idioma de Gafira desde el menú Ver.',
    cta: 'Descargar Gafira',
    alts: {
      cloud: 'Una nube hecha con cuatro formas de colores en Gafira, con el contorno que tendrá al unirlas',
      menu: 'El menú de operaciones vectoriales de Gafira: Unión, Diferencia, Intersección, Exclusión, División y más, con sus atajos',
    },
  },
  documents: {
    badge: 'Nuevo en Gafira 2.4',
    title: 'Emojis, símbolos y fórmulas en tus diseños',
    lead: 'Crea guías de estudio, clases y publicaciones con ecuaciones bien escritas y emojis a todo color. Los eliges, los sueltas en la página y listo.',
    points: [
      {
        icon: 'function',
        title: 'Ecuaciones que se cambian con un clic',
        text: '121 fórmulas de matemáticas, física, química, estadística y finanzas. Toca una parte y escribe «2x/3»: la fracción se acomoda sola.',
      },
      {
        icon: 'smiley',
        title: 'Todos los emojis, a color',
        text: '1923 emojis con tonos de piel, nítidos en grande y en pequeño. Encuéntralos por su nombre.',
      },
      {
        icon: 'asterisk',
        title: 'Caracteres que no están en tu teclado',
        text: 'Monedas, flechas, letras griegas, fracciones y más: 885 símbolos que entran en tu texto, justo donde está el cursor.',
      },
      {
        icon: 'keyboard',
        title: 'Atajos a tu gusto',
        text: 'Cambia cualquier atajo pulsando las teclas nuevas. Gafira te avisa si ya están en uso.',
      },
    ],
    also: 'También en la 2.4: al exportar ves cada página y su peso aproximado antes de guardar, y las imágenes pequeñas se ven más nítidas.',
    cta: 'Descargar Gafira',
    alts: {
      equation: 'El editor de ecuaciones de Gafira con la fórmula cuadrática y una de sus letras elegida para cambiarla',
      emojis: 'La lista de emojis de Gafira: caritas, personas y animales a color, con el buscador y los tonos de piel',
    },
  },
  popout: {
    badge: 'Nuevo en Gafira 2.3',
    title: 'Imágenes que se salen del marco',
    lead: 'Elige una imagen con fondo transparente y pulsa una vez: queda sobre una forma de color y su parte de arriba sobresale. Sin duplicar fotos ni borrar píxeles.',
    points: [
      {
        icon: 'star-four',
        title: 'La forma que quieras',
        text: 'Destello, círculo, corazón, arco y más, con una vista previa de tu propia imagen. También sirve una forma que hayas dibujado.',
      },
      {
        icon: 'selection',
        title: 'Tú decides qué sobresale',
        text: 'Elige un lado y arrastra la guía hasta donde quieras, o rodea a mano las partes que se muestran y las que no.',
      },
      {
        icon: 'palette',
        title: 'Fotos con los colores de tu marca',
        text: '«Recolorear» lleva cualquier foto a una paleta de uno a ocho colores en un clic.',
      },
      {
        icon: 'magic-wand',
        title: 'Reflejos, píxeles y fusiones',
        text: 'Añade un reflejo, convierte la foto en píxeles o fúndela con lo que tiene debajo. La original no cambia.',
      },
    ],
    also: 'También en la 2.3: exporta una página cortada por sus guías, ideal para carruseles, e inclina imágenes, formas y textos.',
    cta: 'Descargar Gafira',
    alts: [
      'Hibisco rojo que sobresale de un destello azul',
      'Zorro con suéter que asoma por encima de un círculo menta',
      'Helado de dos bolas que sale de un cuadro redondeado',
      'Petirrojo con gorro navideño que sobresale de un arco',
      'Orquídea amarilla que sale de un hexágono violeta',
      'Cupcake con una cereza que sobresale de un corazón',
    ],
  },
  diagrams: {
    badge: 'Nuevo en Gafira 2.2',
    title: 'Diagramas listos para editar',
    lead: 'Explica un proceso, ordena ideas o compara opciones sin empezar de cero. Elige un diagrama, cambia el texto y muévelo todo: las flechas siguen a sus formas.',
    points: [
      {
        icon: 'tree-structure',
        title: '46 diagramas en nueve grupos',
        text: 'Flujos, carriles, organigramas, mapas mentales, FODA, comparaciones, embudos, líneas de tiempo y medidores, en Elementos › Diagramas.',
      },
      {
        icon: 'flow-arrow',
        title: 'Conectores que se doblan',
        text: 'Une dos formas arrastrando desde su borde. La línea puede ser recta, curva o en codo, y llevar texto.',
      },
      {
        icon: 'plus-circle',
        title: 'Añade pasos y el resto se acomoda',
        text: '«Añadir paso» y «Añadir rama» abren hueco por ti. Los colores siguen el tema de la página y cada medidor tiene su valor.',
      },
      {
        icon: 'package',
        title: 'Guarda y comparte los tuyos',
        text: 'Convierte una selección en diagrama y reúne varios en un paquete .gafpack.',
      },
    ],
    also: 'También en la 2.2: los archivos .gaf guardan solo lo que usa tu diseño y pesan menos, y las etiquetas de los mockups siguen la curva de cada envase.',
    cta: 'Descargar Gafira',
    alts: [
      'Diagrama de flujo de una decisión, con rombos, flechas y respuestas sí y no',
      'Medidor de velocidad con tramos de color y aguja en 128 km/h',
      'Ciclo de mejora continua: planear, hacer, verificar y actuar',
      'Análisis FODA con fortalezas, oportunidades, debilidades y amenazas',
      'Mapa de ideas sobre cómo ahorrar energía, con tres ramas',
      'Embudo de ventas de cinco etapas, de visitas a regreso',
    ],
  },
  infographics: {
    badge: 'Nuevo en Gafira 2.7',
    title: 'Infografías con tus datos',
    lead: 'Convierte una hoja de cálculo en una historia que se entiende de un vistazo. Combina cifras, mapas, gráficos y listas, y actualiza los números sin rehacer el diseño.',
    points: [
      {
        icon: 'chart-line-up',
        title: 'Cifras y mini gráficas',
        text: 'Tarjetas de resultado, barras de avance, anillos, medidores, pictogramas y seis mini gráficas para acompañar un número.',
      },
      {
        icon: 'map-trifold',
        title: '31 mapas para colorear con datos',
        text: 'El mundo, siete regiones y 23 países por divisiones. Escribe el nombre o el código de cada lugar y Gafira lo colorea.',
      },
      {
        icon: 'list-numbers',
        title: 'Ocho bloques de lista',
        text: 'Pasos, consejos, tarjetas, tareas y razones. Añade o quita un elemento y el resto se acomoda.',
      },
      {
        icon: 'table',
        title: 'Vinculadas a tu hoja',
        text: 'Conecta un gráfico a tu archivo de Excel o CSV. Al mes siguiente, revisa los cambios antes de aplicarlos.',
      },
    ],
    note: 'Incluye doce plantillas de infografía. Las cifras de las imágenes son de ejemplo.',
    cta: 'Descargar Gafira',
    alts: [
      'Infografía con un mapa de Colombia coloreado por departamentos según los hogares con internet',
      'Infografía de una encuesta de lectura con un anillo de 72 %, un pictograma y barras por género',
      'Informe mensual con cuatro tarjetas de cifras, una línea de ventas y barras de procedencia',
      'Seis tarjetas con icono: ideas, metas, equipo, fechas, diálogo y calidad',
      'Cuatro pasos con números grandes: escucha, diseña, prueba y mejora',
      'Cinco franjas numeradas de colores con consejos para ahorrar energía',
    ],
  },
  mockups: {
    badge: 'Nuevo en Gafira 2.1',
    title: 'Mockups fotorrealistas',
    lead: 'Pon tu diseño en botellas, tarros, bolsas, camisetas y cajas. Gafira lo curva con el envase, lo pliega con la tela y le aplica la luz, las sombras y los brillos de la foto, sin salir del programa.',
    points: [
      {
        icon: 'images-square',
        title: '28 mockups incluidos',
        text: 'Ropa, hogar, envases y embalaje en Elementos › Mockups. Arrastra una imagen sobre la zona de impresión y listo.',
      },
      {
        icon: 'arrows-clockwise',
        title: 'Mangas de 360°',
        text: 'La etiqueta da la vuelta completa a la botella y la giras para elegir qué parte se ve.',
      },
      {
        icon: 'sliders-horizontal',
        title: 'Ajusta el diseño',
        text: 'Muévelo y escálalo sobre la vista previa, alinéalo, voltéalo, ponle un color de fondo y aplícale los ajustes y efectos de las imágenes.',
      },
      {
        icon: 'package',
        title: 'Más con paquetes',
        text: 'Instala paquetes de mockups, como «Envases naturales», y conviértelos en imagen con «Rasterizar mockup».',
      },
    ],
    cta: 'Descargar Gafira',
    alts: [
      'Tarro de miel con la etiqueta Dorada, compuesto en Gafira',
      'Botella con una manga de 360° color frutos rojos',
      'Camiseta blanca con el logotipo Isla en el pecho',
      'Bolsa de pie negra con la etiqueta Verde',
      'Tarro blanco con el logotipo Isla',
      'Botella de miel con su etiqueta',
    ],
  },
  model3d: {
    title: 'Objetos 3D en tus diseños',
    lead: 'Nuevo en Gafira 0.3.0: importa un modelo 3D (.glb u .obj) y colócalo como cualquier imagen. Con doble clic lo giras, lo mueves y eliges desde dónde se ve, con controles pensados para quien nunca ha usado un programa 3D.',
    points: [
      {
        icon: 'upload-simple',
        title: 'Importa y arrastra',
        text: 'Desde «Importar archivo…», arrastrándolo al lienzo o desde Biblioteca, que guarda una vista previa de cada modelo.',
      },
      {
        icon: 'arrows-clockwise',
        title: 'Gira, mueve y escala',
        text: 'Aros y flechas de colores sobre el propio modelo, un cubo de orientación y vistas rápidas: frente, lados, arriba e isométrica.',
      },
      {
        icon: 'sun',
        title: 'Luz y cámara',
        text: 'Iluminación suave, de estudio o dramática, y una cámara que rodea el modelo, se acerca y cambia la perspectiva.',
      },
      {
        icon: 'download-simple',
        title: 'Exporta con transparencia',
        text: 'Se guarda dentro del archivo .gaf y se exporta tal como lo ve su cámara, con fondo transparente.',
      },
    ],
    alt: 'El editor de Gafira con un tiranosaurio 3D, los aros de colores para girarlo y el panel Objeto 3D abierto',
    detailAlt: 'Detalle del lienzo: los aros para girar el modelo, el cubo de orientación y la barra Girar, Mover, Escalar y Cámara',
    cta: 'Descargar Gafira',
    zoom: 'Ampliar el detalle del lienzo',
    close: 'Cerrar',
  },
  showcase: {
    title: 'Así se ve Gafira',
    items: [
      {
        title: 'Un editor claro y directo',
        text: 'Tu diseño ocupa el centro. Elige un elemento y sus opciones aparecen justo donde las necesitas: en la barra superior, junto a la selección y a la derecha.',
        points: ['Colores del diseño siempre a mano', 'Fuente, tamaño y alineación en la barra', 'Deshacer y rehacer en cada paso'],
        alt: 'El editor de Gafira con un anuncio de oferta amarillo y fucsia y el texto «-40%» seleccionado',
      },
      {
        title: 'Empieza por una plantilla',
        text: 'Plantillas listas para redes sociales, presentaciones, impresos y correo, con fotos e ilustraciones incluidas. Filtra por tipo o búscala por nombre.',
        points: ['Redes sociales, presentaciones e impresos', 'Fotos e ilustraciones incluidas', 'Todo se puede cambiar'],
        alt: 'La galería de plantillas de Gafira con posts de Instagram de colores: oferta, charla en vivo, receta y más',
      },
      {
        title: 'Exporta en el formato justo',
        text: 'Ve la vista previa, elige formato, páginas, escala y calidad, y recuerda tu configuración para la próxima vez.',
        points: ['PNG, JPG, WebP, AVIF, TIFF, PDF, SVG y PowerPoint', 'Fondo transparente', 'Exporta en segundo plano'],
        alt: 'El diálogo Exportar de Gafira con la lista de formatos abierta y la vista previa de un diseño',
      },
    ],
  },
  download: {
    title: 'Descarga Gafira',
    lead: 'Elige tu sistema. Las descargas vienen de la publicación oficial en GitHub.',
    version: 'Versión',
    published: 'Publicada el',
    pinned: 'Última versión comprobada. Mira si hay una más reciente en la lista oficial.',
    recommended: 'Para tu equipo',
    windows: {
      name: 'Windows',
      installer: 'Instalador',
      installerNote: '.exe · x86-64 · se instala',
      zip: 'Versión portable',
      zipNote: '.zip · x86-64 · sin instalar',
      note: 'Windows 10 u 11 de 64 bits. Si Windows muestra un aviso, comprueba que el archivo viene de esta página y que su suma SHA-256 coincide antes de decidir.',
    },
    macos: {
      name: 'macOS',
      dmg: 'Imagen de disco',
      dmgNote: '.dmg · Apple Silicon',
      note: 'macOS 12 o posterior, con chip de Apple. Esta versión aún no está notarizada por Apple, así que macOS puede avisarte: comprueba el origen y la suma SHA-256 del archivo.',
    },
    linux: {
      name: 'Linux',
      deb: 'Paquete .deb',
      debNote: '.deb · x86-64 · Ubuntu y Debian',
      appImage: 'AppImage',
      appImageNote: '.AppImage · x86-64 · sin instalar',
      note: 'Linux de 64 bits. El AppImage necesita permiso de ejecución: chmod +x Gafira-*.AppImage',
    },
    checksums: 'Sumas SHA-256',
    notes: 'Notas de la versión',
    all: 'Todas las versiones',
    support: {
      text: 'Gafira es gratis. Si quieres apoyar su desarrollo,',
      done: 'Tu descarga empezó. ¡Gracias por usar Gafira! Si quieres apoyar su desarrollo,',
      link: 'llévate un paquete completo de ilustraciones',
    },
  },
  packs: {
    title: 'Paquetes de ilustraciones e iconos gratis',
    lead: 'Descarga paquetes de clip art e iconos con fondo transparente, instálalos en Gafira y úsalos en tus diseños.',
    free: 'Gratis',
    soon: 'Muy pronto',
    count: '{n} ilustraciones',
    download: 'Descargar gratis',
    started: 'Descarga iniciada',
    upcoming: 'Disponible muy pronto',
    items: [
      {
        name: 'Clip art navideño',
        text: 'Personajes, animales, dulces y objetos de Navidad para tarjetas, invitaciones y publicaciones.',
        alt: 'Un panda rojo, un reno con luces, una osa pastelera, un búho nival y Papá Noel',
      },
      {
        name: 'Ornamentos navideños',
        text: 'Esquineros, marcos, divisores, coronas, lazos y filigranas para decorar tus diseños de Navidad.',
        alt: 'Campanas con lazo, una corona con piñas, un esquinero con flor de Pascua, un marco ovalado y velas',
      },
      {
        name: 'Ornamentos para toda ocasión',
        text: 'Bodas, grados, cumpleaños y decoraciones para cualquier celebración.',
        alt: 'Un pastel de boda, un birrete de grado, un osito con globos, anillos de boda y un esquinero de girasoles',
      },
      {
        name: 'Plantas, hojas y arbustos',
        text: 'Hojas, bambú, arbustos, hierbas medicinales y follaje navideño en estilo botánico realista.',
        alt: 'Una hoja de monstera, una flor de Pascua, lavanda, un coleo y un hibisco',
      },
      {
        name: 'Flores botánicas',
        text: 'Rosas, girasoles, orquídeas, capullos y flores tropicales en estilo botánico realista.',
        alt: 'Un girasol, una rosa roja, una orquídea, una dalia y un ave del paraíso',
      },
      {
        name: 'Ramas, ramos y arreglos',
        text: 'Ramos de rosas, ramas florales, enredaderas, pampas y arreglos tropicales en estilo botánico realista.',
        alt: 'Un ramo de rosas de colores, una rama de peonías, hortensias azules, heliconias y una rama de eucalipto',
      },
      {
        name: 'Frutas botánicas',
        text: 'Frutas tropicales, exóticas, cítricos, bayas, mitades jugosas y verduras en estilo botánico realista.',
        alt: 'Un mango con su mitad en cubos, una pitahaya abierta, una piña, fresas y media fruta de kiwi',
      },
      {
        name: 'Comidas del mundo',
        text: 'Platos de todo el mundo: comida asiática, pizzas, pollo asado, desayunos, mariscos, postres y platos vegetarianos en un estilo cálido y detallado.',
        alt: 'Dumplings al vapor, sushi, un pollo asado, pancakes con frutos rojos y donas',
      },
      {
        name: 'Stickers y recursos variados',
        text: 'Stickers para docentes, kawaii, café, deportes, útiles, historias, hojas botánicas, etiquetas, papeles artesanales y plantillas.',
        alt: 'Un gatito kawaii con un corazón, un café latte, un balón de fútbol, un sticker que dice «Te quiero» y una hoja de monstera',
      },
      {
        name: 'Tarjetas y notas',
        text: 'Tarjetas tiernas, kawaii y para celebrar, bodas, quinceañeras y graduaciones, tarjetas para historias y notas adhesivas pastel.',
        alt: 'Una tarjeta naranja con un osito y un regalo, una nota con forma de nube, una tarjeta de quinceañera, una tarjeta con un zorro que toca la guitarra y una nota con forma de corazón',
      },
      {
        name: 'Papeles y fondos',
        text: 'Papeles vintage, japoneses y con flores secas, formas geométricas, hojas para escribir, paneles de piedra, menús y diplomas.',
        alt: 'Una hoja verde para escribir, un corazón de papel lila, un papel japonés con olas, un panel de piedra arenisca y una tarjeta vintage con flores secas',
      },
      {
        name: 'Plantas medicinales',
        text: 'Plantas medicinales y aromáticas en estilo botánico: manzanilla, sábila, caléndula, romero, lavanda, jengibre, eucalipto y muchas más.',
        alt: 'Una rama de manzanilla en flor, una planta de ají con frutos rojos, una sábila, una caléndula y una rama de achiote con sus frutos',
      },
      {
        name: 'Marcos de dispositivos',
        text: 'Teléfonos, portátiles, relojes, consolas portátiles y ventanas de navegador en SVG vectorial, con un marco de foto en la pantalla. Requiere Gafira 1.8.0 o posterior.',
        alt: 'Un portátil plateado con un paisaje de montañas en la pantalla, un teléfono con la foto de una chef, un reloj con la foto de una mujer sonriente, una ventana de navegador con la foto de un hombre con gafas y una consola portátil azul y roja con un paisaje',
        unit: '{n} dispositivos',
      },
      {
        name: 'Decoraciones kawaii — Garabatos y adornos',
        text: 'Garabatos, adornos, flechas y trazos en estilo tiza, tiza blanca, marcador y pastel para decorar textos, fotos y publicaciones.',
        alt: 'Un paraguas lila y menta, una corona amarilla con un corazón, una fresa rosa, unos signos de exclamación coral y un telescopio menta, todos en tiza de colores',
      },
      {
        name: 'Decoraciones kawaii — Personajes',
        text: 'Animales, comidas y objetos kawaii en fieltro, crayola, hilos de lana, tejido a crochet y tiza.',
        alt: 'Un panda rojo de fieltro, un pingüino tejido a crochet, un cupcake con una fresa en crayola, un conejito dentro de una taza en tiza y una concha de hilo de lana',
      },
      {
        name: 'Iconos isométricos de nube',
        text: 'Servidores, bases de datos, redes, seguridad, colas, IA, edificios, zonas y flechas en SVG para diagramas de arquitectura. Sin marcas, a la misma escala y con colores editables.',
        alt: 'Un grupo de servidores, un centro de datos, contenedores apilados, una caja de almacenamiento y un portátil, todos en estilo isométrico',
        unit: '{n} iconos',
      },
      {
        name: 'Iconos de arquitectura de AWS',
        text: 'Los iconos oficiales de servicios, recursos y grupos en SVG. © Amazon Web Services, sin modificar, con licencia CC BY-ND 2.0. Gafira no tiene relación con AWS.',
        alt: 'Los iconos de AWS Lambda, Amazon S3, Amazon EC2, Amazon DynamoDB y Amazon CloudFront',
        unit: '{n} iconos',
      },
    ],
    install: {
      title: 'Cómo usarlos',
      steps: [
        { title: 'Descarga', text: 'Guarda el archivo .gafpack en tu equipo.' },
        { title: 'Instala', text: 'Ábrelo con doble clic o desde Inicio → Instalar paquete en Gafira.' },
        { title: 'Diseña', text: 'Encuéntralos en Elementos → Ilustraciones o Iconos y arrástralos a tu página.' },
      ],
    },
    license:
      'Puedes usarlas en diseños hechos con Gafira, también comerciales. No se pueden revender ni redistribuir como ilustraciones sueltas. Los iconos de AWS tienen su propia licencia, CC BY-ND 2.0: consérvalos sin cambios y con su atribución si los compartes.',
  },
  clip: {
    title: 'Guarda en Gafira lo que encuentres online',
    lead: 'Gafira Clip es la extensión de Gafira para Chrome, Edge y Brave. Guarda imágenes, SVG, PDF, modelos 3D y capturas de pantalla directamente en la Biblioteca de Gafira. Todo se queda en tu equipo.',
    points: [
      {
        icon: 'images',
        title: 'Clic derecho y listo',
        text: 'Guarda una imagen en su versión más grande, o escanea la página y guarda varias a la vez.',
      },
      {
        icon: 'selection-plus',
        title: 'Capturas de pantalla',
        text: 'Captura la parte visible de la página o el área que elijas, también con atajos de teclado.',
      },
      {
        icon: 'shield-check',
        title: 'Nada sale de tu equipo',
        text: 'Sin cuentas ni analítica. La extensión entrega cada archivo a Gafira en tu equipo y no envía nada a internet.',
      },
    ],
    cta: 'Añadir a Chrome',
    store: 'Gratis en Chrome Web Store',
    requires: 'Necesita Gafira instalado en tu equipo: el puente gafira-bridge viene con la aplicación.',
    requiresLink: 'Descargar Gafira',
    newTab: '(se abre en una pestaña nueva)',
    setup: {
      title: 'Cómo conectarla',
      steps: [
        {
          title: 'Instala Gafira y ábrelo una vez',
          text: 'Con Gafira 1.7 o posterior, en Windows y macOS ese primer inicio conecta la extensión.',
        },
        {
          title: 'Añade Gafira Clip',
          text: 'Desde Chrome Web Store. Funciona en Chrome, Edge y Brave.',
        },
        {
          title: 'Reinicia el navegador',
          text: 'Cierra todas sus ventanas y vuelve a abrirlo. Gafira no tiene que estar abierto para guardar.',
        },
      ],
      linuxTitle: 'En Linux, un paso más',
      linuxText: 'Abre una terminal en la carpeta donde guardaste Gafira y ejecuta esta orden una sola vez:',
      appimage: 'Con el AppImage',
      deb: 'Con el paquete .deb',
      copy: 'Copiar',
      copied: 'Copiado',
    },
    mock: {
      label: 'Ejemplo: clic derecho sobre una imagen y «Guardar imagen en Gafira»',
      menu: ['Guardar imagen en Gafira', 'Guardar enlace en Gafira', 'Capturar pantalla visible', 'Capturar área seleccionada'],
      saved: 'Guardado en Gafira',
      savedDetail: 'flores.webp está en Biblioteca.',
    },
  },
  support: {
    title: 'Llévate la colección completa y apoya a Gafira',
    lead: 'Gafira es gratis. Si te resulta útil, compra un paquete oficial de ilustraciones: tú te llevas todas sus ilustraciones y nosotros podemos seguir desarrollándolo.',
    added: 'nuevas',
    illustrations: 'ilustraciones',
    includes: 'incluidas las 30 gratis',
    minimum: 'mínimo',
    pwyw: 'Paga lo que quieras',
    fixed: 'Las dos partes juntas',
    buy: 'Comprar en Gumroad',
    soon: 'Próximamente',
    newTab: '(se abre en una pestaña nueva)',
    gallery: {
      open: 'Ver en grande',
      prev: 'Anterior',
      next: 'Siguiente',
      close: 'Cerrar',
      of: 'de',
      zoomIn: 'Haz clic para acercar',
      zoomOut: 'Haz clic para alejar',
      slides: 'Ilustraciones del paquete',
    },
    items: [
      {
        name: 'Mockups de envases, mugs y bolsas',
        text: '8 mugs, 5 vasos y termos para sublimar, 4 latas de gaseosa, 6 cajas de comida, 5 bolsas de papel, 9 envases más y 24 frascos, botellas y bolsas, con fondo transparente. Suelta tu diseño y toma la curva, la luz y las sombras del producto. Requiere Gafira 2.1.0 o posterior.',
        alt: 'Una lata de gaseosa rodeada de mugs, bolsas de compras, un vaso de café, un balde de pollo, un termo y una botella de cerveza, todos con diseños impresos',
        samples: ['Una lata cubierta por completo con un diseño de frutas', 'Un mug con interior y asa turquesa y un estampado de flores', 'Un mug negro brillante con una luna dorada', 'Un balde de pollo con rayas naranjas', 'Una caja de hamburguesa en cartón kraft', 'Una bolsa de compras blanca con flores', 'Un gotero ámbar con etiqueta de sérum facial', 'Una botella con manga termoencogible completa'],
        includes: 'distintos de los 28 que ya trae Gafira',
        unit: 'mockups',
        added: 'nuevos',
      },
      {
        name: 'Clip art navideño',
        text: 'Animales tiernos, personajes, dulces y decoraciones de Navidad en varios estilos.',
        alt: 'Papá Noel con un árbol, un panda rojo, un reno con luces, un muñeco de nieve y una bola de nieve',
        samples: ['Mamá Noel con galletas', 'Un dragoncito con una esfera', 'Un zorro con suéter', 'Un petirrojo con gorro', 'Un caballito de balancín', 'Una chimenea con botas', 'Un duende navideño', 'Una camioneta con un árbol'],
      },
      {
        name: 'Ornamentos navideños',
        text: 'Esquineros, marcos, divisores, coronas, campanas y lazos en seis estilos dorados y festivos.',
        alt: 'Una corona con piñas y lazo, un esquinero con flor de Pascua, campanas, un marco y un farol',
        samples: ['Esquinero con piña nevada', 'Esquinero con farol', 'Corona con campanas', 'Etiqueta nevada con pinos', 'Bastones de caramelo con lazo', 'Esferas con lazo', 'Corona con cinta dorada', 'Marco de esquinas doradas'],
      },
      {
        name: 'Ornamentos para toda ocasión',
        text: 'Cumpleaños, bodas, grados, 32 esquineros, 16 emblemas temáticos, florales y más.',
        alt: 'Un pastel de cumpleaños, un osito con globos, un pastel de boda, un birrete y anillos de boda',
        samples: ['Un cupcake', 'Insignia «Feliz Cumpleaños»', 'Un arco de boda', 'Un libro con pluma', 'Una taza de café', 'Esquinero con luna y nube', 'Una pareja en un corazón', 'Un 50 dorado de aniversario'],
      },
      {
        name: 'Plantas, hojas y arbustos',
        text: 'Hojas, ramas, bambú, arbustos, hierbas medicinales y follaje navideño en 12 láminas botánicas.',
        alt: 'Una hoja de monstera, una flor de Pascua, lavanda, un coleo, un hibisco y una hoja de arce',
        samples: ['Bambú negro', 'Una rama de roble con bellotas', 'Un árbol de jade', 'Una pasiflora', 'Una cheflera variegada', 'Una flor de Pascua blanca', 'Un amarilis rojo', 'Caléndulas'],
      },
      {
        name: 'Flores botánicas',
        text: 'Clásicas de jardín, más de 30 girasoles, capullos, orquídeas, flores colombianas y series por color en 21 láminas botánicas.',
        alt: 'Una rosa roja, un girasol, una peonía, una dalia iridiscente, una orquídea, un ave del paraíso y una camelia',
        samples: ['Un capullo de loto', 'Una dalia azul', 'Un ranúnculo', 'Un hibisco', 'Una orquídea lluvia de oro', 'Un iris iridiscente', 'Una gloriosa', 'Un girasol bicolor'],
      },
      {
        name: 'Ramas, ramos y arreglos',
        text: 'Ramos de rosas con lazo, ramas florales, enredaderas, hierbas, pampas y arreglos tropicales en 30 láminas botánicas.',
        alt: 'Un ramo de rosas de colores con lazo, un ramo de rosas rojas, rosas verde jade, orquídeas, bastones del emperador y peonías',
        samples: ['Jengibres rojos', 'Una rama de pasifloras', 'Una cascada de rosas', 'Salvia en flor', 'Pampas beige', 'Lirios blancos', 'Rosas verde lima', 'Un ramo de rosas burdeos y lilas'],
      },
      {
        name: 'Frutas botánicas · Parte 1',
        includes: 'incluidas 15 de las 30 gratis',
        text: 'Frutas tropicales y exóticas: 10 mangos, chontaduros, frutas amazónicas, asiáticas y africanas, anonas, cocos y bodegones tropicales.',
        alt: 'Un mango con su mitad en cubos, una pitahaya, una piña, un mangostino, un rambután, una sandía y una mano de Buda',
        samples: ['Un mangostino', 'Una mazorca de cacao', 'Un durián', 'Media fruta de chontaduro', 'Un maracuyá', 'Un rambután abierto', 'Un fruto de baobab', 'Un bodegón de mangos y bananos'],
      },
      {
        name: 'Frutas botánicas · Parte 2',
        includes: 'incluidas 15 de las 30 gratis',
        text: 'Frutas de huerto, cítricos, bayas, ramitas con hojas, mitades jugosas, uvas y verduras como tomates, pimientos y berenjenas.',
        alt: 'Una manzana roja, cerezas, fresas, naranjas en rama, media fruta de kiwi, un limón y un pimiento rojo',
        samples: ['Una rama de manzanas', 'Kumquats en rama', 'Grosellas rojas', 'Media granada', 'Una rama de gulupas', 'Uvas negras', 'Tomates en rama', 'Un bodegón de cítricos'],
      },
      {
        name: 'Frutas botánicas · Colección completa',
        text: 'Las dos partes en una sola compra: frutas tropicales y exóticas, de huerto, cítricos, bayas y verduras, por menos que comprarlas por separado.',
        alt: 'Un mango con su mitad en cubos, fresas, una piña, media fruta de kiwi, una pitahaya, naranjas y cerezas',
        samples: ['Un mangostino', 'Una rama de manzanas', 'Una mazorca de cacao', 'Kumquats en rama', 'Un fruto de baobab', 'Uvas negras', 'Un bodegón de mangos y bananos', 'Un bodegón de cítricos'],
      },
      {
        name: 'Comidas del mundo · Parte 1',
        includes: 'incluidas 16 de las 30 gratis',
        text: 'Platos clásicos del mundo, comida asiática, estadounidense y rápida, comidas y desayunos balanceados y mariscos.',
        alt: 'Una hamburguesa con papas, sushi, una langosta, una paella, donas, dumplings, una tostada de aguacate, un cangrejo y nachos',
        samples: ['Una paella', 'Un ramen', 'Una hamburguesa con papas fritas', 'Un brisket', 'Una langosta gratinada', 'Un bibimbap', 'Un cono de helado', 'Un cangrejo picante'],
      },
      {
        name: 'Comidas del mundo · Parte 2',
        includes: 'incluidas 14 de las 30 gratis',
        text: 'Desayunos, pizzas, pollo asado, mariscos caribeños, platos norteamericanos, europeos y vegetarianos, y la lechona colombiana.',
        alt: 'Una pizza margarita, un pollo asado, una hamburguesa, pancakes, un cóctel de camarones, una porción de pizza, papas fritas, una paella y una hamburguesa vegetariana',
        samples: ['Una pizza margarita', 'Una pizza en forma de corazón', 'Waffles con fruta', 'Un cóctel de camarones', 'Una lechona entera', 'Una hamburguesa', 'Un tiramisú', 'Falafel con hummus'],
      },
      {
        name: 'Comidas del mundo · Colección completa',
        text: 'Las dos partes en una sola compra: platos de todo el mundo, desayunos, pizzas, pollo asado, mariscos y postres, por menos que comprarlas por separado.',
        alt: 'Una pizza margarita, una hamburguesa con papas, sushi, una langosta, un pollo asado, pancakes, donas, un cóctel de camarones y una paella',
        samples: ['Una paella', 'Una pizza margarita', 'Un ramen', 'Una lechona entera', 'Una langosta gratinada', 'Un tiramisú', 'Una hamburguesa con papas fritas', 'Waffles con fruta'],
      },
      {
        name: 'Tarjetas y notas',
        text: 'Tarjetas con animalitos, para celebrar, de saludo y para cada ocasión, bodas, quinceañeras y graduaciones, tarjetas para historias, papeles para mensajes y 32 notas adhesivas pastel.',
        alt: 'Una tarjeta con un conejito y un pastel, una nota con forma de nube, una tarjeta de quinceañera, una nota con un zorrito, una tarjeta con pingüinos, una tarjeta con patitos bajo la lluvia, una nota con un pingüino, una tarjeta con un oso y un globo, y una tarjeta de boda',
        samples: ['Una tarjeta con un conejito y un pastel', 'Una tarjeta de quinceañera', 'Una nota adhesiva con un zorrito', 'Una tarjeta con pingüinos', 'Una tarjeta con patitos bajo la lluvia', 'Una tarjeta de saludo con un oso y un globo', 'Una tarjeta de boda', 'Una nota adhesiva con un panda'],
      },
      {
        name: 'Papeles y fondos',
        text: 'Papeles vintage y antiguos con ornamentos, papeles y tarjetas con flores secas, papeles japoneses, fondos editoriales, formas geométricas, hojas botánicas para escribir, paneles de piedra, menús y diplomas.',
        alt: 'Un papel vintage con flores secas, una hoja con forma de corazón para escribir, una piedra rosa, un papel japonés con sakura, un corazón de papel lila, una tarjeta con flores secas, un diploma con borde azul, un pergamino y un menú con tomates',
        samples: ['Un papel vintage con flores secas', 'Una hoja con forma de corazón para escribir', 'Un panel de piedra rosa', 'Un papel japonés con flores de sakura', 'Un diploma con borde azul', 'Un pergamino', 'Un menú con tomates', 'Un panel de mármol'],
      },
      {
        name: 'Marcos de dispositivos',
        text: '26 teléfonos, 24 ventanas de navegador, 16 portátiles, una computadora todo en uno, 6 relojes y 8 consolas portátiles, genéricos y sin marcas, en SVG vectorial con un marco de foto en la pantalla. Requiere Gafira 1.8.0 o posterior.',
        alt: 'Teléfonos, ventanas de navegador, un portátil, relojes y consolas portátiles con paisajes en sus pantallas',
        samples: ['Un portátil ultrafino con un paisaje de montañas', 'Un teléfono verde con la foto de una mujer', 'Una ventana de navegador oscura con la foto de una mujer', 'Un reloj redondo dorado con la foto de una mujer', 'Una consola retro naranja con un paisaje', 'Una computadora todo en uno con la foto de un hombre', 'Un teléfono plegable lavanda en horizontal con un paisaje', 'Un portátil gamer con luces moradas y la foto de un hombre con gafas'],
        includes: 'incluidos los 12 gratis',
        unit: 'dispositivos',
        added: 'nuevos',
      },
      {
        name: 'Decoraciones kawaii — Garabatos y adornos',
        text: 'Adornos pastel y en tiza de colores, garabatos rosa y coral, garabatos en tiza blanca, de línea fina y con marcador, flechas y trazos para componer y trazos fotográficos en tiza.',
        alt: 'Un globo aerostático, unas cerezas, un corazón coral, una estrella de mar, una flor coral, un lazo rosa, un candado con forma de corazón, una flecha punteada y una espiral rosa',
        samples: ['Un globo aerostático en tiza de colores', 'Unas cerezas pastel', 'Una flor coral', 'Un lazo rosa', 'Un candado con forma de corazón', 'Un corazón coral con marcador', 'Una espiral rosa en tiza', 'Una flecha punteada lila'],
      },
      {
        name: 'Decoraciones kawaii — Personajes',
        text: 'Animales, comidas y objetos kawaii en fieltro, algodón y lana, crayola, crayola y tiza, hilos de lana, tejido a crochet y tiza.',
        alt: 'Un ajolote tejido a crochet, una sandía, un capibara, un conejito de fieltro, un zorro, un arcoíris de lana, una rana, un panda con bambú y un pez dorado',
        samples: ['Un ajolote tejido a crochet', 'Un conejito de fieltro con un lazo', 'Un zorro en crayola', 'Un arcoíris de hilo de lana', 'Una rana en tiza', 'Una sandía tejida', 'Un capibara con una hoja en crayola', 'Un panda tejido con bambú'],
      },
    ],
    points: ['Uso personal y comercial', 'Fondo transparente, listas para Gafira', 'Pago a través de Gumroad'],
    note: 'Cada compra financia nuevas funciones, correcciones y más paquetes para todos.',
  },
  cta: {
    title: 'Empieza a crear',
    text: 'Descarga Gafira y convierte tu próxima idea en un diseño listo para compartir.',
    button: 'Descargar Gafira',
  },
  footer: {
    tagline: 'Haz visibles tus ideas.',
    product: 'Producto',
    releases: 'Versiones en GitHub',
    rights: 'Todos los derechos reservados.',
    language: 'Idioma',
    legal: 'Legal',
    privacy: 'Política de privacidad',
    terms: 'Términos y condiciones',
    cookies: 'Preferencias de cookies',
  },
  consent: {
    title: 'Cookies de analítica',
    text: 'Si lo aceptas, usamos Google Analytics (Google LLC, Estados Unidos) para saber cuántas visitas y descargas tiene Gafira y desde dónde: instala cookies y envía a Google datos de uso de este navegador. Si lo rechazas, no se carga nada de Google. Puedes cambiar tu elección cuando quieras en «Preferencias de cookies», al pie de la página.',
    policy: 'Política de privacidad',
    accept: 'Aceptar',
    reject: 'Rechazar',
  },
  notFound: {
    title: 'No encontramos esta página',
    text: 'Puede que el enlace haya cambiado. Vuelve al inicio para seguir.',
    home: 'Ir al inicio',
  },
};

const en: Copy = {
  meta: {
    title: 'Gafira | Graphic design for Windows, macOS and Linux',
    description:
      'Create labels, diagrams, presentations and certificates from Excel. Save your designs on your computer and export images, PDF or PowerPoint.',
    ogAlt: 'Gafira, bring your ideas to life: graphic design software for Windows, macOS and Linux, next to the editor with a template open',
  },
  nav: {
    features: 'Features',
    how: 'How it works',
    download: 'Download',
    packs: 'Free packs',
    support: 'Support us',
    clip: 'Gafira Clip',
    skip: 'Skip to content',
    language: 'Language',
    menu: 'Menu',
    close: 'Close menu',
    theme: 'Switch between light and dark mode',
    themeShort: 'Light / dark',
    top: 'Back to top',
  },
  hero: {
    title: 'Bring your ideas to life.',
    lead: 'Gafira is design software to create posts, presentations, invitations and prints in minutes. Pick a template, make it yours and share it, right from your computer.',
    download: 'Download Gafira',
    downloadFor: 'Download for',
    features: 'See features',
    platforms: 'Windows · macOS · Linux',
    screenAlt: 'The Gafira editor with a pizzeria ad: the “PIZZA 2-FOR-1” headline glows with the Neon effect chosen in the Effects panel',
    slides: {
      label: 'Gafira screenshots',
      editor: 'Editor',
      mockups: 'Mockups',
      mockupsAlt:
        'Gafira with the flat label of a hand soap on the left and the same label on an amber bottle on the right',
      packs: 'Illustrations',
      packsAlt:
        'Gafira with illustration packs installed and a page full of them: bows, corners, a lantern, a cake, roses, balloons and a teddy bear',
      flowers: 'Flowers',
      flowersAlt:
        'Gafira with the Botanical Flowers pack open and a page full of flowers: roses in several colours, sunflowers, an anthurium, a fuchsia and a heliconia',
      model3d: '3D models',
      model3dAlt: 'Gafira rotating a 3D model, with the camera and rotation controls',
      pause: 'Pause the screenshots',
      play: 'Play the screenshots',
    },
    chips: { effect: 'Neon effect applied', colors: 'Design colours', exported: 'Exported to PDF' },
  },
  how: {
    title: 'From idea to design in three steps',
    steps: [
      {
        title: 'Pick',
        text: 'Start from a template for social media, presentations, prints, invitations, documents or the web, or from your own size.',
      },
      {
        title: 'Customise',
        text: 'Change texts, colours, photos and shapes. Drag, align and order layers until it looks the way you pictured it.',
      },
      {
        title: 'Share',
        text: 'Export to PNG, JPEG, WebP, AVIF, TIFF, SVG, PDF or PowerPoint, ready to post or print.',
      },
    ],
    motion: {
      label: 'Silent video: the AI workshop template is picked, changes theme, gets the Neon effect on its headline and a crown of gems, and is exported as a PDF.',
      play: 'Play video',
      pause: 'Pause video',
      jump: 'Show in the video',
    },
  },
  features: {
    title: 'Everything you need to design',
    lead: 'Effects, themes and brushes that turn a simple idea into a piece people remember. Everything you see here was made with Gafira.',
    highlights: [
      {
        title: 'One theme, a new character',
        text: 'Drag to compare. One click in Themes changes the colours and fonts of the whole design at once; photos stay as they are.',
        alt: '',
      },
      {
        title: 'Relief you can carve',
        text: 'Gem, glass, sphere or block: depth, textures and materials such as gold for shapes and images.',
        alt: 'A magenta star with the Brilliant gem relief, cut into facets like a ruby',
      },
      {
        title: 'Lettering that stands out',
        text: 'Neon, echo, outline, misaligned or curved text, with 56 font families to pair them with.',
        alt: 'The headline “Done is better than perfect” with the Misaligned effect in turquoise on coral',
      },
      {
        title: 'Brushes with character',
        text: 'Draw by hand with Indian ink, watercolour, chalk or neon, or lay a trail of gems in one stroke. Every stroke stays editable.',
        alt: 'Portrait of a smiling woman drawn over by hand: a yellow dry brush sun, a pink crown with gems, chalk rays, branches, stars and hearts',
      },
    ],
    compare: {
      before: 'Original',
      after: 'Jade Tide',
      label: 'Compare the original design with the Jade Tide theme',
      beforeAlt: '“Voices that create” magazine cover: a portrait in an arch over cream and terracotta, with a serif title',
      afterAlt: 'The same cover with the Jade Tide theme: deep teal background, jade band and a sans serif title',
    },
    more: {
      title: 'And also',
      groups: [
        {
          title: 'Effects and style',
          items: [
            { icon: 'sparkle', label: '14 light effects' },
            { icon: 'selection-background', label: '16 kinds of shadow' },
            { icon: 'circle-dashed', label: '13 outlines' },
            { icon: 'shapes', label: '265 shapes' },
            { icon: 'text-b', label: 'Style part of a text' },
            { icon: 'eyedropper', label: 'Eyedropper and gradients' },
          ],
        },
        {
          title: 'Images and resources',
          items: [
            { icon: 'magic-wand', label: 'Remove backgrounds with on-device AI' },
            { icon: 'images', label: 'Photos, icons and illustrations' },
            { icon: 'file-arrow-down', label: 'Import SVG and PDF' },
            { icon: 'chart-bar', label: 'Tables, charts and QR codes' },
            { icon: 'tree-structure', label: 'Diagrams and connectors' },
            { icon: 'smiley', label: 'Emojis and symbols' },
            { icon: 'function', label: 'Equations' },
            { icon: 'package', label: 'Resource packs' },
            { icon: 't-shirt', label: 'Photorealistic mockups' },
            { icon: 'dots-nine', label: 'Shapes filled with patterns' },
          ],
        },
        {
          title: 'To work fast',
          items: [
            { icon: 'layout', label: '75 templates' },
            { icon: 'arrows-out', label: 'Resize' },
            { icon: 'table', label: 'Bulk create from Excel' },
            { icon: 'palette', label: 'Brand kits' },
            { icon: 'tabs', label: 'Tabs' },
            { icon: 'stack', label: 'Layers, guides and magnet' },
            { icon: 'cursor-click', label: 'Copy style' },
            { icon: 'keyboard', label: 'Custom shortcuts' },
            { icon: 'text-t', label: 'Spell checker' },
            { icon: 'printer', label: 'Print' },
            { icon: 'export', label: 'PNG, SVG, PDF and PowerPoint' },
          ],
        },
      ],
    },
  },
  next: {
    badge: 'New in Gafira 2.6',
    title: 'Bring your designs to life',
    lead: 'Add a GIF or an animation like any other image and watch it move on the page and while you present.',
    points: [
      {
        icon: 'film-strip',
        title: 'Animated images',
        text: 'GIF, APNG, WebP, Lottie and SVG. Crop them, put them in a frame and change their speed. They have their own tab in Library.',
      },
      {
        icon: 'palette',
        title: 'Save to your brand with a right-click',
        text: 'What you make on the page joins the graphics, icons, photos or logos of your brand, ready for the next design.',
      },
      {
        icon: 'presentation',
        title: 'Present with transitions',
        text: 'Choose from eleven transitions and turn the page with a click at either side. What you draw while presenting comes out smooth.',
      },
      {
        icon: 'text-t',
        title: 'Text that follows a curve',
        text: 'Write along a path or around a shape, or turn your letters into shapes to give them your own style.',
      },
    ],
    also: 'Also in 2.6: export TIFF at 300 dpi for the print shop and choose the colour profile of your images. When you export, an animation becomes a still image.',
    cta: 'Download Gafira',
    sample: 'Fresh coffee',
    alts: {
      motion: 'A design with a cup of coffee and its steam rising',
      brand: 'The “Save to a brand” dialog of Gafira: the brand, where to save and the name',
    },
  },
  shapes: {
    badge: 'New in Gafira 2.5',
    title: 'Make your logo by joining simple shapes',
    lead: 'Four shapes become a cloud with one click. Join, subtract and cut shapes, lines and your own drawings, with no design background.',
    points: [
      {
        icon: 'unite',
        title: 'Join and subtract with a click',
        text: 'Select two or more shapes and choose Union, Difference, Intersection or Exclusion in the bar.',
      },
      {
        icon: 'eye',
        title: 'See the result first',
        text: 'Rest the pointer on an operation to see what it leaves. If you change your mind, one step undoes it.',
      },
      {
        icon: 'pencil-simple',
        title: 'With what you draw, too',
        text: 'The brush strokes, curves and lines of Drawing are joined and cut just as you see them.',
      },
      {
        icon: 'text-aa',
        title: 'Write without mistakes',
        text: 'The checker marks spelling and punctuation as you write. It runs on your computer, in English and Spanish, and you can download another 60 languages.',
      },
    ],
    also: 'Also in 2.5: long texts you paste settle into a paragraph, and you change the language of Gafira from the View menu.',
    cta: 'Download Gafira',
    alts: {
      cloud: 'A cloud made of four coloured shapes in Gafira, with the outline it will have once joined',
      menu: 'The vector operations menu of Gafira: Union, Difference, Intersection, Exclusion, Division and more, with their shortcuts',
    },
  },
  documents: {
    badge: 'New in Gafira 2.4',
    title: 'Emojis, symbols and formulas in your designs',
    lead: 'Make study guides, lessons and posts with well-written equations and full-colour emojis. Pick one, drop it on the page and you are done.',
    points: [
      {
        icon: 'function',
        title: 'Equations you change with a click',
        text: '121 formulas of mathematics, physics, chemistry, statistics and finance. Click a part and write “2x/3”: the fraction falls into place.',
      },
      {
        icon: 'smiley',
        title: 'Every emoji, in colour',
        text: '1,923 emojis with skin tones, crisp when large and when small. Find them by name.',
      },
      {
        icon: 'asterisk',
        title: 'Characters your keyboard lacks',
        text: 'Currencies, arrows, Greek letters, fractions and more: 885 symbols that go into your text, right at the cursor.',
      },
      {
        icon: 'keyboard',
        title: 'Shortcuts your way',
        text: 'Change any shortcut by pressing the new keys. Gafira tells you when they are already taken.',
      },
    ],
    also: 'Also in 2.4: see every page and its approximate size before you export, and small images look sharper.',
    cta: 'Download Gafira',
    alts: {
      equation: 'The equation editor of Gafira with the quadratic formula and one of its letters chosen to change it',
      emojis: 'The emoji list of Gafira: faces, people and animals in colour, with the search and the skin tones',
    },
  },
  popout: {
    badge: 'New in Gafira 2.3',
    title: 'Pictures that pop out of the frame',
    lead: 'Pick a picture with a transparent background and click once: it sits on a coloured shape with its top popping out. No duplicate photos, no erasing.',
    points: [
      {
        icon: 'star-four',
        title: 'Any shape you like',
        text: 'Sparkle, circle, heart, arch and more, previewed with your own picture. A shape you drew works too.',
      },
      {
        icon: 'selection',
        title: 'You decide what pops out',
        text: 'Choose a side and drag the guide as far as you want, or draw around the parts to show and to hide.',
      },
      {
        icon: 'palette',
        title: 'Photos in your brand colours',
        text: '“Recolor” brings any photo to a palette of one to eight colours in one click.',
      },
      {
        icon: 'magic-wand',
        title: 'Reflections, pixels and blends',
        text: 'Add a reflection, turn the photo into pixels or fade it into what is under it. The original never changes.',
      },
    ],
    also: 'Also in 2.3: export a page cut by its guides, ideal for carousels, and slant images, shapes and texts.',
    cta: 'Download Gafira',
    alts: [
      'Red hibiscus popping out of a blue sparkle',
      'Fox in a sweater peeking over a mint circle',
      'Two-scoop ice cream coming out of a rounded square',
      'Robin in a Christmas hat popping out of an arch',
      'Yellow orchid coming out of a violet hexagon',
      'Cupcake with a cherry popping out of a heart',
    ],
  },
  diagrams: {
    badge: 'New in Gafira 2.2',
    title: 'Diagrams ready to edit',
    lead: 'Explain a process, sort ideas or compare options without starting from scratch. Pick a diagram, change the text and move anything: the arrows follow their shapes.',
    points: [
      {
        icon: 'tree-structure',
        title: '46 diagrams in nine groups',
        text: 'Flowcharts, swimlanes, org charts, mind maps, SWOT, comparisons, funnels, timelines and gauges, in Elements › Diagrams.',
      },
      {
        icon: 'flow-arrow',
        title: 'Connectors that bend',
        text: 'Join two shapes by dragging from the edge of one. The line can be straight, curved or with elbows, and carry text.',
      },
      {
        icon: 'plus-circle',
        title: 'Add steps and the rest makes room',
        text: '“Add step” and “Add branch” open the space for you. Colours follow the page theme and every gauge has its value.',
      },
      {
        icon: 'package',
        title: 'Save and share your own',
        text: 'Turn a selection into a diagram and gather several in a .gafpack package.',
      },
    ],
    also: 'Also in 2.2: .gaf files keep only what your design uses and weigh less, and the labels of the mockups follow the curve of each container.',
    cta: 'Download Gafira',
    alts: [
      'Flowchart of a decision, with diamonds, arrows and yes and no answers',
      'Speed gauge with coloured pieces and its needle at 128 km/h',
      'Continuous improvement cycle: plan, do, check and act',
      'SWOT analysis with strengths, weaknesses, opportunities and threats',
      'Idea map about saving energy, with three branches',
      'Five-stage sales funnel, from visits to return',
    ],
  },
  infographics: {
    badge: 'New in Gafira 2.7',
    title: 'Infographics with your data',
    lead: 'Turn a spreadsheet into a story people understand at a glance. Combine figures, maps, charts and lists, and update the numbers without redoing the design.',
    points: [
      {
        icon: 'chart-line-up',
        title: 'Figures and mini charts',
        text: 'Result cards, progress bars, rings, gauges, pictograms and six mini charts to go with a number.',
      },
      {
        icon: 'map-trifold',
        title: '31 maps to colour with data',
        text: 'The world, seven regions and 23 countries by division. Type the name or the code of each place and Gafira colours it.',
      },
      {
        icon: 'list-numbers',
        title: 'Eight list blocks',
        text: 'Steps, tips, cards, tasks and reasons. Add or remove an item and the rest makes room.',
      },
      {
        icon: 'table',
        title: 'Linked to your sheet',
        text: 'Connect a chart to your Excel or CSV file. Next month, review the changes before you apply them.',
      },
    ],
    note: 'Includes twelve infographic templates. The figures in the pictures are examples.',
    cta: 'Download Gafira',
    alts: [
      'Infographic with a map of Colombia coloured by department according to homes with internet',
      'Infographic of a reading survey with a 72% ring, a pictogram and bars by genre',
      'Monthly report with four figure cards, a sales line and bars of where sales come from',
      'Six cards with an icon: ideas, goals, team, dates, dialogue and quality',
      'Four steps with big numbers: listen, design, test and improve',
      'Five numbered bands of colour with tips to save energy',
    ],
  },
  mockups: {
    badge: 'New in Gafira 2.1',
    title: 'Photorealistic mockups',
    lead: 'Put your design on bottles, jars, bags, T-shirts and boxes. Gafira curves it with the container, folds it with the fabric and gives it the light, shadows and highlights of the photo, without leaving the app.',
    points: [
      {
        icon: 'images-square',
        title: '28 mockups included',
        text: 'Apparel, home, containers and packaging in Elements › Mockups. Drag an image onto the print area and you are done.',
      },
      {
        icon: 'arrows-clockwise',
        title: '360° sleeves',
        text: 'The label wraps all the way round the bottle, and you turn it to choose which part shows.',
      },
      {
        icon: 'sliders-horizontal',
        title: 'Adjust the design',
        text: 'Move and scale it on the preview, align it, flip it, give it a background colour and apply the adjustments and effects of images.',
      },
      {
        icon: 'package',
        title: 'More with packs',
        text: 'Install mockup packs such as «Natural Containers», and turn a mockup into an image with «Rasterize mockup».',
      },
    ],
    cta: 'Download Gafira',
    alts: [
      'Honey jar with the Dorada label, composed in Gafira',
      'Bottle with a berry-coloured 360° sleeve',
      'White T-shirt with the Isla logo on the chest',
      'Black stand-up pouch with the Verde label',
      'White jar with the Isla logo',
      'Honey bottle with its label',
    ],
  },
  model3d: {
    title: '3D objects in your designs',
    lead: 'New in Gafira 0.3.0: import a 3D model (.glb or .obj) and place it like any image. Double-click it to rotate it, move it and choose the angle it is seen from, with controls made for people who have never used a 3D app.',
    points: [
      {
        icon: 'upload-simple',
        title: 'Import and drag',
        text: 'From “Import file…”, by dragging it onto the canvas or from Library, which keeps a preview of every model.',
      },
      {
        icon: 'arrows-clockwise',
        title: 'Rotate, move and scale',
        text: 'Coloured rings and arrows on the model itself, an orientation cube and quick views: front, sides, top and isometric.',
      },
      {
        icon: 'sun',
        title: 'Light and camera',
        text: 'Soft, studio or dramatic lighting, and a camera that orbits the model, zooms in and changes the perspective.',
      },
      {
        icon: 'download-simple',
        title: 'Export with transparency',
        text: 'It is saved inside the .gaf file and exported just as its camera sees it, on a transparent background.',
      },
    ],
    alt: 'The Gafira editor with a 3D tyrannosaur, the coloured rings to rotate it and the 3D object panel open',
    detailAlt: 'Canvas detail: the rings to rotate the model, the orientation cube and the Rotate, Move, Scale and Camera bar',
    cta: 'Download Gafira',
    zoom: 'Enlarge the canvas detail',
    close: 'Close',
  },
  showcase: {
    title: 'See Gafira in action',
    items: [
      {
        title: 'A clear, direct editor',
        text: 'Your design takes the centre. Pick an element and its options appear right where you need them: in the top bar, next to the selection and on the right.',
        points: ['Design colours always at hand', 'Font, size and alignment in the bar', 'Undo and redo at every step'],
        alt: 'The Gafira editor with a yellow and magenta sale post and the “-40%” text selected',
      },
      {
        title: 'Start from a template',
        text: 'Ready-made templates for social media, presentations, print and email, with photos and illustrations included. Filter by type or search by name.',
        points: ['Social media, presentations and prints', 'Photos and illustrations included', 'Everything can be changed'],
        alt: 'The Gafira template gallery with colourful Instagram posts: sale, live talk, recipe and more',
      },
      {
        title: 'Export in the right format',
        text: 'See the preview, pick format, pages, scale and quality, and keep your settings for next time.',
        points: ['PNG, JPG, WebP, AVIF, TIFF, PDF, SVG and PowerPoint', 'Transparent background', 'Exports in the background'],
        alt: 'The Gafira Export dialog with the format list open and a design preview',
      },
    ],
  },
  download: {
    title: 'Download Gafira',
    lead: 'Pick your system. Downloads come from the official release on GitHub.',
    version: 'Version',
    published: 'Released on',
    pinned: 'Last version checked. See the official list for a more recent one.',
    recommended: 'For your computer',
    windows: {
      name: 'Windows',
      installer: 'Installer',
      installerNote: '.exe · x86-64 · installs',
      zip: 'Portable version',
      zipNote: '.zip · x86-64 · no install',
      note: 'Windows 10 or 11, 64-bit. If Windows shows a warning, check that the file comes from this page and that its SHA-256 checksum matches before you decide.',
    },
    macos: {
      name: 'macOS',
      dmg: 'Disk image',
      dmgNote: '.dmg · Apple Silicon',
      note: 'macOS 12 or later, with an Apple chip. This version is not notarised by Apple yet, so macOS may warn you: check where the file comes from and its SHA-256 checksum.',
    },
    linux: {
      name: 'Linux',
      deb: '.deb package',
      debNote: '.deb · x86-64 · Ubuntu and Debian',
      appImage: 'AppImage',
      appImageNote: '.AppImage · x86-64 · no install',
      note: '64-bit Linux. The AppImage needs execute permission: chmod +x Gafira-*.AppImage',
    },
    checksums: 'SHA-256 checksums',
    notes: 'Release notes',
    all: 'All releases',
    support: {
      text: 'Gafira is free. If you would like to support its development,',
      done: 'Your download has started. Thanks for using Gafira! If you would like to support its development,',
      link: 'get a full illustration pack',
    },
  },
  packs: {
    title: 'Free illustration and icon packs',
    lead: 'Download clip art and icon packs with transparent backgrounds, install them in Gafira and use them in your designs.',
    free: 'Free',
    soon: 'Coming soon',
    count: '{n} illustrations',
    download: 'Download free',
    started: 'Download started',
    upcoming: 'Available very soon',
    items: [
      {
        name: 'Christmas clip art',
        text: 'Christmas characters, animals, sweets and objects for cards, invitations and posts.',
        alt: 'A red panda, a reindeer with lights, a baker bear, a snowy owl and Santa Claus',
      },
      {
        name: 'Christmas ornaments',
        text: 'Corners, frames, dividers, wreaths, bows and filigree to decorate your Christmas designs.',
        alt: 'Bells with a bow, a wreath with pine cones, a poinsettia corner, an oval frame and candles',
      },
      {
        name: 'Ornaments for every occasion',
        text: 'Weddings, graduations, birthdays and decorations for any celebration.',
        alt: 'A wedding cake, a graduation cap, a teddy bear with balloons, wedding rings and a sunflower corner',
      },
      {
        name: 'Plants, leaves & shrubs',
        text: 'Leaves, bamboo, shrubs, medicinal herbs and Christmas greenery in a realistic botanical style.',
        alt: 'A monstera leaf, a poinsettia, lavender, a coleus and a hibiscus',
      },
      {
        name: 'Botanical flowers',
        text: 'Roses, sunflowers, orchids, buds and tropical blooms in a realistic botanical style.',
        alt: 'A sunflower, a red rose, an orchid, a dahlia and a bird of paradise',
      },
      {
        name: 'Branches, bouquets & arrangements',
        text: 'Rose bouquets, flowering branches, vines, pampas grass and tropical arrangements in a realistic botanical style.',
        alt: 'A bouquet of colourful roses, a peony branch, blue hydrangeas, heliconias and a eucalyptus branch',
      },
      {
        name: 'Botanical fruits',
        text: 'Tropical and exotic fruits, citrus, berries, juicy halves and vegetables in a realistic botanical style.',
        alt: 'A mango with its cubed half, an open dragon fruit, a pineapple, strawberries and half a kiwi',
      },
      {
        name: 'World food',
        text: 'Dishes from around the world: Asian food, pizzas, roast chicken, breakfasts, seafood, desserts and vegetarian dishes in a warm, detailed style.',
        alt: 'Steamed dumplings, sushi, a roast chicken, pancakes with berries and donuts',
      },
      {
        name: 'Assorted stickers & resources',
        text: 'Teacher stickers, kawaii, coffee, sports, school supplies, story stickers, botanical leaves, labels, handmade papers and templates.',
        alt: 'A kawaii kitten holding a heart, a latte, a soccer ball, a «Te quiero» sticker and a monstera leaf',
      },
      {
        name: 'Cards & notes',
        text: 'Cute, kawaii and celebration cards, weddings, quinceañeras and graduations, story cards and pastel sticky notes.',
        alt: 'An orange card with a bear and a gift, a cloud-shaped note, a quinceañera card, a card with a fox playing guitar and a heart-shaped note',
      },
      {
        name: 'Papers & backgrounds',
        text: 'Vintage, Japanese and dried flower papers, geometric shapes, writing sheets, stone panels, menus and diplomas.',
        alt: 'A green leaf-shaped writing sheet, a lilac paper heart, a Japanese paper with waves, a sandstone panel and a vintage card with dried flowers',
      },
      {
        name: 'Medicinal plants',
        text: 'Medicinal and aromatic plants in a botanical style: chamomile, aloe vera, calendula, rosemary, lavender, ginger, eucalyptus and many more.',
        alt: 'A flowering chamomile sprig, a chili pepper plant with red fruits, an aloe vera, a calendula and an annatto branch with its pods',
      },
      {
        name: 'Device Frames',
        text: 'Phones, laptops, watches, handheld consoles and browser windows in vector SVG, with a photo frame in the screen. Requires Gafira 1.8.0 or later.',
        alt: 'A silver laptop with a mountain landscape on its screen, a phone with a photo of a chef, a watch with a photo of a smiling woman, a browser window with a photo of a man with glasses and a blue and red handheld console with a landscape',
        unit: '{n} devices',
      },
      {
        name: 'Kawaii Decorations — Doodles & Ornaments',
        text: 'Doodles, ornaments, arrows and strokes in chalk, white chalk, marker and pastel styles to decorate text, photos and posts.',
        alt: 'A lilac and mint umbrella, a yellow crown with a heart, a pink strawberry, coral exclamation marks and a mint telescope, all in coloured chalk',
      },
      {
        name: 'Kawaii Decorations — Characters',
        text: 'Kawaii animals, food and objects in felt, crayon, yarn, crochet and chalk styles.',
        alt: 'A felt red panda, a crochet penguin, a crayon cupcake with a strawberry, a chalk bunny inside a cup and a yarn seashell',
      },
      {
        name: 'Isometric Cloud Icons',
        text: 'Servers, databases, networks, security, queues, AI, buildings, zones and arrows in SVG for architecture diagrams. No brands, all at the same scale and with editable colours.',
        alt: 'A group of servers, a data center, stacked containers, a storage box and a laptop, all in isometric style',
        unit: '{n} icons',
      },
      {
        name: 'AWS Architecture Icons',
        text: 'The official icons of services, resources and groups in SVG. © Amazon Web Services, unmodified, under the CC BY-ND 2.0 licence. Gafira is not affiliated with AWS.',
        alt: 'The icons of AWS Lambda, Amazon S3, Amazon EC2, Amazon DynamoDB and Amazon CloudFront',
        unit: '{n} icons',
      },
    ],
    install: {
      title: 'How to use them',
      steps: [
        { title: 'Download', text: 'Save the .gafpack file on your computer.' },
        { title: 'Install', text: 'Open it with a double click or from Home → Install package in Gafira.' },
        { title: 'Design', text: 'Find them in Elements → Illustrations or Icons and drag them onto your page.' },
      ],
    },
    license:
      'You can use them in designs made with Gafira, including commercial ones. They may not be resold or redistributed as standalone illustrations. The AWS icons have their own licence, CC BY-ND 2.0: keep them unchanged and with their attribution if you share them.',
  },
  clip: {
    title: 'Save what you find online to Gafira',
    lead: 'Gafira Clip is the Gafira extension for Chrome, Edge and Brave. It saves images, SVG, PDF, 3D models and screen captures straight into Gafira\'s Library. Everything stays on your computer.',
    points: [
      {
        icon: 'images',
        title: 'Right click and done',
        text: 'Save an image at its largest size, or scan the page and save several at once.',
      },
      {
        icon: 'selection-plus',
        title: 'Screen captures',
        text: 'Capture the visible part of the page or an area you choose, with keyboard shortcuts too.',
      },
      {
        icon: 'shield-check',
        title: 'Nothing leaves your computer',
        text: 'No accounts, no analytics. The extension hands each file to Gafira on your computer and sends nothing to the internet.',
      },
    ],
    cta: 'Add to Chrome',
    store: 'Free on the Chrome Web Store',
    requires: 'Needs Gafira installed on your computer: the gafira-bridge helper comes with the app.',
    requiresLink: 'Download Gafira',
    newTab: '(opens in a new tab)',
    setup: {
      title: 'How to connect it',
      steps: [
        {
          title: 'Install Gafira and open it once',
          text: 'With Gafira 1.7 or later, on Windows and macOS that first start connects the extension.',
        },
        {
          title: 'Add Gafira Clip',
          text: 'From the Chrome Web Store. It works in Chrome, Edge and Brave.',
        },
        {
          title: 'Restart the browser',
          text: 'Close all its windows and open it again. Gafira does not need to be open to save.',
        },
      ],
      linuxTitle: 'On Linux, one more step',
      linuxText: 'Open a terminal in the folder where you saved Gafira and run this command once:',
      appimage: 'With the AppImage',
      deb: 'With the .deb package',
      copy: 'Copy',
      copied: 'Copied',
    },
    mock: {
      label: 'Example: right click an image and choose “Save image to Gafira”',
      menu: ['Save image to Gafira', 'Save link to Gafira', 'Capture visible screen', 'Capture selected area'],
      saved: 'Saved to Gafira',
      savedDetail: 'flowers.webp is in Biblioteca.',
    },
  },
  support: {
    title: 'Get the full collection and support Gafira',
    lead: 'Gafira is free. If you find it useful, buy an official illustration pack: you get every illustration in it, and we can keep building Gafira.',
    added: 'new',
    illustrations: 'illustrations',
    includes: 'including the 30 free ones',
    minimum: 'minimum',
    pwyw: 'Pay what you want',
    fixed: 'Both parts together',
    buy: 'Buy on Gumroad',
    soon: 'Coming soon',
    newTab: '(opens in a new tab)',
    gallery: {
      open: 'View larger',
      prev: 'Previous',
      next: 'Next',
      close: 'Close',
      of: 'of',
      zoomIn: 'Click to zoom in',
      zoomOut: 'Click to zoom out',
      slides: 'Illustrations in the pack',
    },
    items: [
      {
        name: 'Containers, mugs & bags mockups',
        text: '8 mugs, 5 tumblers and cups for sublimation, 4 soda cans, 6 food boxes, 5 paper bags, 9 more containers and 24 jars, bottles and pouches, with transparent backgrounds. Drop your design and it takes the curve, the light and the shadows of the product. Requires Gafira 2.1.0 or later.',
        alt: 'A soda can surrounded by mugs, shopping bags, a coffee cup, a chicken bucket, a tumbler and a beer bottle, all with printed designs',
        samples: ['A soda can fully covered with a fruit design', 'A mug with a turquoise inside and handle and a flower pattern', 'A glossy black mug with a gold moon', 'A chicken bucket with orange stripes', 'A kraft burger box', 'A white shopping bag with flowers', 'An amber dropper bottle with a face serum label', 'A bottle with a full shrink sleeve'],
        includes: 'different from the 28 already in Gafira',
        unit: 'mockups',
      },
      {
        name: 'Christmas clip art',
        text: 'Cute animals, characters, sweets and Christmas decorations in several styles.',
        alt: 'Santa Claus with a tree, a red panda, a reindeer with lights, a snowman and a snow globe',
        samples: ['Mrs. Claus with cookies', 'A little dragon with an ornament', 'A fox in a sweater', 'A robin in a hat', 'A rocking horse', 'A fireplace with stockings', 'A Christmas elf', 'A truck with a tree'],
      },
      {
        name: 'Christmas ornaments',
        text: 'Corners, frames, dividers, wreaths, bells and bows in six golden, festive styles.',
        alt: 'A wreath with pine cones and a bow, a poinsettia corner, bells, a frame and a lantern',
        samples: ['Corner with a snowy pine cone', 'Corner with a lantern', 'Wreath with bells', 'Snowy label with pines', 'Candy canes with a bow', 'Ornaments with a bow', 'Wreath with a golden ribbon', 'Frame with golden corners'],
      },
      {
        name: 'Ornaments for every occasion',
        text: 'Birthdays, weddings, graduations, 32 corners, 16 theme emblems, florals and more.',
        alt: 'A birthday cake, a teddy bear with balloons, a wedding cake, a graduation cap and wedding rings',
        samples: ['A cupcake', '«Feliz Cumpleaños» badge', 'A wedding arch', 'A book with a quill', 'A cup of coffee', 'Corner with a moon and a cloud', 'A couple in a heart', 'A golden 50 for an anniversary'],
      },
      {
        name: 'Plants, leaves & shrubs',
        text: 'Leaves, branches, bamboo, shrubs, medicinal herbs and Christmas greenery across 12 botanical sheets.',
        alt: 'A monstera leaf, a poinsettia, lavender, a coleus, a hibiscus and a maple leaf',
        samples: ['Black bamboo', 'An oak branch with acorns', 'A jade plant', 'A passion flower', 'A variegated schefflera', 'A white poinsettia', 'A red amaryllis', 'Calendulas'],
      },
      {
        name: 'Botanical flowers',
        text: 'Garden classics, more than 30 sunflowers, buds, orchids, Colombian flowers and colour sets across 21 botanical sheets.',
        alt: 'A red rose, a sunflower, a peony, an iridescent dahlia, an orchid, a bird of paradise and a camellia',
        samples: ['A lotus bud', 'A blue dahlia', 'A ranunculus', 'A hibiscus', 'A golden shower orchid', 'An iridescent iris', 'A flame lily', 'A two-tone sunflower'],
      },
      {
        name: 'Branches, bouquets & arrangements',
        text: 'Rose bouquets with ribbons, flowering branches, hanging vines, herbs, pampas grass and tropical arrangements across 30 botanical sheets.',
        alt: 'A bouquet of colourful roses with a ribbon, a bouquet of red roses, jade green roses, orchids, torch ginger and peonies',
        samples: ['Red ginger', 'A passion flower branch', 'A cascade of roses', 'Flowering sage', 'Beige pampas grass', 'White lilies', 'Lime green roses', 'A bouquet of burgundy and lilac roses'],
      },
      {
        name: 'Botanical fruits · Part 1',
        includes: 'including 15 of the 30 free ones',
        text: 'Tropical and exotic fruits: 10 mangoes, peach palm fruits, Amazonian, Asian and African fruits, custard apples, coconuts and tropical still lifes.',
        alt: 'A mango with its cubed half, a dragon fruit, a pineapple, a mangosteen, a rambutan, a watermelon and a Buddha\'s hand',
        samples: ['A mangosteen', 'A cacao pod', 'A durian', 'Half a peach palm fruit', 'A passion fruit', 'An open rambutan', 'A baobab fruit', 'A still life of mangoes and bananas'],
      },
      {
        name: 'Botanical fruits · Part 2',
        includes: 'including 15 of the 30 free ones',
        text: 'Orchard fruits, citrus, berries, leafy fruit branches, juicy halves, grapes and vegetables such as tomatoes, peppers and eggplants.',
        alt: 'A red apple, cherries, strawberries, oranges on a branch, half a kiwi, a lemon and a red pepper',
        samples: ['An apple branch', 'Kumquats on a branch', 'Red currants', 'Half a pomegranate', 'A purple passion fruit branch', 'Black grapes', 'Tomatoes on the vine', 'A citrus still life'],
      },
      {
        name: 'Botanical fruits · Complete collection',
        text: 'Both parts in one purchase: tropical and exotic fruits, orchard fruits, citrus, berries and vegetables, for less than buying them separately.',
        alt: 'A mango with its cubed half, strawberries, a pineapple, half a kiwi, a dragon fruit, oranges and cherries',
        samples: ['A mangosteen', 'An apple branch', 'A cacao pod', 'Kumquats on a branch', 'A baobab fruit', 'Black grapes', 'A still life of mangoes and bananas', 'A citrus still life'],
      },
      {
        name: 'World food · Part 1',
        includes: 'including 16 of the 30 free ones',
        text: 'Classic dishes from around the world, Asian, American and fast food, balanced meals and breakfasts, and seafood.',
        alt: 'A burger with fries, sushi, a lobster, a paella, donuts, dumplings, avocado toast, a crab and nachos',
        samples: ['A paella', 'A bowl of ramen', 'A burger with fries', 'A brisket plate', 'A baked lobster', 'A bibimbap', 'An ice cream cone', 'A chili crab'],
      },
      {
        name: 'World food · Part 2',
        includes: 'including 14 of the 30 free ones',
        text: 'Breakfasts, pizzas, roast chicken, Caribbean seafood, North American, European and vegetarian dishes, and Colombian lechona.',
        alt: 'A margherita pizza, a roast chicken, a burger, pancakes, a shrimp cocktail, a pizza slice, fries, a paella and a veggie burger',
        samples: ['A margherita pizza', 'A heart-shaped pizza', 'Waffles with fruit', 'A shrimp cocktail', 'A whole lechona', 'A burger', 'A tiramisu', 'Falafel with hummus'],
      },
      {
        name: 'World food · Complete collection',
        text: 'Both parts in one purchase: dishes from around the world, breakfasts, pizzas, roast chicken, seafood and desserts, for less than buying them separately.',
        alt: 'A margherita pizza, a burger with fries, sushi, a lobster, a roast chicken, pancakes, donuts, a shrimp cocktail and a paella',
        samples: ['A paella', 'A margherita pizza', 'A bowl of ramen', 'A whole lechona', 'A baked lobster', 'A tiramisu', 'A burger with fries', 'Waffles with fruit'],
      },
      {
        name: 'Cards & notes',
        text: 'Cards with cute animals, celebration, greeting and occasion cards, weddings, quinceañeras and graduations, story cards, message papers and 32 pastel sticky notes.',
        alt: 'A card with a bunny and a cake, a cloud-shaped note, a quinceañera card, a note with a fox, a card with penguins, a card with ducklings in the rain, a note with a penguin, a card with a bear and a balloon, and a wedding card',
        samples: ['A card with a bunny and a cake', 'A quinceañera card', 'A sticky note with a fox', 'A card with penguins', 'A card with ducklings in the rain', 'A greeting card with a bear and a balloon', 'A wedding card', 'A sticky note with a panda'],
      },
      {
        name: 'Papers & backgrounds',
        text: 'Vintage and antique ornamental papers, dried flower papers and cards, Japanese papers, editorial backgrounds, geometric shapes, botanical writing sheets, stone panels, menus and diplomas.',
        alt: 'A vintage paper with dried flowers, a heart-shaped writing sheet, a pink stone, a Japanese paper with sakura, a lilac paper heart, a dried flower card, a diploma with a blue border, a scroll and a menu with tomatoes',
        samples: ['A vintage paper with dried flowers', 'A heart-shaped writing sheet', 'A pink stone panel', 'A Japanese paper with sakura flowers', 'A diploma with a blue border', 'A scroll', 'A menu with tomatoes', 'A marble panel'],
      },
      {
        name: 'Device Frames',
        text: '26 phones, 24 browser windows, 16 laptops, an all-in-one desktop, 6 watches and 8 handheld consoles, generic and unbranded, in vector SVG with a photo frame in the screen. Requires Gafira 1.8.0 or later.',
        alt: 'Phones, browser windows, a laptop, watches and handheld consoles with landscapes on their screens',
        samples: ['A thin laptop with a mountain landscape', 'A green phone with a photo of a woman', 'A dark browser window with a photo of a woman', 'A round gold watch with a photo of a woman', 'An orange retro console with a landscape', 'An all-in-one desktop with a photo of a man', 'A lavender foldable phone held sideways with a landscape', 'A gaming laptop with purple lights and a photo of a man with glasses'],
        includes: 'including the 12 free ones',
        unit: 'devices',
      },
      {
        name: 'Kawaii Decorations — Doodles & Ornaments',
        text: 'Pastel and coloured chalk ornaments, pink and coral doodles, white chalk, fine line and marker doodles, arrows and strokes for layouts and photographic chalk strokes.',
        alt: 'A hot air balloon, cherries, a coral heart, a starfish, a coral flower, a pink bow, a heart-shaped padlock, a dotted arrow and a pink spiral',
        samples: ['A coloured chalk hot air balloon', 'Pastel cherries', 'A coral flower', 'A pink bow', 'A heart-shaped padlock', 'A coral marker heart', 'A pink chalk spiral', 'A lilac dotted arrow'],
      },
      {
        name: 'Kawaii Decorations — Characters',
        text: 'Kawaii animals, food and objects in felt, cotton and wool, crayon, crayon and chalk, yarn, crochet and chalk styles.',
        alt: 'A crochet axolotl, a watermelon, a capybara, a felt bunny, a fox, a yarn rainbow, a frog, a panda with bamboo and a goldfish',
        samples: ['A crochet axolotl', 'A felt bunny with a bow', 'A crayon fox', 'A yarn rainbow', 'A chalk frog', 'A crochet watermelon', 'A crayon capybara with a leaf', 'A crochet panda with bamboo'],
      },
    ],
    points: ['Personal and commercial use', 'Transparent backgrounds, ready for Gafira', 'Checkout through Gumroad'],
    note: 'Every purchase funds new features, fixes and more packs for everyone.',
  },
  cta: {
    title: 'Start creating',
    text: 'Download Gafira and turn your next idea into a design ready to share.',
    button: 'Download Gafira',
  },
  footer: {
    tagline: 'Bring your ideas to life.',
    product: 'Product',
    releases: 'Releases on GitHub',
    rights: 'All rights reserved.',
    language: 'Language',
    legal: 'Legal',
    privacy: 'Privacy policy',
    terms: 'Terms and conditions',
    cookies: 'Cookie preferences',
  },
  consent: {
    title: 'Analytics cookies',
    text: 'If you accept, we use Google Analytics (Google LLC, United States) to learn how many visits and downloads Gafira gets and from where: it sets cookies and sends usage data from this browser to Google. If you reject, nothing from Google loads. You can change your choice at any time in «Cookie preferences», at the foot of the page.',
    policy: 'Privacy policy',
    accept: 'Accept',
    reject: 'Reject',
  },
  notFound: {
    title: 'We could not find this page',
    text: 'The link may have changed. Go back home to carry on.',
    home: 'Go home',
  },
};

export const copy: Record<Locale, Copy> = { es, en };

/** The path of the home page in `locale`. */
export function homePath(locale: Locale): string {
  return locale === 'es' ? '/' : '/en/';
}

/** The legal pages in each language. */
export const legalPaths = {
  privacy: { es: '/privacidad/', en: '/en/privacy/' },
  terms: { es: '/terminos/', en: '/en/terms/' },
} as const satisfies Record<string, Record<Locale, string>>;

/** "24 de noviembre de 2026" / "November 24, 2026". */
export function longDate(iso: string, locale: Locale): string {
  return new Intl.DateTimeFormat(locale === 'es' ? 'es' : 'en-US', {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
    timeZone: 'UTC',
  }).format(new Date(iso));
}
