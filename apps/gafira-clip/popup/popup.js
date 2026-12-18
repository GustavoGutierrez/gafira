// Gafira Clip popup (spec 140): connection status, captures, the page's
// images, recent saves and settings.

const HOST = "com.gafira.clip";
// The oldest bridge that understands every message this extension sends.
const MIN_BRIDGE_VERSION = "1.5.0";
const ALL_SITES = ["https://*/*", "http://*/*"];
const DEFAULTS = { hover: false, minSize: 120, blocked: [] };
const t = (key, ...subs) => chrome.i18n.getMessage(key, subs.map(String)) || key;
const $ = (id) => document.getElementById(id);

document.documentElement.lang = chrome.i18n.getUILanguage().toLowerCase().startsWith("es") ? "es" : "en";
for (const element of document.querySelectorAll("[data-i18n]")) {
  element.textContent = t(element.dataset.i18n);
}

async function activeTab() {
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  return tab;
}

// ---------------------------------------------------------------- status

/** Whether version `a` is older than `b` (numeric major.minor.patch). */
function older(a, b) {
  const parts = (v) => String(v || "0").split(/[.-]/).slice(0, 3).map((n) => parseInt(n, 10) || 0);
  const [x, y] = [parts(a), parts(b)];
  for (let i = 0; i < 3; i++) {
    if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) < (y[i] || 0);
  }
  return false;
}

function ping() {
  const status = $("status");
  status.className = "status";
  $("status-text").textContent = t("statusChecking");
  $("status-help").hidden = true;
  chrome.runtime.sendNativeMessage(HOST, { type: "ping" }, (reply) => {
    const failed = chrome.runtime.lastError || !reply || !reply.ok;
    const outdated = !failed && older(reply.version, MIN_BRIDGE_VERSION);
    status.className = `status ${failed || outdated ? "missing" : "ok"}`;
    $("status-text").textContent = failed
      ? t("statusMissing")
      : outdated
        ? t("statusOutdated", MIN_BRIDGE_VERSION, reply.version)
        : t("statusConnected", reply.version);
    $("status-help-text").textContent = t(outdated ? "statusOutdatedHelp" : "statusMissingHelp");
    $("status-help").hidden = !(failed || outdated);
  });
}
$("status-retry").addEventListener("click", ping);
ping();

// --------------------------------------------------------------- capture

function showPageError(text) {
  const box = $("page-error");
  box.textContent = text;
  box.hidden = !text;
}

async function capture(area) {
  const tab = await activeTab();
  if (!tab) return;
  await chrome.runtime.sendMessage({ type: "capture", tabId: tab.id, area }).catch(() => {});
  window.close();
}
$("capture-visible").addEventListener("click", () => capture(false));
$("capture-area").addEventListener("click", () => capture(true));

// ---------------------------------------------------------------- recents

function ago(time) {
  const seconds = Math.max(0, (Date.now() - time) / 1000);
  if (seconds < 60) return t("justNow");
  const format = new Intl.RelativeTimeFormat(document.documentElement.lang, { numeric: "auto" });
  if (seconds < 3600) return format.format(-Math.round(seconds / 60), "minute");
  if (seconds < 86400) return format.format(-Math.round(seconds / 3600), "hour");
  return format.format(-Math.round(seconds / 86400), "day");
}

const KIND_LABEL = { image: "kindImage", design: "kindDesign", model3d: "kindModel3d" };

function renderRecent(recent = []) {
  const list = $("recent");
  list.replaceChildren();
  $("recent-empty").hidden = recent.length > 0;
  $("recent-clear").hidden = recent.length === 0;
  for (const entry of recent) {
    const item = document.createElement("li");
    item.title = entry.path || "";
    let thumb;
    if (entry.thumb && /^data:image\//.test(entry.thumb)) {
      thumb = document.createElement("img");
      thumb.src = entry.thumb;
      thumb.alt = "";
    } else {
      thumb = document.createElement("span");
      thumb.className = "blank";
      thumb.textContent = (String(entry.name).split(".").pop() || "").toUpperCase().slice(0, 4);
      thumb.setAttribute("aria-hidden", "true");
    }
    thumb.classList.add("thumb");
    const text = document.createElement("div");
    text.className = "text";
    const name = document.createElement("div");
    name.className = "name";
    name.textContent = entry.name;
    const meta = document.createElement("div");
    meta.className = "meta";
    meta.textContent = `${t(KIND_LABEL[entry.kind] || "kindImage")} · ${ago(entry.time)}`;
    text.append(name, meta);
    item.append(thumb, text);
    list.append(item);
  }
}

chrome.storage.local.get("recent").then(({ recent }) => renderRecent(recent));
chrome.storage.onChanged.addListener((changes, area) => {
  if (area === "local" && changes.recent) renderRecent(changes.recent.newValue);
});
$("recent-clear").addEventListener("click", () => chrome.storage.local.set({ recent: [] }));

// --------------------------------------------------------------- settings

let current = { ...DEFAULTS };

async function loadSettings() {
  const { settings } = await chrome.storage.local.get("settings");
  current = { ...DEFAULTS, ...(settings || {}) };
  const granted = await chrome.permissions.contains({ origins: ALL_SITES });
  $("setting-hover").checked = current.hover && granted;
  $("setting-min").value = current.minSize;
  $("setting-blocked").value = (current.blocked || []).join("\n");
}
loadSettings();

$("setting-hover").addEventListener("change", (event) => {
  const box = event.target;
  if (!box.checked) return;
  // Asked within the click: the browser shows its permission prompt.
  chrome.permissions.request({ origins: ALL_SITES }).then((granted) => {
    if (!granted) box.checked = false;
  });
});

$("block-current").addEventListener("click", async () => {
  const tab = await activeTab();
  let host = "";
  try {
    host = new URL(tab.url).hostname.replace(/^www\./, "");
  } catch {
    return;
  }
  if (!host) return;
  const area = $("setting-blocked");
  const lines = area.value.split("\n").map((line) => line.trim()).filter(Boolean);
  if (!lines.includes(host)) lines.push(host);
  area.value = lines.join("\n");
});

$("settings-form").addEventListener("submit", async (event) => {
  event.preventDefault();
  const min = Math.round(Number($("setting-min").value));
  const settings = {
    hover: $("setting-hover").checked,
    minSize: Number.isFinite(min) ? Math.min(2000, Math.max(16, min)) : DEFAULTS.minSize,
    blocked: [...new Set($("setting-blocked").value.split("\n").map((line) => line.trim().toLowerCase()).filter(Boolean))],
  };
  await chrome.storage.local.set({ settings });
  $("setting-min").value = settings.minSize;
  const note = $("settings-saved");
  note.hidden = false;
  setTimeout(() => (note.hidden = true), 2500);
});

// ------------------------------------------------------------------ scan
// Runs inside the page; it must stand alone.
function collectImages(min) {
  const out = [];
  const seen = new Set();
  const abs = (u) => {
    try { return new URL(u, document.baseURI).href; } catch { return null; }
  };
  const parse = (set) => {
    const list = [];
    const re = /\s*([^\s]+)(?:\s+([\d.]+)([wx]))?\s*(?:,|$)/g;
    let m;
    while ((m = re.exec(set || "")) && m[0]) {
      const url = abs(m[1].replace(/,+$/, ""));
      if (url) list.push({ url, w: m[3] === "w" ? parseFloat(m[2]) : 0, x: m[3] === "x" ? parseFloat(m[2]) : m[3] ? 0 : 1 });
    }
    return list;
  };
  const largest = (img) => {
    let list = parse(img.getAttribute("srcset"));
    const picture = img.parentElement && img.parentElement.tagName === "PICTURE" ? img.parentElement : null;
    if (picture) {
      for (const source of picture.querySelectorAll("source")) {
        const type = (source.getAttribute("type") || "").toLowerCase();
        const media = source.getAttribute("media");
        if ((type && !/png|jpe?g|webp|avif|svg/.test(type)) || (media && !matchMedia(media).matches)) continue;
        list = list.concat(parse(source.getAttribute("srcset")));
      }
    }
    let best = { url: img.currentSrc || img.src, score: img.naturalWidth || 1 };
    const byWidth = list.some((c) => c.w);
    for (const c of list) {
      const score = byWidth ? c.w : c.x * (img.naturalWidth || 1);
      if (score > best.score) best = { url: c.url, score };
    }
    return best.url;
  };
  const add = (key, entry) => {
    if (!key || seen.has(key) || out.length >= 300) return;
    seen.add(key);
    out.push(entry);
  };
  for (const img of document.images) {
    const w = img.naturalWidth;
    const h = img.naturalHeight;
    if (w < min || h < min) continue;
    const url = largest(img);
    if (!url) continue;
    add(url, { type: "url", url, thumb: img.currentSrc || img.src, w, h, kind: "image", name: (img.alt || "").slice(0, 60) || undefined });
  }
  for (const svg of document.querySelectorAll("svg")) {
    if (svg.parentElement && svg.parentElement.closest("svg")) continue;
    const r = svg.getBoundingClientRect();
    if (r.width < min || r.height < min) continue;
    const clone = svg.cloneNode(true);
    clone.setAttribute("xmlns", "http://www.w3.org/2000/svg");
    if (!clone.getAttribute("width")) clone.setAttribute("width", String(Math.round(r.width)));
    if (!clone.getAttribute("height")) clone.setAttribute("height", String(Math.round(r.height)));
    clone.style.color = getComputedStyle(svg).color;
    const text = new XMLSerializer().serializeToString(clone);
    add(`svg:${text.length}:${text.slice(0, 400)}`, {
      type: "svg", text, thumb: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(text)}`,
      w: Math.round(r.width), h: Math.round(r.height), kind: "svg", name: "svg.svg",
    });
  }
  for (const canvas of document.querySelectorAll("canvas")) {
    if (canvas.width < min || canvas.height < min) continue;
    let dataUrl = null;
    try { dataUrl = canvas.toDataURL("image/png"); } catch { continue; }
    add(`canvas:${dataUrl.length}:${dataUrl.slice(-64)}`, { type: "dataurl", dataUrl, thumb: dataUrl, w: canvas.width, h: canvas.height, kind: "canvas" });
  }
  const elements = document.body ? document.body.getElementsByTagName("*") : [];
  for (let i = 0; i < elements.length && i < 6000; i++) {
    const element = elements[i];
    const value = getComputedStyle(element).backgroundImage;
    if (!value || value === "none" || !value.includes("url(")) continue;
    const r = element.getBoundingClientRect();
    if (r.width < min || r.height < min) continue;
    for (const match of value.matchAll(/url\(\s*(['"]?)(.*?)\1\s*\)/g)) {
      const url = abs(match[2]);
      if (url) add(url, { type: "url", url, thumb: url, w: Math.round(r.width), h: Math.round(r.height), kind: "background" });
    }
  }
  return out;
}

let scanned = [];
let scanTab = null;
const KIND_SCAN = { image: "scanKindImage", svg: "scanKindSvg", canvas: "scanKindCanvas", background: "scanKindBackground" };

function selected() {
  return [...document.querySelectorAll("#scan-grid input:checked")].map((box) => scanned[Number(box.dataset.index)]);
}

function updateCount() {
  const count = selected().length;
  $("scan-save").textContent = t("scanSave", count);
  $("scan-save").disabled = count === 0;
}

function renderScan() {
  const grid = $("scan-grid");
  grid.replaceChildren();
  $("scan-empty").hidden = scanned.length > 0;
  scanned.forEach((entry, index) => {
    const tile = document.createElement("li");
    tile.className = "tile";
    const box = document.createElement("input");
    box.type = "checkbox";
    box.id = `scan-${index}`;
    box.dataset.index = String(index);
    box.addEventListener("change", updateCount);
    const label = document.createElement("label");
    label.htmlFor = box.id;
    const image = document.createElement("img");
    image.src = entry.thumb;
    image.alt = t("scanItem", t(KIND_SCAN[entry.kind] || "scanKindImage"), entry.w, entry.h);
    image.loading = "lazy";
    image.referrerPolicy = "no-referrer";
    const caption = document.createElement("span");
    caption.className = "caption";
    caption.textContent = `${t(KIND_SCAN[entry.kind] || "scanKindImage")} · ${entry.w}×${entry.h}`;
    caption.setAttribute("aria-hidden", "true");
    label.append(image, caption);
    tile.append(box, label);
    grid.append(tile);
  });
  updateCount();
}

$("scan").addEventListener("click", async () => {
  showPageError("");
  scanTab = await activeTab();
  let results;
  try {
    results = await chrome.scripting.executeScript({ target: { tabId: scanTab.id }, func: collectImages, args: [48] });
  } catch {
    showPageError(t("errPage"));
    return;
  }
  scanned = (results && results[0] && results[0].result) || [];
  $("main").hidden = true;
  $("scan-view").hidden = false;
  $("scan-progress").textContent = "";
  renderScan();
  $("scan-back").focus();
});

$("scan-back").addEventListener("click", () => {
  $("scan-view").hidden = true;
  $("main").hidden = false;
  $("scan").focus();
});
$("scan-all").addEventListener("click", () => {
  for (const box of document.querySelectorAll("#scan-grid input")) box.checked = true;
  updateCount();
});
$("scan-none").addEventListener("click", () => {
  for (const box of document.querySelectorAll("#scan-grid input")) box.checked = false;
  updateCount();
});

$("scan-save").addEventListener("click", () => {
  const items = selected().map(({ type, url, text, dataUrl, name }) => ({ type, url, text, dataUrl, name }));
  if (!items.length || !scanTab) return;
  const origins = [
    ...new Set(
      items
        .filter((item) => item.type === "url" && /^https?:/.test(item.url))
        .map((item) => `${new URL(item.url).origin}/*`),
    ),
  ];
  $("scan-save").disabled = true;
  // Asked within the click, so the browser may show its prompt; a refusal
  // still lets the page itself hand over what it can.
  const asked = origins.length ? chrome.permissions.request({ origins }).catch(() => false) : Promise.resolve(true);
  asked.then(() => chrome.runtime.sendMessage({ type: "save-batch", tabId: scanTab.id, items }));
});

chrome.runtime.onMessage.addListener((message) => {
  if (!message || message.type !== "batch-progress") return;
  const progress = $("scan-progress");
  if (message.saved != null) {
    progress.textContent = t("toastBatchDone", message.saved, message.total);
    updateCount();
  } else {
    progress.textContent = t("toastBatch", message.done + 1, message.total);
  }
});
