// Gafira Clip area selection (spec 140): a full-page overlay in a closed
// Shadow DOM; drag to pick a rectangle, Enter for the whole screen, Esc to
// cancel. Resolves with the rectangle in viewport pixels once the overlay
// is gone from the screen, so the capture does not show it.
(() => {
  if (globalThis.gafiraClipSelectArea) return;
  const t = (key) => chrome.i18n.getMessage(key) || key;
  const CSS = `
    :host { all: initial; }
    .layer {
      position: fixed; inset: 0; z-index: 2147483647; cursor: crosshair;
      background: rgba(24, 36, 59, 0.35); outline: none;
    }
    .hint {
      position: fixed; top: 16px; left: 50%; transform: translateX(-50%);
      padding: 8px 16px; border-radius: 8px; background: #18243B; color: #FAFAF7;
      font: 500 14px/22px system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
      pointer-events: none; white-space: nowrap;
    }
    .box {
      position: fixed; border: 2px solid #FF6B57; background: rgba(250, 250, 247, 0.12);
      box-shadow: 0 0 0 1px #18243B; pointer-events: none; display: none;
    }`;

  globalThis.gafiraClipSelectArea = () =>
    new Promise((resolve) => {
      const host = document.createElement("gafira-clip-area");
      const root = host.attachShadow({ mode: "closed" });
      const style = document.createElement("style");
      style.textContent = CSS;
      const layer = document.createElement("div");
      layer.className = "layer";
      layer.tabIndex = 0;
      layer.setAttribute("role", "application");
      layer.setAttribute("aria-label", t("areaLabel"));
      const hint = document.createElement("div");
      hint.className = "hint";
      hint.textContent = t("areaHint");
      hint.setAttribute("aria-live", "polite");
      const box = document.createElement("div");
      box.className = "box";
      layer.append(hint, box);
      root.append(style, layer);
      document.documentElement.append(host);
      layer.focus({ preventScroll: true });

      let start = null;
      let rect = null;
      const viewport = { w: innerWidth, h: innerHeight };

      const finish = (result) => {
        removeEventListener("keydown", onKey, true);
        host.remove();
        // Two frames: the overlay is off the screen before the capture.
        requestAnimationFrame(() =>
          requestAnimationFrame(() => setTimeout(() => resolve(result), 30)),
        );
      };
      const onKey = (event) => {
        if (event.key === "Escape") {
          event.preventDefault();
          event.stopPropagation();
          finish(null);
        } else if (event.key === "Enter") {
          event.preventDefault();
          event.stopPropagation();
          finish({ full: true, viewport });
        }
      };
      addEventListener("keydown", onKey, true);

      layer.addEventListener("pointerdown", (event) => {
        if (event.button !== 0) return;
        start = { x: event.clientX, y: event.clientY };
        layer.setPointerCapture(event.pointerId);
        hint.style.display = "none";
      });
      layer.addEventListener("pointermove", (event) => {
        if (!start) return;
        const x = Math.min(start.x, event.clientX);
        const y = Math.min(start.y, event.clientY);
        const w = Math.abs(event.clientX - start.x);
        const h = Math.abs(event.clientY - start.y);
        rect = { x, y, w, h };
        Object.assign(box.style, { display: "block", left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px` });
      });
      layer.addEventListener("pointerup", () => {
        if (!start) return;
        start = null;
        if (!rect || rect.w < 4 || rect.h < 4) {
          rect = null;
          box.style.display = "none";
          hint.style.display = "";
          return;
        }
        finish({ ...rect, viewport });
      });
    });
})();
