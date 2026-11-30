// Every text of the landing page in Spanish and English (D-08). Both
// languages share the `Copy` shape, so a missing text fails `astro check`.
// Voice: short sentences, clear verbs, only functions Gafira has (brand
// manual §voice).

export type Locale = 'es' | 'en';

export const locales: Locale[] = ['es', 'en'];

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
    skip: string;
    language: string;
    menu: string;
    theme: string;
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
      packs: string;
      packsAlt: string;
      flowers: string;
      flowersAlt: string;
      model3d: string;
      model3dAlt: string;
      pause: string;
      play: string;
    };
    chips: { background: string; colors: string; exported: string };
  };
  how: {
    title: string;
    steps: { title: string; text: string }[];
    motion: { alt: string; title: string; subtitle: string; cta: string };
  };
  features: { title: string; lead: string; items: Feature[] };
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
  local: { title: string; text: string; points: Feature[] };
  download: {
    title: string;
    lead: string;
    version: string;
    published: string;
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
    items: { name: string; text: string; alt: string }[];
    install: { title: string; steps: { title: string; text: string }[] };
    license: string;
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
    /** `includes` replaces the shared line for a pack that holds only part of the free version. */
    items: { name: string; text: string; alt: string; samples: string[]; includes?: string }[];
    points: string[];
    note: string;
  };
  cta: { title: string; text: string; button: string };
  footer: { tagline: string; product: string; releases: string; rights: string; language: string };
  notFound: { title: string; text: string; home: string };
}

const es: Copy = {
  meta: {
    title: 'Gafira: programa de diseño gráfico para Windows, Mac y Linux',
    description:
      'Programa de diseño gráfico para todas las personas y creadores de contenido: elige una plantilla, personalízala y compártela. Windows, macOS y Linux.',
    ogAlt: 'Gafira, haz visibles tus ideas: programa de diseño gráfico para Windows, macOS y Linux, junto al editor con una plantilla abierta',
  },
  nav: {
    features: 'Funciones',
    how: 'Cómo funciona',
    download: 'Descargar',
    packs: 'Paquetes gratis',
    support: 'Apóyanos',
    skip: 'Saltar al contenido',
    language: 'Idioma',
    menu: 'Menú',
    theme: 'Cambiar entre modo claro y oscuro',
    top: 'Volver arriba',
  },
  hero: {
    title: 'Haz visibles tus ideas.',
    lead: 'Gafira es un programa de diseño para crear publicaciones, presentaciones, invitaciones e impresos en minutos. Elige una plantilla, personalízala y compártela, desde tu equipo.',
    download: 'Descargar Gafira',
    downloadFor: 'Descargar para',
    features: 'Ver funciones',
    platforms: 'Windows · macOS · Linux',
    screenAlt: 'El editor de Gafira: una publicación de cafetería abierta, con el panel Elementos y los colores del diseño',
    slides: {
      label: 'Capturas de Gafira',
      editor: 'Editor',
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
    chips: { background: 'Fondo quitado', colors: 'Colores del diseño', exported: 'Exportado en PDF' },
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
        text: 'Exporta en PNG, JPEG, WebP, AVIF, SVG, PDF o PowerPoint, listo para publicar o imprimir.',
      },
    ],
    motion: {
      alt: 'Animación: un diseño se arma con tres paneles, cambia de color, recibe sus textos y se exporta.',
      title: 'Gran apertura',
      subtitle: 'Este sábado',
      cta: 'Ven',
    },
  },
  features: {
    title: 'Todo lo que necesitas para diseñar',
    lead: 'Herramientas claras para crear sin complicarte, desde una publicación hasta una presentación completa.',
    items: [
      {
        icon: 'layout',
        title: 'Plantillas y tamaños',
        text: '75 plantillas para Instagram, presentaciones, carteles, invitaciones, documentos y correo. Busca por tipo de diseño o crea uno con tu tamaño.',
      },
      {
        icon: 'shapes',
        title: 'Formas, líneas y comillas',
        text: '265 formas: polígonos, estrellas, flechas, diagramas, globos de diálogo, nubes, comillas, pinceladas grunge, salpicaduras y rasgaduras. Líneas que se conectan a las formas.',
      },
      {
        icon: 'text-aa',
        title: 'Texto con estilo',
        text: '56 familias tipográficas incluidas, también de firma y góticas para diplomas; 43 combinaciones de fuentes artísticas, texto curvo y efectos de texto.',
      },
      {
        icon: 'tabs',
        title: 'Varios proyectos en pestañas',
        text: 'Abre varios diseños a la vez, cada uno en su pestaña con su nombre. Reordénalas, ciérralas o cambia de una a otra con Ctrl+Tab.',
      },
      {
        icon: 'arrows-out',
        title: 'Redimensionar el diseño',
        text: 'Pasa todo el diseño a otro tamaño del catálogo o a medida, con su contenido ajustado, en el mismo diseño o en una copia.',
      },
      {
        icon: 'sparkle',
        title: 'Efectos de luz',
        text: 'Catorce luces personalizables: destellos, bokeh, luz de luna, foco, aurora boreal, estela de cometa, fuga de luz y anillo luminoso.',
      },
      {
        icon: 'drop-half',
        title: 'Efectos para todo',
        text: 'Relieve, textura y materiales como oro o papel acuarela, y un efecto artístico de lápiz, acuarela o tinta, para formas, textos e imágenes desde un mismo panel.',
      },
      {
        icon: 'selection-background',
        title: 'Sombras',
        text: 'Dieciséis tipos de sombra, de la difusa a la de perspectiva, el eco o la distorsión, y nueve estilos listos como Radioactivo, Retro o Aura.',
      },
      {
        icon: 'circle-dashed',
        title: 'Contornos',
        text: 'Trece contornos que siguen la forma real, también la de una foto sin fondo: doble, punteado, ondulado, pegatina, con estrellas y más, en vector.',
      },
      {
        icon: 'printer',
        title: 'Imprimir',
        text: 'Imprime todas o algunas páginas en tu impresora con copias, papel, orientación, escala y doble cara; sale el mismo PDF vectorial de la exportación.',
      },
      {
        icon: 'columns',
        title: 'Guías y márgenes',
        text: 'Columnas y filas de guías en un clic, márgenes de página visibles y un imán que se pega a ellos y te dice la posición en la regla.',
      },
      {
        icon: 'text-t',
        title: 'Corrector ortográfico',
        text: 'Al escribir, las palabras mal escritas se subrayan en rojo; un clic derecho te ofrece la forma correcta. En español o inglés, según el idioma de Gafira.',
      },
      {
        icon: 'bounding-box',
        title: 'Varios elementos a la vez',
        text: 'Selecciona varios y agranda o encoge el conjunto desde sus esquinas sin agrupar. Al arrastrar, un clic derecho deja una copia donde sueltas.',
      },
      {
        icon: 'text-b',
        title: 'Estilo en parte del texto',
        text: 'Elige unas palabras y cámbiales el color, el degradado, la fuente, el tamaño, la negrita o la cursiva sin tocar el resto de la caja.',
      },
      {
        icon: 'eyedropper',
        title: 'Color en cada detalle',
        text: 'Gotero con lupa, colores sólidos y degradados, los colores de tu diseño y paletas predeterminadas.',
      },
      {
        icon: 'magic-wand',
        title: 'Fotos e imágenes',
        text: 'Ajustes, filtros, sombras y recortes con formas. Quita el fondo, mejora la resolución o borra objetos con modelos que funcionan en tu equipo.',
      },
      {
        icon: 'images',
        title: 'Fotos, iconos e ilustraciones',
        text: 'Busca fotos e ilustraciones libres desde el panel Elementos e importa tus imágenes, SVG o PDF con arrastrar y soltar.',
      },
      {
        icon: 'chart-bar',
        title: 'Tablas, gráficos y QR',
        text: 'Tablas editables (importa Excel o CSV), gráficos con su editor de datos y códigos QR con colores y logotipo.',
      },
      {
        icon: 'table',
        title: 'Crear en lote',
        text: 'Conecta un Excel o CSV a tu diseño y genera un diseño por fila: certificados, tarjetas o invitaciones en PDF, imágenes o un .gaf editable.',
      },
      {
        icon: 'palette',
        title: 'Kits de marca',
        text: 'Guarda logotipos, colores, estilos de texto y fuentes en un kit y aplícalos a cualquier diseño. Compártelo en un archivo .gafkit.',
      },
      {
        icon: 'paint-brush',
        title: 'Dibujo a mano',
        text: '16 pinceles con estilo propio y trazos vectoriales que puedes mover y editar como cualquier elemento.',
      },
      {
        icon: 'stack',
        title: 'Capas y precisión',
        text: 'Capas que se arrastran, bloquean y ocultan; guías, imán, reglas, alinear y distribuir.',
      },
      {
        icon: 'cursor-click',
        title: 'Clic derecho y copiar estilo',
        text: 'Un menú con las acciones comunes en cada elemento, y un pincel para copiar el estilo, los efectos o las propiedades de uno y pegarlos en otro.',
      },
      {
        icon: 'export',
        title: 'Exporta como necesites',
        text: 'PNG, JPEG, WebP y AVIF; SVG; PDF vectorial con CMYK y contraseña; PowerPoint editable.',
      },
      {
        icon: 'package',
        title: 'Paquetes de recursos',
        text: 'Instala paquetes .gafpack con ilustraciones, iconos, formas, marcos y plantillas, y desinstálalos cuando quieras.',
      },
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
        text: 'Lo que necesitas está a la vista: los elementos a la izquierda, tu diseño al centro y sus propiedades a la derecha.',
        points: ['Colores del diseño y gotero', 'Formas con un clic o arrastrando', 'Deshacer y rehacer en cada paso'],
        alt: 'El editor de Gafira con el panel Elementos abierto y las propiedades de una forma',
      },
      {
        title: 'Empieza por una plantilla',
        text: 'Inicio reúne tus diseños recientes y plantillas por tipo, con un buscador para encontrar la que necesitas.',
        points: ['Redes sociales, presentaciones e impresos', 'Tamaño propio cuando lo necesites', 'Todo se puede cambiar'],
        alt: 'La pantalla Inicio de Gafira con tipos de diseño y plantillas de Instagram',
      },
      {
        title: 'Exporta en el formato justo',
        text: 'Ve la vista previa, elige formato, páginas, escala y calidad, y recuerda tu configuración para la próxima vez.',
        points: ['Imagen, SVG, PDF y PowerPoint', 'Fondo transparente', 'Exporta en segundo plano'],
        alt: 'El diálogo Exportar de Gafira con la vista previa del diseño',
      },
    ],
  },
  local: {
    title: 'Funciona en tu equipo',
    text: 'Gafira es una aplicación de escritorio. Tus proyectos se guardan en archivos .gaf en tu equipo, y las herramientas de imagen con IA funcionan en local.',
    points: [
      {
        icon: 'hard-drives',
        title: 'Archivos tuyos',
        text: 'Un archivo .gaf guarda el diseño, sus imágenes y sus versiones.',
      },
      {
        icon: 'shield-check',
        title: 'IA en tu equipo',
        text: 'Quitar el fondo o mejorar la resolución no sube tus imágenes a ningún servidor.',
      },
      {
        icon: 'clock-counter-clockwise',
        title: 'Versiones y recuperación',
        text: 'Guarda versiones dentro del proyecto y recupera tu trabajo si algo se cierra.',
      },
    ],
  },
  download: {
    title: 'Descarga Gafira',
    lead: 'Elige tu sistema. Las descargas vienen de la publicación oficial en GitHub.',
    version: 'Versión',
    published: 'Publicada el',
    recommended: 'Para tu equipo',
    windows: {
      name: 'Windows',
      installer: 'Instalador',
      installerNote: '.exe · 64 bits',
      zip: 'Versión portable',
      zipNote: '.zip · sin instalar',
      note: 'Si Windows muestra un aviso de SmartScreen, elige «Más información» y luego «Ejecutar de todas formas».',
    },
    macos: {
      name: 'macOS',
      dmg: 'Imagen de disco',
      dmgNote: '.dmg · Apple Silicon',
      note: 'Aún no está notarizada: la primera vez, abre Gafira con clic derecho y elige «Abrir».',
    },
    linux: {
      name: 'Linux',
      deb: 'Paquete .deb',
      debNote: 'Ubuntu, Debian y derivadas',
      appImage: 'AppImage',
      appImageNote: 'Cualquier distribución x86-64',
      note: 'El AppImage necesita permiso de ejecución: chmod +x Gafira-*.AppImage',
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
    title: 'Paquetes de ilustraciones gratis',
    lead: 'Descarga paquetes de clip art con fondo transparente, instálalos en Gafira y úsalos en tus diseños.',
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
        name: 'Decoraciones kawaii — Garabatos y adornos',
        text: 'Garabatos, adornos, flechas y trazos en estilo tiza, tiza blanca, marcador y pastel para decorar textos, fotos y publicaciones.',
        alt: 'Un paraguas lila y menta, una corona amarilla con un corazón, una fresa rosa, unos signos de exclamación coral y un telescopio menta, todos en tiza de colores',
      },
      {
        name: 'Decoraciones kawaii — Personajes',
        text: 'Animales, comidas y objetos kawaii en fieltro, crayola, hilos de lana, tejido a crochet y tiza.',
        alt: 'Un panda rojo de fieltro, un pingüino tejido a crochet, un cupcake con una fresa en crayola, un conejito dentro de una taza en tiza y una concha de hilo de lana',
      },
    ],
    install: {
      title: 'Cómo usarlos',
      steps: [
        { title: 'Descarga', text: 'Guarda el archivo .gafpack en tu equipo.' },
        { title: 'Instala', text: 'Ábrelo con doble clic o desde Inicio → Instalar paquete en Gafira.' },
        { title: 'Diseña', text: 'Encuéntralas en Elementos → Ilustraciones y arrástralas a tu página.' },
      ],
    },
    license:
      'Puedes usarlas en diseños hechos con Gafira, también comerciales. No se pueden revender ni redistribuir como ilustraciones sueltas.',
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
  },
  notFound: {
    title: 'No encontramos esta página',
    text: 'Puede que el enlace haya cambiado. Vuelve al inicio para seguir.',
    home: 'Ir al inicio',
  },
};

const en: Copy = {
  meta: {
    title: 'Gafira: graphic design software for Windows, macOS and Linux',
    description:
      'Graphic design software for everyone and for content creators: pick a template, make it yours and share it. For Windows, macOS and Linux.',
    ogAlt: 'Gafira, bring your ideas to life: graphic design software for Windows, macOS and Linux, next to the editor with a template open',
  },
  nav: {
    features: 'Features',
    how: 'How it works',
    download: 'Download',
    packs: 'Free packs',
    support: 'Support us',
    skip: 'Skip to content',
    language: 'Language',
    menu: 'Menu',
    theme: 'Switch between light and dark mode',
    top: 'Back to top',
  },
  hero: {
    title: 'Bring your ideas to life.',
    lead: 'Gafira is design software to create posts, presentations, invitations and prints in minutes. Pick a template, make it yours and share it, right from your computer.',
    download: 'Download Gafira',
    downloadFor: 'Download for',
    features: 'See features',
    platforms: 'Windows · macOS · Linux',
    screenAlt: 'The Gafira editor: a coffee shop post open, with the Elements panel and the design colours',
    slides: {
      label: 'Gafira screenshots',
      editor: 'Editor',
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
    chips: { background: 'Background removed', colors: 'Design colours', exported: 'Exported to PDF' },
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
        text: 'Export to PNG, JPEG, WebP, AVIF, SVG, PDF or PowerPoint, ready to post or print.',
      },
    ],
    motion: {
      alt: 'Animation: a design comes together from three panels, changes colour, gets its texts and is exported.',
      title: 'Grand opening',
      subtitle: 'This Saturday',
      cta: 'Join us',
    },
  },
  features: {
    title: 'Everything you need to design',
    lead: 'Clear tools to create without the hassle, from a single post to a whole presentation.',
    items: [
      {
        icon: 'layout',
        title: 'Templates and sizes',
        text: '75 templates for Instagram, presentations, posters, invitations, documents and email. Search by design type or create one at your own size.',
      },
      {
        icon: 'shapes',
        title: 'Shapes, lines and quotes',
        text: '265 shapes: polygons, stars, arrows, diagrams, speech bubbles, clouds, quote marks, grunge brush strokes, splatters and claw marks. Lines that connect to shapes.',
      },
      {
        icon: 'text-aa',
        title: 'Text with style',
        text: '56 bundled font families, signature and blackletter ones for diplomas included; 43 artistic font pairings, curved text and text effects.',
      },
      {
        icon: 'tabs',
        title: 'Several projects in tabs',
        text: 'Open several designs at once, each in its own tab with its name. Reorder them, close them or switch with Ctrl+Tab.',
      },
      {
        icon: 'arrows-out',
        title: 'Resize the design',
        text: 'Take the whole design to another catalogue or custom size with its content fitted, in place or in a copy.',
      },
      {
        icon: 'sparkle',
        title: 'Light effects',
        text: 'Fourteen customisable lights: flares, bokeh, moonlight, spotlight, northern lights, comet trail, light leak and a ring of light.',
      },
      {
        icon: 'drop-half',
        title: 'Effects for everything',
        text: 'Relief, texture and materials such as gold or watercolour paper, and an artistic look in pencil, watercolour or ink, for shapes, texts and images from one panel.',
      },
      {
        icon: 'selection-background',
        title: 'Shadows',
        text: 'Sixteen kinds of shadow, from soft to perspective, echo or split, and nine ready styles such as Radioactive, Retro or Aura.',
      },
      {
        icon: 'circle-dashed',
        title: 'Outlines',
        text: 'Thirteen outlines that follow the real shape, also of a photo without its background: double, dotted, wavy, sticker, with stars and more, as vectors.',
      },
      {
        icon: 'printer',
        title: 'Print',
        text: 'Print all or some pages on your printer with copies, paper, orientation, scale and two-sided; out comes the same vector PDF as the export.',
      },
      {
        icon: 'columns',
        title: 'Guides and margins',
        text: 'Columns and rows of guides in one click, visible page margins and a magnet that snaps to them and shows the position on the ruler.',
      },
      {
        icon: 'text-t',
        title: 'Spell checking',
        text: 'As you write, misspelled words get a red underline; a right click offers the right spelling. In Spanish or English, after the language of Gafira.',
      },
      {
        icon: 'bounding-box',
        title: 'Several elements at once',
        text: 'Select several and grow or shrink the whole set from its corners without grouping. While dragging, a right click drops a copy where you release.',
      },
      {
        icon: 'text-b',
        title: 'Style part of a text',
        text: 'Pick some words and change their colour, gradient, font, size, bold or italic without touching the rest of the box.',
      },
      {
        icon: 'eyedropper',
        title: 'Colour in every detail',
        text: 'An eyedropper with a loupe, solid colours and gradients, your design colours and preset palettes.',
      },
      {
        icon: 'magic-wand',
        title: 'Photos and images',
        text: 'Adjustments, filters, shadows and crops with shapes. Remove the background, upscale or erase objects with models that run on your computer.',
      },
      {
        icon: 'images',
        title: 'Photos, icons and illustrations',
        text: 'Find free photos and illustrations from the Elements panel, and bring in your images, SVG or PDF by drag and drop.',
      },
      {
        icon: 'chart-bar',
        title: 'Tables, charts and QR',
        text: 'Editable tables (import Excel or CSV), charts with their data editor, and QR codes with colours and a logo.',
      },
      {
        icon: 'table',
        title: 'Bulk create',
        text: 'Connect an Excel or CSV file to your design and make one design per row: certificates, cards or invitations as PDF, images or an editable .gaf.',
      },
      {
        icon: 'palette',
        title: 'Brand kits',
        text: 'Keep logos, colours, text styles and fonts in a kit and apply them to any design. Share it as a .gafkit file.',
      },
      {
        icon: 'paint-brush',
        title: 'Freehand drawing',
        text: '16 brushes with their own style and vector strokes you can move and edit like any element.',
      },
      {
        icon: 'stack',
        title: 'Layers and precision',
        text: 'Layers you drag, lock and hide; guides, snapping, rulers, align and distribute.',
      },
      {
        icon: 'cursor-click',
        title: 'Right-click and copy style',
        text: 'A menu with the usual actions on every element, and a painter to copy the style, effects or properties of one and paste them on another.',
      },
      {
        icon: 'export',
        title: 'Export the way you need',
        text: 'PNG, JPEG, WebP and AVIF; SVG; vector PDF with CMYK and a password; editable PowerPoint.',
      },
      {
        icon: 'package',
        title: 'Asset packages',
        text: 'Install .gafpack packages with illustrations, icons, shapes, frames and templates, and uninstall them whenever you like.',
      },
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
        text: 'What you need is in sight: elements on the left, your design in the middle and its properties on the right.',
        points: ['Design colours and an eyedropper', 'Shapes with a click or a drag', 'Undo and redo at every step'],
        alt: 'The Gafira editor with the Elements panel open and the properties of a shape',
      },
      {
        title: 'Start from a template',
        text: 'Home gathers your recent designs and templates by type, with a search to find the one you need.',
        points: ['Social media, presentations and prints', 'Your own size when you need it', 'Everything can be changed'],
        alt: 'The Gafira Home screen with design types and Instagram templates',
      },
      {
        title: 'Export in the right format',
        text: 'See the preview, pick format, pages, scale and quality, and keep your settings for next time.',
        points: ['Image, SVG, PDF and PowerPoint', 'Transparent background', 'Exports in the background'],
        alt: 'The Gafira Export dialog with the design preview',
      },
    ],
  },
  local: {
    title: 'It runs on your computer',
    text: 'Gafira is a desktop app. Your projects are saved as .gaf files on your computer, and the AI image tools run locally.',
    points: [
      {
        icon: 'hard-drives',
        title: 'Your files',
        text: 'A .gaf file keeps the design, its images and its versions.',
      },
      {
        icon: 'shield-check',
        title: 'AI on your computer',
        text: 'Removing a background or upscaling does not upload your images to any server.',
      },
      {
        icon: 'clock-counter-clockwise',
        title: 'Versions and recovery',
        text: 'Save versions inside the project and get your work back if something closes.',
      },
    ],
  },
  download: {
    title: 'Download Gafira',
    lead: 'Pick your system. Downloads come from the official release on GitHub.',
    version: 'Version',
    published: 'Released on',
    recommended: 'For your computer',
    windows: {
      name: 'Windows',
      installer: 'Installer',
      installerNote: '.exe · 64-bit',
      zip: 'Portable version',
      zipNote: '.zip · no install',
      note: 'If Windows shows a SmartScreen warning, choose “More info” and then “Run anyway”.',
    },
    macos: {
      name: 'macOS',
      dmg: 'Disk image',
      dmgNote: '.dmg · Apple Silicon',
      note: 'It is not notarised yet: the first time, right-click Gafira and choose “Open”.',
    },
    linux: {
      name: 'Linux',
      deb: '.deb package',
      debNote: 'Ubuntu, Debian and derivatives',
      appImage: 'AppImage',
      appImageNote: 'Any x86-64 distribution',
      note: 'The AppImage needs execute permission: chmod +x Gafira-*.AppImage',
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
    title: 'Free illustration packs',
    lead: 'Download clip art packs with transparent backgrounds, install them in Gafira and use them in your designs.',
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
        name: 'Kawaii Decorations — Doodles & Ornaments',
        text: 'Doodles, ornaments, arrows and strokes in chalk, white chalk, marker and pastel styles to decorate text, photos and posts.',
        alt: 'A lilac and mint umbrella, a yellow crown with a heart, a pink strawberry, coral exclamation marks and a mint telescope, all in coloured chalk',
      },
      {
        name: 'Kawaii Decorations — Characters',
        text: 'Kawaii animals, food and objects in felt, crayon, yarn, crochet and chalk styles.',
        alt: 'A felt red panda, a crochet penguin, a crayon cupcake with a strawberry, a chalk bunny inside a cup and a yarn seashell',
      },
    ],
    install: {
      title: 'How to use them',
      steps: [
        { title: 'Download', text: 'Save the .gafpack file on your computer.' },
        { title: 'Install', text: 'Open it with a double click or from Home → Install package in Gafira.' },
        { title: 'Design', text: 'Find them in Elements → Illustrations and drag them onto your page.' },
      ],
    },
    license:
      'You can use them in designs made with Gafira, including commercial ones. They may not be resold or redistributed as standalone illustrations.',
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

/** "24 de noviembre de 2026" / "November 24, 2026". */
export function longDate(iso: string, locale: Locale): string {
  return new Intl.DateTimeFormat(locale === 'es' ? 'es' : 'en-US', {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
    timeZone: 'UTC',
  }).format(new Date(iso));
}
