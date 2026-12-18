# Gafira Clip

Save what you find online to Gafira. *Guarda en Gafira lo que encuentres online.*

Gafira Clip is the Gafira extension for Chrome, Edge and Brave (Manifest V3). It saves images, SVG, PDF, 3D models (GLB, OBJ) and screen captures from the web straight into Gafira's Biblioteca. Spec 140; decision D-141.

## How it works

The extension hands each file to `gafira-bridge`, a small program that ships with Gafira. The browser starts it as a *native messaging host* (`com.gafira.clip`) and talks to it over its standard input and output. The bridge:

- checks the file by its content (PNG, JPEG, WebP, AVIF, SVG, PDF, GLB, OBJ; up to 45 MB);
- saves it under Gafira's data folder, in `clips/<YYYY-MM>/`, next to a `<file>.clip.json` with the page it came from;
- lists it in Biblioteca (SVG and PDF in «Diseños», models in «3D», the rest in «Imágenes»).

Gafira shows it in Biblioteca within a few seconds, even while it is open.

## Install

1. **Bridge** (once per user), after installing Gafira:

   ```sh
   gafira-bridge --install
   ```

   It registers the bridge with Google Chrome, Chromium, Microsoft Edge and Brave for the current user: a manifest in each browser's `NativeMessagingHosts` folder on Linux and macOS, keys under `HKCU` on Windows. `gafira-bridge --uninstall` takes it all out. From an AppImage, the bridge copies itself into the data folder first, since the AppImage's mount does not last.

   The manifest only lets the Gafira Clip extension in. For a copy with another ID (for example one installed from a store), add it: `gafira-bridge --install --extension-id <id>` (repeatable).

2. **Extension:**
   - From a build of this folder: open `chrome://extensions` (or `edge://extensions`, `brave://extensions`), turn on developer mode, choose «Load unpacked» and pick `apps/gafira-clip`. The `key` in `manifest.json` keeps its ID fixed, the same one the bridge expects.

3. Restart the browser if it was open. The popup shows «Conectado con Gafira» when the bridge answers.

## Use

- **Right click** an image: «Guardar imagen en Gafira» (the largest version in `srcset` or `<picture>`). On a link to a file: «Guardar enlace en Gafira». Anywhere: «Capturar pantalla visible» and «Capturar área seleccionada».
- **Shortcuts:** Alt+Shift+V captures the visible screen, Alt+Shift+A an area (change them at `chrome://extensions/shortcuts`). In area mode, drag to choose; Enter captures everything; Esc cancels.
- **Popup:** connection status, captures, «Escanear imágenes de la página» (images, inline SVG, canvases and CSS backgrounds in a grid, to save several at once), recent saves and settings.
- **«Guardar» on hover** (off by default): a button over images of at least the minimum size (120 px by default), except on the sites you block.
- GIF (first frame), BMP and ICO become PNG. Video is not supported yet; the extension says so.

## Permissions

| Permission | Why |
|---|---|
| `nativeMessaging` | To hand files to `gafira-bridge` on this computer. |
| `contextMenus` | The «Guardar en Gafira» and capture entries of the right-click menu. |
| `activeTab` | To read the image you right-clicked, or capture the tab, only after you act on it. |
| `scripting` | To find the largest version of an image, show the area overlay and the notices in the page, and register the hover button when you turn it on. |
| `storage` | Your settings and the list of recent saves, on this computer. |
| Optional: `https://*/*`, `http://*/*` | Asked only when needed: for the hover button, or to download an image from another site that does not allow it from the page. You can withdraw it at any time in the browser. |

The extension does not request access to every site at install time.

## Privacy

Everything stays on your computer. Gafira Clip sends nothing to the internet: no analytics, no accounts, no remote code. It reads only the page you act on, downloads only the files you choose, and passes them to `gafira-bridge`, which writes them to your disk. The bridge opens no network connection.

## Development

Plain JavaScript, no build step. Before committing: `node --check` on every `.js`, and every JSON file must parse (`package.sh` checks both). Strings live in `_locales/es` (default) and `_locales/en`. The bridge's tests run with `cargo test -p gafira-bridge`.

The private key behind the `key` in `manifest.json` is not in the repository. Losing it changes the extension's ID: the bridge would then need `--install --extension-id <new id>`.

Fonts: Inter (SIL Open Font License 1.1, `fonts/OFL.txt`).
