// Checks the built site (dist/) and stops the build on a broken promise: an
// internal link, anchor or file that does not exist, a pending text, a page
// without its title, or two languages that do not point at each other.
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

const dist = process.argv[2] ?? 'dist';
const site = 'https://gafira.com';
const problems = [];
const files = readdirSync(dist, { recursive: true }).filter((f) => f.endsWith('.html'));
const pages = new Map(files.map((f) => ['/' + f.replaceAll('\\', '/').replace(/index\.html$/, ''), readFileSync(join(dist, f), 'utf8')]));
const ids = new Map([...pages].map(([path, html]) => [path, new Set([...html.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]))]));
const all = (html, re) => [...html.matchAll(re)].map((m) => m[1].replaceAll('&amp;', '&').replaceAll('&#38;', '&'));

for (const [path, html] of pages) {
  const bad = (what) => problems.push(`${path}: ${what}`);
  const text = html.replace(/<(script|style)[\s\S]*?<\/\1>/g, '');
  const titles = text.match(/<h1[\s>]/g)?.length ?? 0;
  if (titles !== 1) bad(`${titles} h1`);
  if (!/<title>[^<]+<\/title>/.test(html)) bad('no title');
  if (!/<meta name="description" content="[^"]+"/.test(html)) bad('no description');
  const words = text.replace(/<[^>]+>/g, ' ');
  for (const pending of words.match(/\b(TODO|TBD|FIXME|PENDIENTE|lorem ipsum|undefined|NaN)\b|\{(formats|motion|n)\}/g) ?? []) bad(`pending text: ${pending}`);
  for (const image of text.match(/<img\b[^>]*>/g) ?? []) {
    if (!/\salt(=|\s|>)/.test(image)) bad(`image without alt: ${image.slice(0, 90)}`);
    if (!/\sdata-|\swidth=/.test(image)) bad(`image without size: ${image.slice(0, 90)}`);
  }
  for (const target of [...all(text, /\shref="([^"]*)"/g), ...all(text, /<(?:img|source|video)[^>]*\ssrc="([^"]*)"/g)]) {
    if (/^(mailto:|data:)/.test(target)) continue;
    if (target === '' || target === '#') bad('empty link');
    const url = new URL(target, site + path);
    if (url.origin !== site) continue;
    const to = decodeURIComponent(url.pathname);
    const page = [to, to + '/'].find((p) => pages.has(p));
    if (!page) {
      const file = join(dist, to);
      if (!existsSync(file) || !statSync(file).isFile()) bad(`broken link: ${target}`);
    } else if (url.hash && !ids.get(page).has(decodeURIComponent(url.hash.slice(1)))) bad(`missing anchor: ${target}`);
  }
  // Each language names the other one, and itself, as the same page.
  const alternates = Object.fromEntries([...html.matchAll(/hreflang="([a-z-]+)" href="([^"]+)"/g)].map((m) => [m[1], m[2]]));
  if (path !== '/404.html') {
    const own = site + path;
    if (!html.includes(`<link rel="canonical" href="${own}"`)) bad('canonical is not this page');
    if (alternates[path.startsWith('/en/') ? 'en' : 'es'] !== own) bad('hreflang does not name this page');
    for (const url of [alternates.es, alternates.en]) {
      const other = pages.get(url?.slice(site.length));
      if (!other?.includes(`href="${own}"`)) bad(`hreflang is not reciprocal: ${url}`);
    }
  }
}

const sitemap = readdirSync(dist).filter((f) => /^sitemap-\d+\.xml$/.test(f)).map((f) => readFileSync(join(dist, f), 'utf8')).join('');
for (const path of pages.keys()) {
  if (path !== '/404.html' && !sitemap.includes(`<loc>${site}${path}</loc>`)) problems.push(`${path}: not in the sitemap`);
}

if (problems.length) {
  console.error(`[check-site] ${problems.length} problems\n` + [...new Set(problems)].join('\n'));
  process.exit(1);
}
console.log(`[check-site] ${pages.size} pages: links, files, anchors, texts and languages are right`);
