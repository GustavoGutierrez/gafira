// What the published Gafira has been tested to do. The questions and the lists
// of formats read this, never the version number: a new version changes the
// site only once its files have been tested (spec 176, S176-05).
export type Lang = 'es' | 'en';
export type ExportFormat = 'png' | 'jpeg' | 'webp' | 'avif' | 'tiff' | 'svg' | 'pdf' | 'pptx' | 'mp4';

export interface Tested {
  /** The version these were tested with. */
  version: string;
  testedExports: ExportFormat[];
}

export const tested: Tested = {
  version: '2.7.0',
  testedExports: ['png', 'jpeg', 'webp', 'avif', 'tiff', 'svg', 'pdf', 'pptx'],
};

/** Whether what `version` brought may be shown: only once it has been tested. */
export function brought(r: Tested, version: string): boolean {
  const [a, b] = [r.version, version].map((v) => v.split('.').map(Number)) as [number[], number[]];
  const at = a.findIndex((n, i) => n !== b[i]);
  return at < 0 || a[at]! > b[at]!;
}

const names: Record<ExportFormat, string> = {
  png: 'PNG',
  jpeg: 'JPEG',
  webp: 'WebP',
  avif: 'AVIF',
  tiff: 'TIFF',
  svg: 'SVG',
  pdf: 'PDF',
  pptx: 'PowerPoint',
  mp4: 'MP4',
};

/** "PNG, SVG y PDF" / "PNG, SVG and PDF". */
export function formatList(r: Tested, lang: Lang): string {
  return new Intl.ListFormat(lang, { type: 'conjunction' }).format(r.testedExports.map((f) => names[f]));
}

/** What the site may say about movement. */
export function motionCopy(r: Tested, lang: Lang): string {
  const mp4 = r.testedExports.includes('mp4');
  if (lang === 'es') return mp4 ? 'Exporta en MP4' : 'Reproduce animaciones al presentar';
  return mp4 ? 'Export as MP4' : 'Play animations while presenting';
}

/** The answer to «¿Las animaciones se mantienen al exportar?». */
export function motionAnswer(r: Tested, lang: Lang): string {
  const mp4 = r.testedExports.includes('mp4');
  if (lang === 'es') {
    return mp4
      ? `En ${r.version} se reproducen en el editor y al presentar, y se conservan al exportar en MP4. Los demás formatos guardan una imagen fija.`
      : `En ${r.version} se reproducen en el editor y al presentar. La exportación guarda una imagen fija.`;
  }
  return mp4
    ? `In ${r.version} they play in the editor and while presenting, and they are kept when you export as MP4. The other formats save a still image.`
    : `In ${r.version} they play in the editor and while presenting. Exporting saves a still image.`;
}
