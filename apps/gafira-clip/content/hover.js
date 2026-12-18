// Gafira Clip hover button (spec 140): registered only while the user has
// it on. A «Guardar» button over images, inline SVG, canvases and
// background images at least as large as the minimum size, except on the
// sites the user blocked.
(() => {
  if (globalThis.gafiraClipHover) return;
  globalThis.gafiraClipHover = true;
  const t = (key) => chrome.i18n.getMessage(key) || key;

  let options = { hover: false, minSize: 120, blocked: [] };
  const host = location.hostname.replace(/^www\./, "").toLowerCase();
  const blocked = () =>
    (options.blocked || []).some((entry) => {
      const site = String(entry).trim().toLowerCase().replace(/^[a-z]+:\/\//, "").split(/[/?#:]/)[0].replace(/^\*\./, "").replace(/^www\./, "");
      return site && (host === site || host.endsWith(`.${site}`));
    });
  const active = () => options.hover && !blocked();

  chrome.storage.local.get("settings").then(({ settings }) => {
    options = { ...options, ...(settings || {}) };
  });
  chrome.storage.onChanged.addListener((changes, area) => {
    if (area === "local" && changes.settings) {
      options = { ...options, ...(changes.settings.newValue || {}) };
      if (!active()) hide();
    }
  });

  // ---------------------------------------------------------------- button
  const CSS = `
    :host { all: initial; }
    button {
      position: fixed; z-index: 2147483646; display: none; align-items: center; gap: 6px;
      padding: 6px 12px; min-height: 32px; border: 0; border-radius: 8px; cursor: pointer;
      background: #FF6B57; color: #18243B; box-shadow: 0 4px 12px rgba(24, 36, 59, 0.25);
      font: 600 13px/20px system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
      transition: background 120ms ease;
    }
    button.on { display: inline-flex; }
    button:hover { background: #FF7E6C; }
    button:active { background: #F2563F; }
    button:focus-visible { outline: 2px solid #18243B; outline-offset: 2px; }
    svg { width: 14px; height: 14px; }
    @media (prefers-color-scheme: dark) {
      button { box-shadow: 0 4px 12px rgba(0, 0, 0, 0.5); }
      button:focus-visible { outline-color: #3FBFA9; }
    }
    @media (prefers-reduced-motion: reduce) { button { transition: none; } }`;
  const shadowHost = document.createElement("gafira-clip-hover");
  const root = shadowHost.attachShadow({ mode: "closed" });
  const style = document.createElement("style");
  style.textContent = CSS;
  const button = document.createElement("button");
  button.type = "button";
  button.setAttribute("aria-label", t("hoverSaveLabel"));
  button.title = t("hoverSaveLabel");
  const icon = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  icon.setAttribute("viewBox", "0 0 16 16");
  icon.setAttribute("aria-hidden", "true");
  const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
  path.setAttribute("d", "M8 2v8M4.5 6.5 8 10l3.5-3.5M3 13h10");
  path.setAttribute("fill", "none");
  path.setAttribute("stroke", "currentColor");
  path.setAttribute("stroke-width", "1.8");
  path.setAttribute("stroke-linecap", "round");
  path.setAttribute("stroke-linejoin", "round");
  icon.append(path);
  const label = document.createElement("span");
  label.textContent = t("hoverSave");
  button.append(icon, label);
  root.append(style, button);

  let target = null;
  let hideTimer = null;

  function mount() {
    if (!shadowHost.isConnected) (document.body || document.documentElement).append(shadowHost);
  }

  function hide() {
    clearTimeout(hideTimer);
    button.classList.remove("on");
    target = null;
  }

  function place(element) {
    mount();
    const r = element.getBoundingClientRect();
    button.classList.add("on");
    const bw = button.offsetWidth || 90;
    const x = Math.min(Math.max(8, r.right - bw - 8), innerWidth - bw - 8);
    const y = Math.min(Math.max(8, r.top + 8), innerHeight - 40);
    button.style.left = `${x}px`;
    button.style.top = `${y}px`;
  }

  // ------------------------------------------------------------ candidates
  const big = (element) => {
    const r = element.getBoundingClientRect();
    const min = Number(options.minSize) || 120;
    return r.width >= min && r.height >= min;
  };

  function backgroundUrl(element) {
    const value = getComputedStyle(element).backgroundImage || "";
    const match = value.match(/url\(\s*(['"]?)(.*?)\1\s*\)/);
    return match ? match[2] : null;
  }

  function candidate(node) {
    if (!(node instanceof Element) || shadowHost.contains(node)) return null;
    const img = node.closest("img");
    if (img && big(img) && (img.currentSrc || img.src)) return img;
    let svg = node.closest("svg");
    while (svg && svg.parentElement && svg.parentElement.closest("svg")) svg = svg.parentElement.closest("svg");
    if (svg && big(svg)) return svg;
    const canvas = node.closest("canvas");
    if (canvas && big(canvas)) return canvas;
    let element = node;
    for (let depth = 0; element && depth < 4; depth++, element = element.parentElement) {
      if (backgroundUrl(element) && big(element)) return element;
    }
    return null;
  }

  function largest(img) {
    const abs = (u) => {
      try { return new URL(u, document.baseURI).href; } catch { return null; }
    };
    const parse = (set) => {
      const out = [];
      const re = /\s*([^\s]+)(?:\s+([\d.]+)([wx]))?\s*(?:,|$)/g;
      let m;
      while ((m = re.exec(set || "")) && m[0]) {
        const url = abs(m[1].replace(/,+$/, ""));
        if (url) out.push({ url, w: m[3] === "w" ? parseFloat(m[2]) : 0, x: m[3] === "x" ? parseFloat(m[2]) : m[3] ? 0 : 1 });
      }
      return out;
    };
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
    const shown = img.currentSrc || img.src;
    let best = { url: shown, score: img.naturalWidth || 1 };
    const byWidth = list.some((c) => c.w);
    for (const c of list) {
      const score = byWidth ? c.w : c.x * (img.naturalWidth || 1);
      if (score > best.score) best = { url: c.url, score };
    }
    return best.url;
  }

  function serializeSvg(svg) {
    const clone = svg.cloneNode(true);
    const r = svg.getBoundingClientRect();
    clone.setAttribute("xmlns", "http://www.w3.org/2000/svg");
    if (!clone.getAttribute("width")) clone.setAttribute("width", String(Math.round(r.width)));
    if (!clone.getAttribute("height")) clone.setAttribute("height", String(Math.round(r.height)));
    // currentColor follows the page's text colour.
    clone.style.color = getComputedStyle(svg).color;
    return new XMLSerializer().serializeToString(clone);
  }

  function itemFor(element) {
    const name = (element.getAttribute("alt") || element.getAttribute("aria-label") || "").trim().slice(0, 60);
    if (element instanceof HTMLImageElement) {
      return { type: "url", url: largest(element), name: name || undefined };
    }
    if (element instanceof SVGSVGElement) {
      return { type: "svg", text: serializeSvg(element), name: `${name || "svg"}.svg` };
    }
    if (element instanceof HTMLCanvasElement) {
      let dataUrl = null;
      try {
        dataUrl = element.toDataURL("image/png");
      } catch {
        dataUrl = null; // a canvas the site protects
      }
      return { type: "dataurl", dataUrl, name: `${name || chrome.i18n.getMessage("nameCanvas")}.png` };
    }
    const url = backgroundUrl(element);
    return { type: "url", url: new URL(url, document.baseURI).href };
  }

  // ----------------------------------------------------------------- events
  document.addEventListener(
    "mouseover",
    (event) => {
      if (!active()) return;
      if (shadowHost.contains(event.target)) {
        clearTimeout(hideTimer);
        return;
      }
      const found = candidate(event.target);
      if (found) {
        clearTimeout(hideTimer);
        target = found;
        place(found);
      } else if (target) {
        clearTimeout(hideTimer);
        hideTimer = setTimeout(hide, 250);
      }
    },
    { capture: true, passive: true },
  );
  addEventListener("scroll", () => target && place(target), { capture: true, passive: true });
  addEventListener("resize", hide, { passive: true });
  button.addEventListener("mouseenter", () => clearTimeout(hideTimer));
  button.addEventListener("mouseleave", () => {
    hideTimer = setTimeout(hide, 250);
  });
  button.addEventListener("keydown", (event) => {
    if (event.key === "Escape") hide();
  });
  button.addEventListener("click", (event) => {
    event.preventDefault();
    event.stopPropagation();
    if (!target) return;
    let item;
    try {
      item = itemFor(target);
    } catch {
      return;
    }
    hide();
    chrome.runtime.sendMessage({ type: "save-item", item }).catch(() => {});
  });
})();
