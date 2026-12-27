// The screenshots of Gafira in each language (the app's own UI; the editor
// capture from version 0.2.0, the 3D screens from 0.3.0).
import type { ImageMetadata } from 'astro';
import editorEs from '../assets/screens/editor-es.webp';
import editorEn from '../assets/screens/editor-en.webp';
import packsEs from '../assets/screens/packs-es.webp';
import packsEn from '../assets/screens/packs-en.webp';
import model3dEs from '../assets/screens/model3d-es.webp';
import model3dEn from '../assets/screens/model3d-en.webp';
// Hero slides added later; the flowers capture exists only in Spanish and is shared.
import flowersEs from '../assets/screens/flowers-es.webp';
import model3dDragonEs from '../assets/screens/model3d-dragon-es.webp';
// The canvas close-up of the 3D editor, one capture for both languages.
import model3dDetail from '../assets/screens/model3d-detail.webp';
// The «See Gafira in action» rows, captured from version 1.4.0.
import showcaseEditorEs from '../assets/screens/showcase-editor-es.webp';
import showcaseTemplatesEs from '../assets/screens/showcase-templates-es.webp';
import showcaseExportEs from '../assets/screens/showcase-export-es.webp';
import showcaseEditorEn from '../assets/screens/showcase-editor-en.webp';
import showcaseTemplatesEn from '../assets/screens/showcase-templates-en.webp';
import showcaseExportEn from '../assets/screens/showcase-export-en.webp';
// The features bento: real work made in Gafira 1.4.0 (spec of the section in
// Features.astro). Each language has its own captures, since they hold text.
import themeBeforeEs from '../assets/features/theme-before-es.webp';
import themeAfterEs from '../assets/features/theme-after-es.webp';
import gemEs from '../assets/features/gem-es.webp';
import textEs from '../assets/features/text-es.webp';
import brush from '../assets/features/brush.webp';
import themeBeforeEn from '../assets/features/theme-before-en.webp';
import themeAfterEn from '../assets/features/theme-after-en.webp';
import gemEn from '../assets/features/gem-en.webp';
import textEn from '../assets/features/text-en.webp';
// A flat label and the same label on a bottle, from version 2.6.0.
import labelEs from '../assets/screens/label-es.png';
import labelEn from '../assets/screens/label-en.png';
import type { Locale } from '../i18n/ui';

export interface Screens {
  editor: ImageMetadata;
  /** A label and its mockup in the same project. */
  label: ImageMetadata;
  /** The editor with the three illustration packs installed. */
  packs: ImageMetadata;
  /** The editor with a 3D model being rotated (version 0.3.0). */
  model3d: ImageMetadata;
  /** The editor with the Botanical Flowers pack on the page. */
  flowers: ImageMetadata;
  /** The 3D screen shown in the hero carousel. */
  model3dHero: ImageMetadata;
  /** A close-up of the canvas with the 3D gizmos and tool bar. */
  model3dDetail: ImageMetadata;
  /** The showcase rows, in the order of `copy.showcase.items`. */
  showcase: ImageMetadata[];
}

export const screens: Record<Locale, Screens> = {
  es: {
    editor: editorEs,
    label: labelEs,
    packs: packsEs,
    model3d: model3dEs,
    model3dDetail,
    flowers: flowersEs,
    model3dHero: model3dDragonEs,
    showcase: [showcaseEditorEs, showcaseTemplatesEs, showcaseExportEs],
  },
  en: {
    editor: editorEn,
    label: labelEn,
    packs: packsEn,
    model3d: model3dEn,
    model3dDetail,
    flowers: flowersEs,
    model3dHero: model3dEn,
    showcase: [showcaseEditorEn, showcaseTemplatesEn, showcaseExportEn],
  },
};

export interface FeatureArt {
  /** A design before a theme is applied, and the same design after. */
  themeBefore: ImageMetadata;
  themeAfter: ImageMetadata;
  /** A shape with the shiny gem relief. */
  gem: ImageMetadata;
  /** A headline with a text effect. */
  text: ImageMetadata;
  /** A photo drawn over with the brushes; the same in both languages. */
  brush: ImageMetadata;
}

export const featureArt: Record<Locale, FeatureArt> = {
  es: { themeBefore: themeBeforeEs, themeAfter: themeAfterEs, gem: gemEs, text: textEs, brush },
  en: { themeBefore: themeBeforeEn, themeAfter: themeAfterEn, gem: gemEn, text: textEn, brush },
};
