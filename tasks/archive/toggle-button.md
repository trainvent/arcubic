# Toggle button

Status: complete — 1 December 2026. The user approved the public CSS hooks and
agent-run browser verification. Implemented the Obsidian adapter and Sports
adoption; the React wrapper was subsequently completed in `tasks/archive/toggle-button-react.md`.

## Completion evidence

- Added opt-in neutral off / solid-primary on styling using existing colour and
  depth roles; regenerated the Obsidian distribution through its build script.
- Added an interactive fixture and browser checks covering light/dark modes,
  native CSS, both Sports stylesheet orders, primary overrides, reduced motion,
  mouse/keyboard activation, focus, disabled controls and disclosure semantics.
- Sports derives `data-state`, `aria-expanded` and stable `aria-controls` targets
  from actual view visibility. Scoped observers handle controls and regions
  attached after rendering, and disconnect on view close/plugin unload.
- Removed Sports' local primary-fill override; its native-theme fallback uses
  inset borders and semibold text while retaining native colours.
- Verified both Sports language sandboxes in Reading View and Live Preview,
  including initial state, range redraws and note navigation; restored their
  original notes, modes and Properties visibility. Background preview frames
  were explicitly flushed by the native test driver before visual assertions.
- Passed the Obsidian build, lint (five previously documented warnings), native
  unit checks, 16 toggle browser contexts and 728 existing colour checks. Sports
  passed build, changed-file lint/type checks and all 394 regression tests.
- Documented usage in `docs/dev/obsidian.md`, `ports/obsidian/README.md` and Sports'
  Analytics developer guide. No release or push was performed.

The original implementation brief follows for context.

## Goal

Provide a reusable Arcubic **Toggle button** whose persistent state is visible:

- **Off:** quiet, unfilled by the primary accent.
- **On:** filled with the primary accent (teal by default), with readable contrast
  text. The fill remains after pointer release, hover exit and focus changes.

First consumer: Sports' Analytics **Properties** button. It is on while the
properties are visible, and off while they are hidden. The application owns the
state; the theme owns its appearance.

## Existing foundation

- `ports/obsidian/src/theme.css` already styles persistent selected buttons through
  `aria-pressed="true"` and selected/active classes. That selection uses a subtle
  primary surface; the new Toggle button needs an explicit full-primary on state.
- Reuse Arcubic's button geometry, depth, focus, disabled treatment and semantic
  colour roles. Inspect shared styles before introducing new tokens.
- `src/components/LoadingButton.tsx` provides the React Button/IconButton wrappers;
  public exports are in `src/components/index.ts`. The web component styling lives
  in `src/components/arcubic.css`.
- Sports currently implements this locally in
  `/home/leonmarq/Code/obsidian-sports-plugin/styles.css`, using the actual
  properties-open view class and Obsidian's `--interactive-accent` /
  `--text-on-accent`. Its control is in `src/ui/analytics-header.ts`.

## Proposed contract

Confirm the exact public hooks before implementing them. Proposed naming:

- Component: `ToggleButton`.
- Opt-in CSS class: `arc-toggle-button`.
- Visual state: `data-state="on"` / `data-state="off"`.

A dedicated class keeps the new treatment from recolouring every active button,
menu opener, tab or disclosure in Obsidian. Existing selected controls keep their
current styling unless explicitly opted in.

Use native button behaviour. For a toggle action expose `aria-pressed`; for a
Properties disclosure expose `aria-expanded` and an appropriate `aria-controls`
target. Do not assign switch semantics or add `aria-pressed` just to obtain a
colour. Derive the visual hook and the appropriate ARIA value from the same
application state in one update function; neither may become an independent flag.
The theme supplies no click handler and stores no application state.

## Implementation order

1. **Obsidian pilot:** add the opt-in Toggle button styles to
   `ports/obsidian/src/theme.css`. Use the adapter's existing primary and
   contrast-foreground roles, with existing tactile geometry. Do not hand-edit
   generated root `theme.css`.
2. Add fixture examples for off/on, hovered, keyboard-focused and disabled
   controls in both light and dark modes. Include a disclosure example matching
   the Sports Properties use case. Keep persistent on, transient press, hover and
   focus visually distinct. A disabled on button still conveys that it is on.
3. Build and verify the Obsidian pilot before extending other adapters. If a
   remaining visual detail is open, show rough alternatives in the fixture before
   polishing it; keep the already agreed name and primary-filled on state.
4. Document the hook, ownership of state and accessible markup in
   `docs/dev/obsidian.md`, plus a short usage example in the Obsidian port guide.
   Add shared design guidance to `docs/dev/general.md` only where it applies to
   other adapters.
5. **Sports adoption:** after the theme contract works, update
   `src/ui/analytics-header.ts` in the Sports repository to derive the theme hook
   and ARIA state together from actual properties visibility. Check initial
   rendering, switching Reading View / Live Preview, range redraws and note
   navigation. Use a stable controlled-region ID if adding `aria-controls`.
6. Remove Sports' local active-fill override once the theme supplies it. Preserve
   its layout styles. Define the non-Arcubic fallback deliberately: the button
   must remain usable and semantically correct when Arcubic is not selected.
   Avoid another competing palette or duplicate state implementation.

## Follow-up adapters

After the Obsidian pilot is validated, scope the React wrapper as a separate
increment: reuse existing Button styling and provide a controlled state API,
forwarded ref, disabled behaviour and accessible icon-only usage. A disclosure
variant must retain `aria-expanded` semantics. Export the component/types, update
package docs and add examples to the existing component preview.

Use the pilot workflow before undertaking additional adapter implementations.
This task does not require adding Flutter, GPUI, terminal or VS Code controls.
Do not replace Arcubic's existing triangle Switch; it has a separate role.

## Verification and completion

- Check off/on in light and dark modes, including primary-colour overrides,
  contrast, hover exit, mouse release, focus changes, disabled states, Enter/Space
  activation and reduced motion. State must never be communicated by colour alone:
  the correct ARIA state remains available, with an appropriate visible fill/depth.
- Run `npm run build:obsidian`, `npm run lint:obsidian` and
  `npm run test:obsidian` for the native adapter. Use relevant palette tests if
  shared colour roles change. For a later React increment, run its build/export
  checks and the main preview build.
- Inspect the Properties integration in both Sports sandbox vaults, in Reading
  View and Live Preview, and restore the user's initial visibility state.
- Browser preview/testing requires the user's explicit choice before opening or
  controlling a page. Native Obsidian CLI checks can follow the existing workflow.
- This plan is not approval for stored-data migrations, package API publication,
  installation into a personal vault, pushing or releasing. Present any required
  concrete API/data changes for approval at implementation time.
- Commit coherent working changes to main. Archive this task when the planned
  Obsidian component and Sports adoption are complete; track optional adapters
  separately.
