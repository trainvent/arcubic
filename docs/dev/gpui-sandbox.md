# Native GPUI sandbox

The sandbox is an example in the existing `arcubic-gpui` crate, at `ports/gpui/rust/examples/sandbox.rs`. It uses the same generated theme and reusable Arcubic buttons and indicators as the native port. GPUI Kit owns input, selection, focus, keyboard interaction and overlays; the sandbox owns the controlled example state. No additional repository or library API is needed.

## Commands

Run `npm ci` once, then use:

```sh
npm run dev:gpui
npm run test:gpui
npm run screenshot:gpui
```

Each command rebuilds the GPUI theme from the shared Arcubic sources. `dev:gpui` opens the native workbench. `test:gpui` runs the library, component, indicator-preview and sandbox tests. `screenshot:gpui` runs those tests first, then renders the workbench in light and dark mode and updates the images used by the website.

The native application needs a Rust toolchain, the GPUI Kit native build dependencies for your platform, and a working desktop session. Native screenshot rendering is supported on Linux and macOS; Linux needs a working Vulkan/WGPU adapter, including a software adapter such as Mesa lavapipe. Windows has no supported GPUI headless renderer for this capture path. Missing rendering support fails the command rather than generating substitute images.

## Workbench

The toolbar switches between Arcubic and the standard GPUI Kit theme and between light and dark appearances. The fields retain their values while the theme changes. The example includes:

- Editable project name, save result, reset, disabled actions and a dismissible information dialog.
- Native GPUI Kit checkbox, switch and radio controls with the current Arcubic theme.
- A keyboard-accessible slider connected to compact and bar progress.
- Arcubic spinner and refresh artwork, a loading simulation and reduced-motion control.

Save updates only the preview's retained state; it does not write a project or contact a service. Loading simulation disables save and changes the progress treatment. A blank name also prevents save. Reset restores the example values.

The tests exercise typing, save/reset results, empty and busy submissions, pointer and keyboard activation, disabled controls, measured progress, theme comparison, dialog dismissal, containment at the 760 × 560 logical-pixel minimum window size, and keyboard access with a larger base font. The toolbar stays fixed while the content scrolls to reveal the focused control. The existing component tests cover button keyboard semantics and reduced-motion progress accessibility.

## Reproducible captures and storage

All three commands share `node_modules/.cache/arcubic-gpui-target`. Set `ARCUBIC_GPUI_TARGET_DIR` or `CARGO_TARGET_DIR` to use another shared build directory; the sandbox-specific variable takes precedence. Cargo's global dependency cache is reused. Builds default to two jobs; `CARGO_BUILD_JOBS` overrides this. The first compilation takes several minutes; later runs reuse the same artifacts. In the initial Linux validation, the shared target directory occupied approximately 5.2 GB after compilation, tests and Clippy; this is a measured example, not a storage limit.

The runner supplies the repository's Chakra Petch and Geist Mono font files from the installed Fontsource packages. It does not install fonts or change desktop preferences. Direct Cargo invocation can use the same fonts through the path-list environment variable `ARCUBIC_GPUI_FONTS`, or fall back to fonts already installed on the system.

The screenshot branch renders the actual production view with the native GPUI renderer and built-in assets, with reduced motion enabled and a 1000 × 560 logical-pixel window. The renderer determines physical image scale. Both captures are written to a temporary directory, validated as PNG images, and copied into the repository only after both succeed:

- `ports/gpui/screenshots/sandbox-light.png`
- `ports/gpui/screenshots/sandbox-dark.png`

The temporary directory is removed afterward. A failed test or renderer leaves the previous website images intact. Review both captures and run `npm run build` before committing. The existing indicator-only preview and its screenshots remain available for focused motion work.
