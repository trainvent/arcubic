# VS Code screenshot capture

Run `npm run screenshot:vscode` to rebuild the VS Code theme and refresh the light and dark screenshots used by the Interface page.

The command needs Node 24+, dependencies installed with `npm ci`, the official `code` CLI with `serve-web`, and Google Chrome. It runs Chrome headlessly in a separate process, without opening tabs in your everyday browser. Override `VSCODE_BIN` or `CHROME_BIN` if those executables are elsewhere.

The first run downloads the VS Code web server matching the installed CLI's commit. Later runs reuse `node_modules/.cache/arcubic-vscode`; override `ARCUBIC_VSCODE_CACHE` to choose another cache directory. Network access is needed for the initial download. The command prints the VS Code commit, Chrome version and viewport so changes can be traced to their environment.

Each run creates a temporary VS Code profile and a small workspace containing copies of `src/core/design.ts` and `src/core/text-colors.ts`. It loads the current `ports/vscode/themes` color definitions as a theme-only extension in the private server cache. It then loads the generated `arcubic-vscode.css` and bundled Chakra Petch and Geist Mono fonts into the isolated workbench, showing the optional Arcubic interface treatment as well as its colors. The desktop extension entry point is not run, and no editor installation is patched. Personal VS Code profiles, extensions, settings and browser sessions are not used.

Playwright opens two example files and selects Arcubic Dark and Arcubic Light. Before capturing each appearance it checks that the editor is visible, the Arcubic theme is active, and both its background and keyword colors match the generated theme. It also checks the interface font, square surface geometry, beveled inactive tabs and expanded-folder markers against the Arcubic stylesheet. The viewport is fixed at 1440 × 900, with an English interface and reduced motion. Banners and the theme picker are dismissed before capture.

Only after both captures succeed are these website assets replaced:

- `ports/vscode/screenshots/arcubic-dark.png`
- `ports/vscode/screenshots/arcubic-light.png`

A failed capture preserves the previous pair. The browser, temporary server process group and temporary profile are cleaned up on completion, failure or interruption. The downloaded server cache remains for the next run. Inspect both images before committing, then run `npm run build` to verify their inclusion in the site. Screenshot capture does not publish the site; the usual Pages workflow publishes committed images from `main`.
