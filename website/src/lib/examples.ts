// The images and files of the examples (spec 176). The size of each file is
// read when the site is built, so a missing one stops the build.
import type { ImageMetadata } from 'astro';
import { statSync } from 'node:fs';
import { join } from 'node:path';
import { caseFiles, type CaseId } from '../i18n/work';
import type { Locale } from '../i18n/ui';

const images = import.meta.glob<{ default: ImageMetadata }>('../assets/work/*.png', { eager: true });
const image = (name: string): ImageMetadata => {
  const found = images[`../assets/work/${name}.png`];
  if (!found) throw new Error(`Missing image: ${name}`);
  return found.default;
};

/** The finished view first, then the other one. */
export function caseImages(id: CaseId, locale: Locale): [ImageMetadata, ImageMetadata] {
  const stem = caseFiles[id][locale].project.replace(/\.(es|en)\.gaf$/, '');
  const [first, second] = id === 'lesson' ? [1, 2] : [2, 1];
  return [image(`${stem}-${first}.${locale}`), image(`${stem}-${second}.${locale}`)];
}

export interface ExampleFile {
  url: string;
  size: string;
}

export function exampleFile(name: string, locale: Locale): ExampleFile {
  const bytes = statSync(join(process.cwd(), 'public/ejemplos', name)).size;
  const [value, unit] = bytes >= 1_000_000 ? [bytes / 1_000_000, 'MB'] : [Math.ceil(bytes / 1000), 'kB'];
  const text = new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(value);
  return { url: `/ejemplos/${name}`, size: `${text} ${unit}` };
}
