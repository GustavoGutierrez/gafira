// Gafira Clip in-page notice (spec 140): «Guardando…», «Guardado en
// Gafira» or an error with «Reintentar», in a closed Shadow DOM so the page
// cannot restyle it. Loaded more than once without harm.
(() => {
  if (globalThis.gafiraClipToast) return;
  const t = (key, ...subs) => chrome.i18n.getMessage(key, subs.map(String)) || key;
  const CSS = `
    :host { all: initial; }
    .toast {
      position: fixed; right: 16px; bottom: 16px; z-index: 2147483647;
      display: flex; align-items: flex-start; gap: 12px; max-width: 360px;
      padding: 12px 12px 12px 16px; border-radius: 12px; box-sizing: border-box;
      font: 400 14px/22px system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
      background: #FFFFFF; color: #18243B; border: 1px solid #C3CADB;
      box-shadow: 0 8px 24px rgba(24, 36, 59, 0.18);
      transition: opacity 160ms ease, transform 160ms ease;
    }
    .toast[hidden] { display: none; }
    .toast.enter { opacity: 0; transform: translateY(8px); }
    .mark { flex: none; width: 10px; height: 10px; margin-top: 6px; border-radius: 50%; background: #C3CADB; }
    .saving .mark { background: #FF6B57; animation: pulse 900ms ease-in-out infinite alternate; }
    .saved .mark { background: #3FBFA9; }
    .error .mark { background: #B3261E; }
    .error { border-color: #B3261E; }
    .body { flex: 1; min-width: 0; }
    .title { font-weight: 600; }
    .text { color: #46526B; overflow-wrap: anywhere; }
    .actions { display: flex; gap: 8px; margin-top: 8px; }
    button {
      font: 600 13px/20px system-ui, -apple-system, "Segoe UI", Roboto, sans-serif;
      border: 0; border-radius: 8px; padding: 6px 12px; cursor: pointer;
      background: #FF6B57; color: #18243B; min-height: 32px;
    }
    button:hover { background: #FF7E6C; }
    button:focus-visible { outline: 2px solid #18243B; outline-offset: 2px; }
    .close {
      background: transparent; color: #46526B; padding: 0; width: 32px; height: 32px;
      font-size: 18px; line-height: 32px; flex: none;
    }
    .close:hover { background: #E7EAF2; }
    @keyframes pulse { from { opacity: 0.35; } to { opacity: 1; } }
    @media (prefers-color-scheme: dark) {
      .toast { background: #18243B; color: #FAFAF7; border-color: #33456A; box-shadow: 0 8px 24px rgba(0,0,0,0.45); }
      .text { color: #C3CADB; }
      .error { border-color: #FFB4AB; }
      .error .mark { background: #FFB4AB; }
      .close { color: #C3CADB; }
      .close:hover { background: #2A3C5E; }
      button:focus-visible { outline-color: #3FBFA9; }
    }
    @media (prefers-reduced-motion: reduce) {
      .toast { transition: none; }
      .saving .mark { animation: none; }
    }`;

  let host = null;
  let parts = null;
  let timer = null;

  function build() {
    host = document.createElement("gafira-clip-toast");
    const root = host.attachShadow({ mode: "closed" });
    const style = document.createElement("style");
    style.textContent = CSS;
    const box = document.createElement("div");
    box.className = "toast";
    box.hidden = true;
    const mark = document.createElement("span");
    mark.className = "mark";
    mark.setAttribute("aria-hidden", "true");
    const body = document.createElement("div");
    body.className = "body";
    const title = document.createElement("div");
    title.className = "title";
    const text = document.createElement("div");
    text.className = "text";
    const actions = document.createElement("div");
    actions.className = "actions";
    const retry = document.createElement("button");
    retry.type = "button";
    retry.textContent = t("toastRetry");
    actions.append(retry);
    body.append(title, text, actions);
    const close = document.createElement("button");
    close.type = "button";
    close.className = "close";
    close.textContent = "×";
    close.setAttribute("aria-label", t("toastClose"));
    close.addEventListener("click", hide);
    box.append(mark, body, close);
    box.addEventListener("keydown", (event) => {
      if (event.key === "Escape") hide();
    });
    root.append(style, box);
    (document.body || document.documentElement).append(host);
    parts = { box, title, text, actions, retry };
  }

  function hide() {
    clearTimeout(timer);
    if (parts) parts.box.hidden = true;
  }

  globalThis.gafiraClipToast = (state) => {
    if (!state || state.status === "hide") return hide();
    if (!host || !host.isConnected) build();
    clearTimeout(timer);
    const { box, title, text, actions, retry } = parts;
    const wasHidden = box.hidden;
    box.className = `toast ${state.status}`;
    box.setAttribute("role", state.status === "error" ? "alert" : "status");
    box.setAttribute("aria-live", state.status === "error" ? "assertive" : "polite");
    if (state.status === "saving") {
      title.textContent = state.text || t("toastSaving");
      text.textContent = "";
    } else if (state.status === "saved") {
      title.textContent = state.title || t("toastSaved");
      text.textContent = state.name ? t("toastSavedDetail", state.name) : "";
    } else {
      title.textContent = state.title || t("toastFailed");
      text.textContent = state.text || "";
    }
    text.hidden = !text.textContent;
    actions.hidden = !(state.status === "error" && state.retryId);
    retry.onclick = () => {
      chrome.runtime.sendMessage({ type: "retry", id: state.retryId }).catch(() => {});
    };
    box.hidden = false;
    if (wasHidden) {
      box.classList.add("enter");
      requestAnimationFrame(() => box.classList.remove("enter"));
    }
    if (state.status === "error" && state.retryId) retry.focus({ preventScroll: true });
    if (state.status === "saved") timer = setTimeout(hide, 3500);
  };
})();
