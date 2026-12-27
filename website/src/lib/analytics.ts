// Google Analytics through Google Tag Manager, only with the visitor's consent
// (privacy policy, section 4.3). Nothing from Google is in the static HTML: the
// loader is injected at runtime, and only after "Accept" in the cookie banner
// (ConsentBanner.astro). Without JavaScript, before a choice or after "Reject",
// nothing loads. The choice lives in localStorage under `gafira-consent` as
// JSON { choice, version, date }; a new CONSENT_VERSION asks everyone again.

export const GTM_ID = 'GTM-53KXPDLR';
const KEY = 'gafira-consent';
/** Bump when what the banner asks for changes (new provider or purpose). */
export const CONSENT_VERSION = 1;

export type Choice = 'granted' | 'denied';

export function storedChoice(): Choice | null {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return null;
    const value = JSON.parse(raw) as { choice?: string; version?: number };
    if (value.version !== CONSENT_VERSION) return null;
    return value.choice === 'granted' || value.choice === 'denied' ? value.choice : null;
  } catch {
    return null;
  }
}

function store(choice: Choice) {
  try {
    localStorage.setItem(KEY, JSON.stringify({ choice, version: CONSENT_VERSION, date: new Date().toISOString() }));
  } catch {
    // Storage blocked: the choice lasts for this page only.
  }
}

let loaded = false;

/** Google's container loader, injected once per page load. */
export function loadTagManager() {
  if (loaded) return;
  loaded = true;
  const w = window as unknown as { dataLayer?: unknown[] };
  w.dataLayer = w.dataLayer || [];
  w.dataLayer.push({ 'gtm.start': Date.now(), event: 'gtm.js' });
  const loader = document.createElement('script');
  loader.async = true;
  loader.src = `https://www.googletagmanager.com/gtm.js?id=${GTM_ID}`;
  document.head.append(loader);
}

/** First-party Google Analytics cookies (_ga, _ga_<id>) on this host and its parent domain. */
function clearAnalyticsCookies() {
  const host = location.hostname;
  const domains = ['', host, `.${host}`, `.${host.split('.').slice(-2).join('.')}`];
  for (const cookie of document.cookie.split(';')) {
    const name = cookie.split('=')[0]!.trim();
    if (!/^_ga(_|$)/.test(name)) continue;
    for (const domain of domains) {
      document.cookie = `${name}=; Max-Age=0; path=/${domain ? `; domain=${domain}` : ''}`;
    }
  }
}

/** Stores the choice and applies it: loads the tags, or removes them and their cookies. */
export function choose(choice: Choice) {
  store(choice);
  if (choice === 'granted') {
    loadTagManager();
    return;
  }
  clearAnalyticsCookies();
  // A tag already running in this page cannot be unloaded: reload so nothing keeps measuring.
  if (loaded) location.reload();
}

export type LinkLocation = 'hero' | 'download_section';

export interface DownloadEvent {
  event: 'gafira_download';
  download_os: 'windows' | 'macos' | 'linux';
  download_kind: 'setup' | 'zip' | 'dmg' | 'deb' | 'appimage';
  download_version: string;
  download_file: string;
  link_location: LinkLocation;
  site_language: string;
}

const KINDS: [RegExp, DownloadEvent['download_kind'], DownloadEvent['download_os']][] = [
  [/-Setup-x64\.exe$/i, 'setup', 'windows'],
  [/-windows-x64\.zip$/i, 'zip', 'windows'],
  [/\.dmg$/i, 'dmg', 'macos'],
  [/\.deb$/i, 'deb', 'linux'],
  [/\.AppImage$/i, 'appimage', 'linux'],
];

/**
 * The dataLayer event of a click on a release package, from its URL
 * (`…/releases/download/v1.5.0/<file>`); `null` for anything else, such as
 * the checksums or the release notes.
 */
export function downloadEvent(url: string, location: LinkLocation, language: string): DownloadEvent | null {
  const match = /\/releases\/download\/v?([^/]+)\/([^/?#]+)/.exec(url);
  if (!match) return null;
  const file = decodeURIComponent(match[2]!);
  const kind = KINDS.find(([test]) => test.test(file));
  if (!kind) return null;
  return {
    event: 'gafira_download',
    download_os: kind[2],
    download_kind: kind[1],
    download_version: match[1]!,
    download_file: file,
    link_location: location,
    site_language: language,
  };
}

export interface CaseEvent {
  event: 'gafira_example_open' | 'gafira_example_file';
  example: string;
  site_language: string;
}

/** Opening an example or taking its file: which one and in which language, never a file of the visitor. */
export function caseEvent(data: { case?: string; example?: string }, language: string): CaseEvent | null {
  if (data.example) return { event: 'gafira_example_file', example: data.example, site_language: language };
  if (data.case) return { event: 'gafira_example_open', example: data.case, site_language: language };
  return null;
}

/**
 * Counts clicks on download links and examples (with consent only). One push per click,
 * never `preventDefault`: the download starts as usual.
 */
export function trackDownloads() {
  document.addEventListener('click', (event) => {
    if (storedChoice() !== 'granted') return;
    const link = (event.target as Element | null)?.closest?.('a');
    if (!link) return;
    const location: LinkLocation = link.closest('#download') ? 'download_section' : 'hero';
    const language = document.documentElement.lang;
    const data = downloadEvent(link.href, location, language) ?? caseEvent(link.dataset, language);
    if (!data) return;
    const w = window as unknown as { dataLayer?: unknown[] };
    w.dataLayer = w.dataLayer || [];
    w.dataLayer.push(data);
  });
}
