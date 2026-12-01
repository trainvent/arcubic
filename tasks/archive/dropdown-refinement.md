# Dropdown refinement

Status: complete — 1 December 2026.

The user selected the recessed-field direction from three rough options, then
approved extending the verified native web example to Sports and the themed Select.

## Result

- Native and themed web selects use recessed neutral fields, taller popup rows,
  quiet selection surfaces with accent checkmarks, and distinct hover/focus edges.
- Native pickers use guarded `appearance: base-select` styling, preserving native
  form values, change events and keyboard behaviour. Older hosts retain their
  platform picker. Menus prefer below-field placement, with viewport flip fallbacks.
- Obsidian single-selects use the same treatment through the adapter's own colour
  and depth roles. No Sports source, API, saved range format or personal vault changed.
- The catalogue's native appearance control now shares state with the application
  header. System appearance follows media-query changes; explicit choices override it.
  The existing Web theme appearance buttons use the same state owner.
- Existing public component contracts and Select positioning options are preserved.
  Catalogue examples opt into anchored popper positioning explicitly.

## Diagnosis

The original native demo updated a local selection value but never applied it to
its theme. A browser repro selected Light and failed with `{value: "light", light:
false}`. The final regression checks that selecting a value changes the actual
preview appearance, and that header and system appearance changes remain synchronized.

## Verification

- `npm run test:selects:browser -- http://localhost:5175`: native and themed selection,
  Home/End/Enter/Space, disabled options, Escape/focus return, system changes and
  narrow/wide geometry in both appearances.
- `npm run test:obsidian:selects -- --native-css /tmp/arcubic-native.css --plugin-css /home/leonmarq/Code/obsidian-sports-plugin/styles.css`:
  eight host/plugin-cascade/mode/viewport contexts; native selection/change events,
  disabled options, readable labels and focus return.
- Both live Sports sandbox vaults: opened the actual native picker in light/dark,
  inspected row geometry and screenshots, exercised range redraws with saves
  suppressed, and restored original ranges and appearances.
- React package build/consumer type checks, main preview build, palette/Obsidian
  regression suite and existing React toggle browser checks passed. Obsidian lint
  has only the five previously documented warnings.
- Final screenshots inspected after opening animations settled; native arrow
  alignment and themed-menu typography were refined before completion.

No push or release was performed.
