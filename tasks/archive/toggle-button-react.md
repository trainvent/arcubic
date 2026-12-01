# React Toggle button

Status: complete — 1 December 2026. The user requested the missing component in
Components and approved the controlled API, shared solid-label contrast correction
and declaration-build repair. See [the Obsidian task](toggle-button.md) for the
native adapter and Sports adoption.

## Implementation

- Exported `ToggleButton` and `ToggleButtonProps`, reusing the Button wrapper with
  controlled action (`pressed` / `onPressedChange`) or disclosure (`expanded` /
  `onExpandedChange`, required `aria-controls`) semantics and a forwarded ref.
- Added persistent neutral off / solid-primary on styling, retaining button
  geometry, focus, disabled and loading behaviour. The component owns no state.
- Added the searchable **Toggle buttons** collection with interactive action,
  icon-only and Properties examples, plus disabled off/on examples.
- Documented usage, application state ownership and accessible markup in the React
  package guide. Added browser fixtures and checks for keyboard input, persistent
  fill, refs, controlled state, click cancellation, disabled/loading states, sizes
  and disclosure semantics across both modes and all three accents.
- Corrected shared solid-label foregrounds to meet 4.5:1 contrast, including native
  Radix palettes, and regenerated the shared token stylesheet. Added palette
  regression coverage for native and custom seeds.
- Added the declaration entry point at the package's advertised `dist/index.d.ts`.
  Type fixtures check package imports, forwarded refs, required disclosure targets
  and mutually exclusive controlled states.

## Verification

Passed the React package and main preview builds, declaration/consumer type checks,
package dry-run contents, palette/Obsidian regression suite and browser checks.
Regenerated all theme outputs; only the shared web token values changed.
No package publication, push or release was performed.
