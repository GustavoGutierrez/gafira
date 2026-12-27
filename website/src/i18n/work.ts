// The texts of what people make with Gafira (spec 176): the three examples and
// their pages, the way of working, the groups of features, the questions and
// the resources. Like `ui.ts`, both languages share one shape.
import type { Locale } from './ui';

export type CaseId = 'label' | 'lesson' | 'batch';
export const cases: CaseId[] = ['label', 'lesson', 'batch'];

/** The page of each example, and the other pages, in each language. */
export const casePaths: Record<CaseId, Record<Locale, string>> = {
  label: { es: '/mockups-de-envases/', en: '/en/container-mockups/' },
  lesson: { es: '/diagramas-educativos/', en: '/en/educational-diagrams/' },
  batch: { es: '/diplomas-desde-excel/', en: '/en/certificates-from-excel/' },
};
export const pagePaths = {
  news: { es: '/novedades/', en: '/en/whats-new/' },
  resources: { es: '/recursos/', en: '/en/resources/' },
  learn: { es: '/aprender/', en: '/en/learn/' },
} as const satisfies Record<string, Record<Locale, string>>;

/** The files of each example, under `public/ejemplos/`. */
export const caseFiles: Record<CaseId, Record<Locale, { project: string; table?: string }>> = {
  label: { es: { project: 'etiqueta-envase.es.gaf' }, en: { project: 'label-bottle.en.gaf' } },
  lesson: { es: { project: 'ciclo-del-agua.es.gaf' }, en: { project: 'water-cycle.en.gaf' } },
  batch: {
    es: { project: 'diplomas-excel.es.gaf', table: 'participantes.es.xlsx' },
    en: { project: 'certificates-excel.en.gaf', table: 'participants.en.xlsx' },
  },
};
/** The fonts of each example, all of them inside Gafira. */
export const caseFonts: Record<CaseId, string> = {
  label: 'Manrope, Inter',
  lesson: 'Manrope, Inter, DM Sans',
  batch: 'Montserrat, Kaushan Script, Mr Dafoe',
};
/** The version every example was opened with, on a clean profile. */
export const caseVersion = '2.6.0';

interface Case {
  /** The kind of work, on the card. */
  name: string;
  /** What it promises, on the card and as the title of its page. */
  title: string;
  /** The title of the page for search engines. */
  seo: string;
  description: string;
  lead: string;
  steps: { title: string; text: string }[];
  limits: string[];
  reuse: string;
  alts: [string, string];
  captions: [string, string];
}

interface Work {
  latest: { title: string; lead: string; open: string; all: string };
  extras: { title: string; lead: string; packs: string; clip: string; support: string };
  hero: { other: string };
  nav: {
    features: string;
    examples: string;
    resources: string;
    learn: string;
    news: string;
    packs: string;
    clip: string;
    support: string;
  };
  create: { title: string; lead: string; open: string; file: string };
  local: { title: string; text: string; points: { icon: string; title: string; text: string }[]; site: string };
  faq: { title: string; items: { q: string; a: string }[] };
  page: {
    steps: string;
    limits: string;
    file: string;
    table: string;
    version: string;
    size: string;
    fonts: string;
    fontsIn: string;
    reuse: string;
    needs: string;
    get: string;
    more: string;
    home: string;
  };
  pages: Record<'news' | 'resources' | 'learn', { title: string; description: string; lead: string }>;
  learnMore: string;
  cases: Record<CaseId, Case>;
}

const es: Work = {
  latest: {
    title: 'Lo nuevo en Gafira',
    lead: 'Lo que han traído las últimas versiones. Entra en cada una para ver cómo funciona.',
    open: 'Ver cómo funciona',
    all: 'Ver todas las novedades',
  },
  extras: {
    title: 'Más para tus diseños',
    lead: 'Ilustraciones listas para usar y una extensión para guardar lo que encuentras.',
    packs: 'Ver los paquetes gratis',
    clip: 'Conocer la extensión',
    support: 'Ver la colección completa',
  },
  hero: { other: 'Descargar para otro sistema' },
  nav: {
    features: 'Funciones',
    examples: 'Ejemplos',
    resources: 'Recursos',
    learn: 'Aprender',
    news: 'Novedades',
    packs: 'Paquetes de ilustraciones',
    clip: 'Extensión Gafira Clip',
    support: 'Colección completa',
  },
  create: {
    title: '¿Qué quieres crear?',
    lead: 'Abre un proyecto terminado, cambia lo que necesites y expórtalo.',
    open: 'Ver el ejemplo',
    file: 'Descargar .gaf',
  },
  local: {
    title: 'Tus proyectos se quedan contigo',
    text: 'Gafira guarda cada proyecto en un archivo .gaf en tu equipo. Puedes copiarlo, moverlo o abrirlo sin conexión.',
    points: [
      {
        icon: 'clock-counter-clockwise',
        title: 'Versiones y recuperación',
        text: 'El .gaf conserva el diseño, sus imágenes y sus versiones. Si algo se cierra, recuperas tu trabajo.',
      },
      {
        icon: 'shield-check',
        title: 'IA en tu equipo',
        text: 'Quitar el fondo y mejorar la resolución funcionan sin subir tus imágenes. El modelo básico de cada una viene incluido.',
      },
      {
        icon: 'download-simple',
        title: 'Lo que se descarga una vez',
        text: 'Borrar objetos de una foto, los modelos más precisos y los diccionarios de otros idiomas necesitan una descarga inicial. Después funcionan sin conexión.',
      },
      {
        icon: 'globe-simple',
        title: 'Cuándo usa internet',
        text: 'Al buscar fotos o iconos, al descargar modelos o diccionarios y al comprobar si hay una versión nueva, algo que puedes desactivar.',
      },
    ],
    site: 'Este sitio web es aparte: usa analítica solo si la aceptas, y nunca ve tus proyectos.',
  },
  faq: {
    title: 'Preguntas frecuentes',
    items: [
      { q: '¿Dónde queda mi trabajo?', a: 'El archivo .gaf conserva el diseño, sus imágenes y sus versiones en tu equipo.' },
      {
        q: '¿Qué puedo enviar a otra persona?',
        a: 'Comparte un PDF para lectura, una imagen para publicar o un archivo de PowerPoint para presentar. Conserva el .gaf para editar el original.',
      },
      { q: '¿En qué formatos exporta?', a: 'En {formats}.' },
      { q: '¿Las animaciones se mantienen al exportar?', a: '{motion}' },
      {
        q: '¿Qué incluye la descarga y cuánto cuesta?',
        a: 'La aplicación completa, gratis y sin cuenta. Es software libre con licencia GPL-3.0 o posterior, e incluye plantillas, fuentes, formas y mockups. Los paquetes de ilustraciones van aparte: hay gratuitos y de pago, cada uno con su propia licencia.',
      },
    ],
  },
  page: {
    steps: 'Hazlo en tres pasos',
    limits: 'Ten en cuenta',
    file: 'Descargar el proyecto',
    table: 'Descargar la tabla de ejemplo',
    version: 'Versión mínima',
    size: 'Tamaño',
    fonts: 'Fuentes',
    fontsIn: 'incluidas en Gafira',
    reuse: 'Uso',
    needs: 'Para abrirlo necesitas Gafira. No hace falta instalar nada más.',
    get: 'Descargar Gafira',
    more: 'Otros ejemplos',
    home: 'Inicio',
  },
  pages: {
    news: {
      title: 'Novedades de Gafira',
      description: 'Qué trae cada versión de Gafira: animaciones, formas, ecuaciones, diagramas, mockups y modelos 3D.',
      lead: 'Lo más reciente primero.',
    },
    resources: {
      title: 'Recursos para Gafira',
      description: 'Paquetes de ilustraciones gratis y completos para Gafira, y la extensión Gafira Clip para guardar imágenes desde el navegador.',
      lead: 'Ilustraciones para tus diseños y una extensión para guardar lo que encuentres en el navegador.',
    },
    learn: {
      title: 'Aprende a usar Gafira',
      description: 'Guías breves de Gafira con proyectos editables: etiquetas en envases, diagramas para clase y diplomas desde Excel.',
      lead: 'Tres guías breves, cada una con un proyecto que puedes abrir y cambiar.',
    },
  },
  learnMore: 'Guías con proyecto incluido',
  cases: {
    label: {
      name: 'Personalizar productos',
      title: 'Mira cómo queda tu etiqueta antes de imprimirla.',
      seo: 'Mockups de envases: prueba tu etiqueta antes de imprimirla',
      description: 'Diseña una etiqueta en Gafira, ponla en la foto de un envase y guarda la vista en PNG. Incluye un proyecto editable.',
      lead: 'Diseña la etiqueta plana, ponla en un envase y guarda una imagen para enseñarla o aprobarla.',
      steps: [
        { title: 'Cambia el logo y el color', text: 'En la página 2 está la etiqueta plana, de 82,6 × 80 mm. Edítala y expórtala en PNG.' },
        { title: 'Ajústala al envase', text: 'En la página 1, selecciona el frasco, pulsa «Reemplazar diseño…» y elige tu PNG. Usa «Ajustar» o «Aumentar» para encajarla.' },
        { title: 'Guarda la vista', text: 'Exporta la página 1 en PNG para enseñarla y la página 2 en PDF para imprimirla.' },
      ],
      limits: [
        'La vista del envase es una simulación: no sustituye una prueba de imprenta ni confirma el color final.',
        'La etiqueta del envase es una imagen. Si cambias la etiqueta plana, vuelve a ponerla con «Reemplazar diseño…».',
        'Comprueba las medidas de tu envase real antes de imprimir.',
      ],
      reuse: 'Puedes adaptarlo y publicar lo que hagas con él. BRUMA es una marca ficticia.',
      alts: [
        'Etiqueta plana de un jabón de manos de lavanda y la misma etiqueta puesta en un frasco ámbar',
        'La etiqueta plana, lista para imprimir',
      ],
      captions: ['La simulación en el envase', 'La etiqueta plana'],
    },
    lesson: {
      name: 'Preparar una clase',
      title: 'Explica un proceso paso a paso.',
      seo: 'Diagramas educativos: explica un proceso paso a paso',
      description: 'Crea un diagrama para clase en Gafira, añade pasos sin rehacer las líneas y expórtalo en PDF. Incluye el ciclo del agua editable.',
      lead: 'Parte del ciclo del agua, añade los pasos de tu clase y expórtalo en PDF para proyectarlo o imprimirlo.',
      steps: [
        { title: 'Añade un paso', text: 'Selecciona «Precipitación» y pulsa «Añadir paso» en Propiedades. Las demás formas hacen sitio.' },
        { title: 'Revisa los conectores', text: 'Escribe el nombre del paso y mueve la forma: las líneas la siguen y no hay que dibujarlas de nuevo.' },
        { title: 'Exporta en PDF', text: 'Pulsa Exportar y elige PDF. La hoja es un A4 horizontal.' },
      ],
      limits: [
        'Con muchos pasos, el diagrama puede salirse de la hoja: selecciónalo y redúcelo, o usa una página más grande.',
        'El PDF es para leer e imprimir. Para seguir editando, conserva el .gaf.',
      ],
      reuse: 'Puedes adaptarlo, imprimirlo y repartirlo en tus clases.',
      alts: [
        'Diagrama del ciclo del agua con cuatro pasos: evaporación, condensación, precipitación y acumulación',
        'El mismo diagrama con un paso nuevo entre precipitación y acumulación',
      ],
      captions: ['El proyecto al abrirlo', 'Con un paso más'],
    },
    batch: {
      name: 'Crear en serie',
      title: 'Personaliza los diplomas de todo un curso desde Excel.',
      seo: 'Diplomas desde Excel: uno por cada fila de tu tabla',
      description: 'Conecta una tabla de Excel a un diploma en Gafira y exporta uno por persona. Incluye el proyecto y la tabla de ejemplo.',
      lead: 'Un diseño y una tabla con nombres: Gafira crea un diploma por cada fila.',
      steps: [
        { title: 'Carga los nombres', text: 'Abre «Crear en lote» y sube tu archivo de Excel. El ejemplo ya trae seis nombres ficticios y el curso.' },
        { title: 'Revisa el nombre más largo', text: 'En «Revisar», busca el nombre más largo y comprueba que cabe antes de exportar.' },
        { title: 'Exporta todos', text: 'Pulsa «Exportar en lote…», elige el formato y la carpeta. Cada archivo lleva el nombre de la persona.' },
      ],
      limits: [
        'La tabla se guarda dentro del .gaf. Si lo compartes, también compartes esos datos.',
        'Los nombres de las columnas deben coincidir con los campos del diseño: nombre, curso y fecha.',
        'Un nombre mucho más largo que los del ejemplo puede necesitar un texto más pequeño.',
      ],
      reuse: 'Puedes adaptarlo para tus cursos. Los nombres, las firmas y el curso son ficticios.',
      alts: [
        'Certificado de asistencia con el nombre más largo de la tabla de ejemplo',
        'El mismo certificado con los campos nombre, curso y fecha sin rellenar',
      ],
      captions: ['Uno de los diplomas', 'El diseño con sus campos'],
    },
  },
};

const en: Work = {
  latest: {
    title: 'New in Gafira',
    lead: 'What the latest versions brought. Open each one to see how it works.',
    open: 'See how it works',
    all: 'See everything new',
  },
  extras: {
    title: 'More for your designs',
    lead: 'Illustrations ready to use and an extension to save what you find.',
    packs: 'See the free packs',
    clip: 'Discover the extension',
    support: 'See the full collection',
  },
  hero: { other: 'Download for another system' },
  nav: {
    features: 'Features',
    examples: 'Examples',
    resources: 'Resources',
    learn: 'Learn',
    news: 'What’s new',
    packs: 'Illustration packs',
    clip: 'Gafira Clip extension',
    support: 'Full collection',
  },
  create: {
    title: 'What do you want to create?',
    lead: 'Open a finished project, change what you need and export it.',
    open: 'See the example',
    file: 'Download .gaf',
  },
  local: {
    title: 'Your projects stay with you',
    text: 'Gafira saves each project as a .gaf file on your computer. You can copy it, move it or open it offline.',
    points: [
      {
        icon: 'clock-counter-clockwise',
        title: 'Versions and recovery',
        text: 'The .gaf keeps the design, its images and its versions. If something closes, you get your work back.',
      },
      {
        icon: 'shield-check',
        title: 'AI on your computer',
        text: 'Removing a background and upscaling work without uploading your images. The basic model of each one is included.',
      },
      {
        icon: 'download-simple',
        title: 'What is downloaded once',
        text: 'Erasing objects from a photo, the more precise models and the dictionaries of other languages need an initial download. After that they work offline.',
      },
      {
        icon: 'globe-simple',
        title: 'When it uses the internet',
        text: 'To search for photos or icons, to download models or dictionaries and to check for a new version, which you can turn off.',
      },
    ],
    site: 'This website is separate: it uses analytics only if you accept them, and it never sees your projects.',
  },
  faq: {
    title: 'Frequently asked questions',
    items: [
      { q: 'Where is my work kept?', a: 'The .gaf file keeps the design, its images and its versions on your computer.' },
      {
        q: 'What can I send to someone else?',
        a: 'Share a PDF to read, an image to publish or a PowerPoint file to present. Keep the .gaf to edit the original.',
      },
      { q: 'Which formats does it export?', a: '{formats}.' },
      { q: 'Are animations kept when exporting?', a: '{motion}' },
      {
        q: 'What does the download include and how much does it cost?',
        a: 'The complete app, free and without an account. It is free software under the GPL-3.0 licence or later, and it includes templates, fonts, shapes and mockups. Illustration packs are separate: some are free and some are paid, each with its own licence.',
      },
    ],
  },
  page: {
    steps: 'Do it in three steps',
    limits: 'Keep in mind',
    file: 'Download the project',
    table: 'Download the sample table',
    version: 'Minimum version',
    size: 'Size',
    fonts: 'Fonts',
    fontsIn: 'included in Gafira',
    reuse: 'Use',
    needs: 'You need Gafira to open it. There is nothing else to install.',
    get: 'Download Gafira',
    more: 'Other examples',
    home: 'Home',
  },
  pages: {
    news: {
      title: 'What’s new in Gafira',
      description: 'What each version of Gafira brings: animations, shapes, equations, diagrams, mockups and 3D models.',
      lead: 'The most recent first.',
    },
    resources: {
      title: 'Resources for Gafira',
      description: 'Free and full illustration packs for Gafira, and the Gafira Clip extension to save images from the browser.',
      lead: 'Illustrations for your designs and an extension to save what you find in the browser.',
    },
    learn: {
      title: 'Learn to use Gafira',
      description: 'Short Gafira guides with editable projects: labels on containers, diagrams for class and certificates from Excel.',
      lead: 'Three short guides, each with a project you can open and change.',
    },
  },
  learnMore: 'Guides with a project included',
  cases: {
    label: {
      name: 'Customise products',
      title: 'See how your label looks before you print it.',
      seo: 'Container mockups: try your label before you print it',
      description: 'Design a label in Gafira, place it on the photo of a container and save the view as PNG. Includes an editable project.',
      lead: 'Design the flat label, place it on a container and save an image to show it or get it approved.',
      steps: [
        { title: 'Change the logo and the colour', text: 'Page 2 holds the flat label, 82.6 × 80 mm. Edit it and export it as PNG.' },
        { title: 'Fit it to the container', text: 'On page 1, select the bottle, press “Replace design…” and choose your PNG. Use “Fit” or “Enlarge” to adjust it.' },
        { title: 'Save the view', text: 'Export page 1 as PNG to show it and page 2 as PDF to print it.' },
      ],
      limits: [
        'The view of the container is a simulation: it does not replace a print proof or confirm the final colour.',
        'The label on the container is an image. If you change the flat label, place it again with “Replace design…”.',
        'Check the measurements of your real container before printing.',
      ],
      reuse: 'You can adapt it and publish what you make with it. BRUMA is a made-up brand.',
      alts: [
        'Flat label of a lavender hand soap and the same label on an amber bottle',
        'The flat label, ready to print',
      ],
      captions: ['The simulation on the container', 'The flat label'],
    },
    lesson: {
      name: 'Prepare a class',
      title: 'Explain a process step by step.',
      seo: 'Educational diagrams: explain a process step by step',
      description: 'Create a diagram for class in Gafira, add steps without redrawing the lines and export it as PDF. Includes an editable water cycle.',
      lead: 'Start from the water cycle, add the steps of your class and export it as PDF to project or print it.',
      steps: [
        { title: 'Add a step', text: 'Select “Precipitation” and press “Add step” in Properties. The other shapes make room.' },
        { title: 'Check the connectors', text: 'Type the name of the step and move the shape: the lines follow it and there is nothing to draw again.' },
        { title: 'Export as PDF', text: 'Press Export and choose PDF. The sheet is a landscape A4.' },
      ],
      limits: [
        'With many steps the diagram may leave the sheet: select it and make it smaller, or use a larger page.',
        'The PDF is to read and print. To keep editing, keep the .gaf.',
      ],
      reuse: 'You can adapt it, print it and hand it out in your classes.',
      alts: [
        'Water cycle diagram with four steps: evaporation, condensation, precipitation and collection',
        'The same diagram with a new step between precipitation and collection',
      ],
      captions: ['The project as it opens', 'With one more step'],
    },
    batch: {
      name: 'Create in batches',
      title: 'Personalise the certificates of a whole course from Excel.',
      seo: 'Certificates from Excel: one for each row of your table',
      description: 'Connect an Excel table to a certificate in Gafira and export one per person. Includes the project and the sample table.',
      lead: 'One design and a table of names: Gafira creates a certificate for each row.',
      steps: [
        { title: 'Load the names', text: 'Open “Bulk create” and upload your Excel file. The example already has six made-up names and the course.' },
        { title: 'Check the longest name', text: 'In “Review”, find the longest name and make sure it fits before exporting.' },
        { title: 'Export them all', text: 'Press “Bulk export…”, choose the format and the folder. Each file carries the name of the person.' },
      ],
      limits: [
        'The table is saved inside the .gaf. If you share it, you share that data too.',
        'The names of the columns must match the fields of the design: name, course and date.',
        'A name much longer than those of the example may need smaller text.',
      ],
      reuse: 'You can adapt it for your courses. The names, the signatures and the course are made up.',
      alts: [
        'Certificate of attendance with the longest name of the sample table',
        'The same certificate with the fields name, course and date unfilled',
      ],
      captions: ['One of the certificates', 'The design with its fields'],
    },
  },
};

export const work: Record<Locale, Work> = { es, en };
