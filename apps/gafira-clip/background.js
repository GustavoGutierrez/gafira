// Gafira Clip service worker (spec 140): context menu, shortcuts, captures,
// downloads and the conversation with the gafira-bridge native host. It
// talks to nothing but the page the user acts on and the local host.

const HOST = "com.gafira.clip";
const ALL_SITES = ["https://*/*", "http://*/*"];
const HOVER_ID = "gafira-clip-hover";
const RECENT_MAX = 20;
const MAX_BYTES = 45 * 1024 * 1024;
const DEFAULTS = { hover: false, minSize: 120, blocked: [] };

const t = (key, ...subs) => chrome.i18n.getMessage(key, subs.map(String)) || key;

class ClipError extends Error {
  constructor(code, detail = "") {
    super(detail || code);
    this.code = code;
    this.detail = detail;
  }
}

// ---------------------------------------------------------------- setup

const LINK_EXTENSIONS = [
  "png", "jpg", "jpeg", "webp", "avif", "svg", "pdf", "glb", "obj",
  "gif", "bmp", "ico", "mp4", "webm", "mov",
];

function linkPatterns() {
  const patterns = [];
  for (const ext of LINK_EXTENSIONS) {
    for (const variant of [ext, ext.toUpperCase()]) {
      patterns.push(`*://*/*.${variant}`, `*://*/*.${variant}?*`);
    }
  }
  return patterns;
}

function createMenus() {
  chrome.contextMenus.removeAll(() => {
    chrome.contextMenus.create({ id: "save-image", title: t("menuSaveImage"), contexts: ["image"] });
    chrome.contextMenus.create({
      id: "save-link",
      title: t("menuSaveLink"),
      contexts: ["link"],
      targetUrlPatterns: linkPatterns(),
    });
    chrome.contextMenus.create({ id: "sep", type: "separator", contexts: ["all"] });
    chrome.contextMenus.create({ id: "capture-visible", title: t("menuCaptureVisible"), contexts: ["all"] });
    chrome.contextMenus.create({ id: "capture-area", title: t("menuCaptureArea"), contexts: ["all"] });
  });
}

chrome.runtime.onInstalled.addListener(() => {
  createMenus();
  syncHover();
});
chrome.runtime.onStartup.addListener(syncHover);

// ------------------------------------------------------------- settings

async function settings() {
  const { settings: saved } = await chrome.storage.local.get("settings");
  return { ...DEFAULTS, ...(saved || {}) };
}

/** A blocked entry as a bare host name, or null when it is not one. */
function cleanHost(entry) {
  let host = String(entry || "").trim().toLowerCase();
  host = host.replace(/^[a-z]+:\/\//, "").split(/[/?#:]/)[0].replace(/^\*\./, "").replace(/^www\./, "");
  return /^[a-z0-9-]+(\.[a-z0-9-]+)+$/.test(host) ? host : null;
}

function blockedPatterns(blocked) {
  const patterns = [];
  for (const entry of blocked || []) {
    const host = cleanHost(entry);
    if (host) patterns.push(`*://${host}/*`, `*://*.${host}/*`);
  }
  return patterns;
}

/** The hover content script runs only when the user turned it on and
 * granted access to the sites; otherwise nothing is registered. */
async function syncHover() {
  try {
    const s = await settings();
    const granted = await chrome.permissions.contains({ origins: ALL_SITES });
    const existing = await chrome.scripting.getRegisteredContentScripts({ ids: [HOVER_ID] });
    if (existing.length) await chrome.scripting.unregisterContentScripts({ ids: [HOVER_ID] });
    if (s.hover && granted) {
      const script = {
        id: HOVER_ID,
        matches: ALL_SITES,
        js: ["content/toast.js", "content/hover.js"],
        runAt: "document_idle",
        persistAcrossSessions: true,
      };
      const exclude = blockedPatterns(s.blocked);
      if (exclude.length) script.excludeMatches = exclude;
      await chrome.scripting.registerContentScripts([script]);
    }
  } catch (error) {
    console.warn("Gafira Clip: hover script", error);
  }
}

chrome.storage.onChanged.addListener((changes, area) => {
  if (area === "local" && changes.settings) syncHover();
});
chrome.permissions.onRemoved.addListener(syncHover);
chrome.permissions.onAdded.addListener(syncHover);

// ------------------------------------------------------------ native host

function native(message) {
  return new Promise((resolve, reject) => {
    chrome.runtime.sendNativeMessage(HOST, message, (reply) => {
      const error = chrome.runtime.lastError;
      if (error) {
        reject(new ClipError("host", error.message));
      } else if (!reply) {
        reject(new ClipError("host", "empty reply"));
      } else {
        resolve(reply);
      }
    });
  });
}

// ------------------------------------------------------------ bytes

function bytesToBase64(bytes) {
  let binary = "";
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode.apply(null, bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}

function base64ToBytes(b64) {
  const binary = atob(b64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return bytes;
}

function dataUrlToBytes(url) {
  const comma = url.indexOf(",");
  if (comma < 0) throw new ClipError("fetch");
  const head = url.slice(5, comma);
  const body = url.slice(comma + 1);
  const mime = head.split(";")[0] || "";
  const bytes = /;base64/i.test(head)
    ? base64ToBytes(decodeURIComponent(body))
    : new TextEncoder().encode(decodeURIComponent(body));
  return { bytes, mime };
}

const starts = (b, sig, at = 0) => sig.every((v, i) => b[at + i] === v);
const ascii = (b, from, to) => String.fromCharCode(...b.subarray(from, to));

/** What the bytes are, by their content. */
function sniff(b) {
  if (starts(b, [0x89, 0x50, 0x4e, 0x47])) return "png";
  if (starts(b, [0xff, 0xd8, 0xff])) return "jpg";
  if (ascii(b, 0, 4) === "RIFF" && ascii(b, 8, 12) === "WEBP") return "webp";
  if (ascii(b, 4, 8) === "ftyp") {
    const brands = ascii(b, 8, Math.min(b.length, 64));
    if (/avif|avis/.test(brands)) return "avif";
    // HEIF stills share the box with video; they are not video.
    return /hei[cfsx]|mif1|msf1/.test(brands) ? null : "video";
  }
  if (ascii(b, 0, 4) === "glTF") return "glb";
  if (ascii(b, 0, Math.min(b.length, 1024)).includes("%PDF-")) return "pdf";
  if (ascii(b, 0, 4) === "GIF8") return "gif";
  if (ascii(b, 0, 2) === "BM") return "bmp";
  if (starts(b, [0, 0, 1, 0])) return "ico";
  if (starts(b, [0x1a, 0x45, 0xdf, 0xa3])) return "video";
  if (starts(b, [0x49, 0x49, 0x2a, 0]) || starts(b, [0x4d, 0x4d, 0, 0x2a])) return "tiff";
  const head = new TextDecoder().decode(b.subarray(0, 4096)).replace(/^\uFEFF/, "").trimStart();
  if (head.startsWith("<") && /<svg[\s>]/i.test(head) && !/<html/i.test(head)) return "svg";
  if (/^\s*(v|f) /m.test(head) && !head.includes("\u0000")) return "obj?";
  return null;
}

const MIME_OF = {
  png: "image/png", jpg: "image/jpeg", webp: "image/webp", avif: "image/avif",
  svg: "image/svg+xml", pdf: "application/pdf", glb: "model/gltf-binary", obj: "model/obj",
};

/** Turn what came in into something Gafira opens: supported files go as
 * they are; other still images become PNG; video is refused. */
async function prepare(bytes, mime, name) {
  if (!bytes.length) throw new ClipError("fetch");
  if ((mime || "").startsWith("video/")) throw new ClipError("video");
  let kind = sniff(bytes);
  if (kind === "obj?") kind = /\.obj$/i.test(name) || mime === "model/obj" ? "obj" : null;
  if (kind === "video") throw new ClipError("video");
  if (kind && MIME_OF[kind]) {
    if (bytes.length > MAX_BYTES) throw new ClipError("too_large");
    return { bytes, ext: kind, mime: MIME_OF[kind] };
  }
  // GIF (first frame), BMP, ICO and any other still image the browser reads.
  try {
    const bitmap = await createImageBitmap(new Blob([bytes], { type: mime || "" }));
    const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
    canvas.getContext("2d").drawImage(bitmap, 0, 0);
    bitmap.close();
    const png = new Uint8Array(await (await canvas.convertToBlob({ type: "image/png" })).arrayBuffer());
    if (png.length > MAX_BYTES) throw new ClipError("too_large");
    return { bytes: png, ext: "png", mime: "image/png" };
  } catch (error) {
    if (error instanceof ClipError) throw error;
    throw new ClipError("unsupported");
  }
}

function baseName(url, fallback) {
  try {
    const u = new URL(url);
    const last = decodeURIComponent(u.pathname.split("/").filter(Boolean).pop() || "");
    if (last && !/^(index|image|img|download)(\.\w+)?$/i.test(last)) return last;
    return `${u.hostname.replace(/^www\./, "")} ${fallback}`;
  } catch {
    return fallback;
  }
}

function stamp(date = new Date()) {
  const p = (n) => String(n).padStart(2, "0");
  return `${date.getFullYear()}-${p(date.getMonth() + 1)}-${p(date.getDate())} ${p(date.getHours())}.${p(date.getMinutes())}.${p(date.getSeconds())}`;
}

function withExt(name, ext) {
  const stem = name.replace(/\.[a-z0-9]{1,5}$/i, "");
  return `${stem}.${ext}`;
}

// ------------------------------------------------------------ page helpers
// These run inside the page with chrome.scripting.executeScript; each one
// must stand alone.

function pageResolveImage(srcUrl) {
  const abs = (u) => {
    try { return new URL(u, document.baseURI).href; } catch { return null; }
  };
  const parse = (set) => {
    const out = [];
    const re = /\s*([^\s]+)(?:\s+([\d.]+)([wx]))?\s*(?:,|$)/g;
    let m;
    while ((m = re.exec(set || "")) && m[0]) {
      const url = abs(m[1].replace(/,+$/, ""));
      if (!url) continue;
      const n = m[2] ? parseFloat(m[2]) : 1;
      out.push({ url, w: m[3] === "w" ? n : 0, x: m[3] === "x" ? n : m[3] ? 0 : 1 });
    }
    return out;
  };
  const img = [...document.images].find((i) => i.currentSrc === srcUrl || i.src === srcUrl);
  if (!img) return { url: srcUrl };
  let candidates = parse(img.getAttribute("srcset"));
  const picture = img.parentElement && img.parentElement.tagName === "PICTURE" ? img.parentElement : null;
  if (picture) {
    for (const source of picture.querySelectorAll("source")) {
      const type = (source.getAttribute("type") || "").toLowerCase();
      if (type && !/png|jpe?g|webp|avif|svg/.test(type)) continue;
      const media = source.getAttribute("media");
      if (media && !matchMedia(media).matches) continue;
      candidates = candidates.concat(parse(source.getAttribute("srcset")));
    }
  }
  let best = { url: srcUrl, score: img.naturalWidth || 1 };
  const byWidth = candidates.some((c) => c.w);
  for (const c of candidates) {
    const score = byWidth ? c.w : c.x * (img.naturalWidth || 1);
    if (score > best.score) best = { url: c.url, score };
  }
  const r = img.getBoundingClientRect();
  const inView = r.width > 0 && r.height > 0 && r.left >= 0 && r.top >= 0 &&
    r.right <= innerWidth && r.bottom <= innerHeight;
  return {
    url: best.url,
    alt: img.alt || "",
    rect: { x: r.left, y: r.top, w: r.width, h: r.height },
    viewport: { w: innerWidth, h: innerHeight },
    inView,
  };
}

async function pageFetch(url, max) {
  try {
    const response = await fetch(url, { credentials: "include" });
    if (!response.ok) return { error: `HTTP ${response.status}` };
    const blob = await response.blob();
    if (blob.size > max) return { error: "too_large" };
    const dataUrl = await new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(reader.result);
      reader.onerror = () => reject(reader.error);
      reader.readAsDataURL(blob);
    });
    return { dataUrl, type: blob.type };
  } catch (error) {
    return { error: String(error) };
  }
}

async function inPage(tabId, frameId, func, args = []) {
  const target = { tabId };
  if (frameId) target.frameIds = [frameId];
  try {
    const [result] = await chrome.scripting.executeScript({ target, func, args });
    return result ? result.result : undefined;
  } catch {
    return undefined;
  }
}

async function originGranted(url) {
  try {
    const { protocol, origin } = new URL(url);
    if (protocol !== "https:" && protocol !== "http:") return false;
    return await chrome.permissions.contains({ origins: [`${origin}/*`] });
  } catch {
    return false;
  }
}

async function swFetch(url) {
  const response = await fetch(url, { credentials: "include" });
  if (!response.ok) throw new ClipError("fetch", `HTTP ${response.status}`);
  const length = Number(response.headers.get("content-length") || 0);
  if (length > MAX_BYTES) throw new ClipError("too_large");
  const mime = (response.headers.get("content-type") || "").split(";")[0].trim();
  if (mime.startsWith("video/")) throw new ClipError("video");
  return { bytes: new Uint8Array(await response.arrayBuffer()), mime };
}

/** The bytes behind `url`: from the extension when it may read the site,
 * else from inside the page (blob: URLs, same-site and open images). */
async function download(url, tabId, frameId) {
  if (url.startsWith("data:")) return dataUrlToBytes(url);
  if (/^https?:/.test(url) && (await originGranted(url))) return swFetch(url);
  const got = tabId != null ? await inPage(tabId, frameId, pageFetch, [url, MAX_BYTES]) : undefined;
  if (got && got.dataUrl) {
    const { bytes } = dataUrlToBytes(got.dataUrl);
    return { bytes, mime: got.type || "" };
  }
  if (got && got.error === "too_large") throw new ClipError("too_large");
  throw new ClipError("fetch", got && got.error);
}

// ------------------------------------------------------------ feedback

async function toast(tabId, state) {
  if (tabId == null) return false;
  try {
    await chrome.scripting.executeScript({ target: { tabId }, files: ["content/toast.js"] });
    await chrome.scripting.executeScript({
      target: { tabId },
      func: (s) => globalThis.gafiraClipToast && globalThis.gafiraClipToast(s),
      args: [state],
    });
    return true;
  } catch {
    return false;
  }
}

async function badge(ok) {
  await chrome.action.setBadgeBackgroundColor({ color: ok ? "#3FBFA9" : "#FF6B57" });
  await chrome.action.setBadgeText({ text: ok ? "✓" : "!" });
  setTimeout(() => chrome.action.setBadgeText({ text: "" }), 4000);
}

function errorText(error) {
  switch (error && error.code) {
    case "host": return t("errHostMissing");
    case "video": return t("errVideo");
    case "too_large": return t("errTooLarge");
    case "unsupported": return t("errUnsupported");
    case "capture": return t("errCapture");
    case "page": return t("errPage");
    case "tainted": return t("errTainted");
    case "bridge": return t("errSave", error.detail);
    default: return t("errFetch");
  }
}

// ------------------------------------------------------------ recents

async function thumbnail(prepared) {
  try {
    if (prepared.ext === "svg" && prepared.bytes.length < 60000) {
      return `data:image/svg+xml;base64,${bytesToBase64(prepared.bytes)}`;
    }
    if (!["png", "jpg", "webp", "avif"].includes(prepared.ext)) return null;
    const bitmap = await createImageBitmap(new Blob([prepared.bytes], { type: prepared.mime }));
    const scale = Math.min(1, 96 / Math.max(bitmap.width, bitmap.height));
    const w = Math.max(1, Math.round(bitmap.width * scale));
    const h = Math.max(1, Math.round(bitmap.height * scale));
    const canvas = new OffscreenCanvas(w, h);
    canvas.getContext("2d").drawImage(bitmap, 0, 0, w, h);
    bitmap.close();
    const blob = await canvas.convertToBlob({ type: "image/png" });
    return `data:image/png;base64,${bytesToBase64(new Uint8Array(await blob.arrayBuffer()))}`;
  } catch {
    return null;
  }
}

async function remember(entry) {
  const { recent = [] } = await chrome.storage.local.get("recent");
  recent.unshift(entry);
  await chrome.storage.local.set({ recent: recent.slice(0, RECENT_MAX) });
}

// ------------------------------------------------------------ saving

/** Bytes for one item: {type:"url", url} | {type:"svg", text} |
 * {type:"dataurl", dataUrl}, with an optional name. */
async function itemBytes(item, tabId, frameId) {
  if (item.type === "svg") {
    let text = String(item.text || "");
    if (!/xmlns=/.test(text)) text = text.replace(/<svg/i, '<svg xmlns="http://www.w3.org/2000/svg"');
    return { bytes: new TextEncoder().encode(text), mime: "image/svg+xml" };
  }
  if (item.type === "dataurl") {
    if (!item.dataUrl) throw new ClipError("tainted");
    return dataUrlToBytes(item.dataUrl);
  }
  return download(item.url, tabId, frameId);
}

function itemName(item) {
  if (item.name) return item.name;
  if (item.type === "url" && item.url && !item.url.startsWith("data:") && !item.url.startsWith("blob:")) {
    return baseName(item.url, t("nameImage"));
  }
  return t("nameImage");
}

/** Save one item to Gafira; the reply of the bridge. */
async function saveItem(job) {
  const { item, tabId, frameId } = job;
  const got = await itemBytes(item, tabId, frameId);
  const name = itemName(item);
  const prepared = await prepare(got.bytes, got.mime, name);
  const reply = await native({
    type: "save",
    filename: withExt(name, prepared.ext),
    mime: prepared.mime,
    source_url: item.type === "url" && !String(item.url).startsWith("data:") ? item.url : "",
    page_url: job.pageUrl || "",
    page_title: job.pageTitle || "",
    data_base64: bytesToBase64(prepared.bytes),
  });
  if (!reply.ok) {
    if (reply.error === "unsupported") throw new ClipError("unsupported");
    if (reply.error === "too_large") throw new ClipError("too_large");
    throw new ClipError("bridge", reply.message || reply.error || "");
  }
  const fileName = String(reply.path).split(/[\\/]/).pop();
  await remember({
    name: fileName,
    path: reply.path,
    kind: reply.kind,
    time: Date.now(),
    page: job.pageUrl || "",
    thumb: await thumbnail(prepared),
  });
  return { ...reply, fileName };
}

async function storeRetry(job) {
  const id = crypto.randomUUID();
  await chrome.storage.session.set({ [`retry:${id}`]: job });
  return id;
}

/** Save with feedback in the page (or on the toolbar icon). */
async function saveWithFeedback(job) {
  const shown = await toast(job.tabId, { status: "saving" });
  try {
    const reply = await saveItem(job);
    if (shown) await toast(job.tabId, { status: "saved", name: reply.fileName });
    else await badge(true);
    return reply;
  } catch (error) {
    const retryable = !["video", "unsupported", "too_large", "tainted"].includes(error.code);
    const retryId = retryable && job.item.type !== "dataurl" ? await storeRetry(job) : null;
    if (!(await toast(job.tabId, { status: "error", text: errorText(error), retryId }))) await badge(false);
    return { ok: false, error: error.code, message: errorText(error) };
  }
}

function jobFor(tab, item, frameId) {
  return { item, tabId: tab ? tab.id : null, frameId, pageUrl: tab ? tab.url : "", pageTitle: tab ? tab.title : "" };
}

/** «Guardar imagen en Gafira»: the largest candidate of the image, then
 * the one the page shows; when no route can read either, the part of the
 * screen the image covers. */
async function saveImage(tab, srcUrl, frameId) {
  const shown = await toast(tab.id, { status: "saving" });
  const found = (await inPage(tab.id, frameId, pageResolveImage, [srcUrl])) || { url: srcUrl };
  const urls = found.url && found.url !== srcUrl ? [found.url, srcUrl] : [srcUrl];
  let failure = new ClipError("fetch");
  let job = jobFor(tab, { type: "url", url: srcUrl }, frameId);
  for (const url of urls) {
    job = jobFor(tab, { type: "url", url }, frameId);
    try {
      const reply = await saveItem(job);
      if (shown) await toast(tab.id, { status: "saved", name: reply.fileName });
      else await badge(true);
      return;
    } catch (error) {
      failure = error;
      if (error.code !== "fetch") break;
    }
  }
  if (failure.code === "fetch" && found.inView && !frameId) {
    await toast(tab.id, { status: "hide" });
    await new Promise((resolve) => setTimeout(resolve, 150));
    const name = found.alt ? withExt(found.alt.slice(0, 60), "png") : itemName(job.item);
    const cropped = await captureRect(tab, found.rect, found.viewport, name).catch(() => null);
    if (cropped && cropped.ok !== false) return;
  }
  const retryId = ["fetch", "host", "bridge"].includes(failure.code) ? await storeRetry(job) : null;
  if (!(await toast(tab.id, { status: "error", text: errorText(failure), retryId }))) await badge(false);
}

async function quietSave(job) {
  try {
    return await saveItem(job);
  } catch {
    return null;
  }
}

// ------------------------------------------------------------ captures

async function visiblePng(tab) {
  try {
    const dataUrl = await chrome.tabs.captureVisibleTab(tab.windowId, { format: "png" });
    return dataUrlToBytes(dataUrl).bytes;
  } catch (error) {
    throw new ClipError("capture", String(error && error.message));
  }
}

function captureName(tab) {
  let host = "";
  try { host = new URL(tab.url).hostname.replace(/^www\./, ""); } catch { /* no host */ }
  return `${t("nameCapture")} ${host ? host + " " : ""}${stamp()}.png`;
}

async function saveBytes(tab, bytes, name) {
  const job = jobFor(tab, { type: "dataurl", dataUrl: `data:image/png;base64,${bytesToBase64(bytes)}`, name });
  return saveWithFeedback(job);
}

async function captureVisible(tab) {
  try {
    const bytes = await visiblePng(tab);
    await saveBytes(tab, bytes, captureName(tab));
  } catch (error) {
    if (!(await toast(tab.id, { status: "error", text: errorText(error) }))) await badge(false);
  }
}

/** Crop a viewport rectangle out of a capture of the visible tab. */
async function captureRect(tab, rect, viewport, name) {
  const bytes = await visiblePng(tab);
  const bitmap = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
  const scale = bitmap.width / (viewport.w || bitmap.width);
  const sx = Math.max(0, Math.round(rect.x * scale));
  const sy = Math.max(0, Math.round(rect.y * scale));
  const sw = Math.min(bitmap.width - sx, Math.round(rect.w * scale));
  const sh = Math.min(bitmap.height - sy, Math.round(rect.h * scale));
  if (sw < 2 || sh < 2) throw new ClipError("capture");
  const canvas = new OffscreenCanvas(sw, sh);
  canvas.getContext("2d").drawImage(bitmap, sx, sy, sw, sh, 0, 0, sw, sh);
  bitmap.close();
  const png = new Uint8Array(await (await canvas.convertToBlob({ type: "image/png" })).arrayBuffer());
  return saveBytes(tab, png, withExt(name, "png"));
}

async function captureArea(tab) {
  let area;
  try {
    await chrome.scripting.executeScript({ target: { tabId: tab.id }, files: ["content/area.js"] });
    const [result] = await chrome.scripting.executeScript({
      target: { tabId: tab.id },
      func: () => globalThis.gafiraClipSelectArea(),
    });
    area = result && result.result;
  } catch {
    // Pages the extension cannot script: the whole visible screen.
    return captureVisible(tab);
  }
  if (!area) return; // cancelled
  if (area.full) return captureVisible(tab);
  try {
    await captureRect(tab, area, area.viewport, captureName(tab));
  } catch (error) {
    if (!(await toast(tab.id, { status: "error", text: errorText(error) }))) await badge(false);
  }
}

// ------------------------------------------------------------ batch

async function saveBatch(tab, items) {
  let saved = 0;
  for (let i = 0; i < items.length; i++) {
    await toast(tab.id, { status: "saving", text: t("toastBatch", i + 1, items.length) });
    chrome.runtime.sendMessage({ type: "batch-progress", done: i, total: items.length }).catch(() => {});
    const reply = await quietSave(jobFor(tab, items[i]));
    if (reply) saved++;
  }
  const ok = saved === items.length;
  await toast(tab.id, { status: ok ? "saved" : "error", title: t("toastBatchDone", saved, items.length) });
  chrome.runtime.sendMessage({ type: "batch-progress", done: items.length, total: items.length, saved }).catch(() => {});
  return { saved, total: items.length };
}

// ------------------------------------------------------------ events

chrome.contextMenus.onClicked.addListener((info, tab) => {
  if (!tab) return;
  switch (info.menuItemId) {
    case "save-image":
      saveImage(tab, info.srcUrl, info.frameId);
      break;
    case "save-link":
      saveWithFeedback(jobFor(tab, { type: "url", url: info.linkUrl }, info.frameId));
      break;
    case "capture-visible":
      captureVisible(tab);
      break;
    case "capture-area":
      captureArea(tab);
      break;
  }
});

chrome.commands.onCommand.addListener((command, tab) => {
  if (!tab) return;
  if (command === "capture-visible") captureVisible(tab);
  if (command === "capture-area") captureArea(tab);
});

chrome.runtime.onMessage.addListener((message, sender, reply) => {
  if (sender.id !== chrome.runtime.id || !message || typeof message.type !== "string") return false;
  const tabOf = async (id) => (id != null ? chrome.tabs.get(id) : sender.tab);
  const run = async () => {
    switch (message.type) {
      case "retry": {
        const key = `retry:${message.id}`;
        const { [key]: job } = await chrome.storage.session.get(key);
        if (!job) return { ok: false };
        await chrome.storage.session.remove(key);
        return saveWithFeedback(job);
      }
      case "save-item": {
        const tab = sender.tab;
        return saveWithFeedback(jobFor(tab, message.item, sender.frameId));
      }
      case "save-batch":
        return saveBatch(await tabOf(message.tabId), message.items || []);
      case "capture": {
        const tab = await tabOf(message.tabId);
        if (message.area) captureArea(tab);
        else captureVisible(tab);
        return { ok: true };
      }
      default:
        return { ok: false };
    }
  };
  run().then(reply, (error) => reply({ ok: false, message: String(error) }));
  return true;
});
