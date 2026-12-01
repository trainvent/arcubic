# Collapsible note properties

Status: planned. User requested moving this feature out of Sports and into Arcubic on 2026-12-01.

## Goal

Collapse note properties by default across Obsidian notes. Keep a compact Properties disclosure that uses the theme's primary teal treatment while open and a quiet treatment while closed. Offer a theme setting to disable this behavior for people using Obsidian's normal display or another solution.

## Implementation

- Inspect Obsidian's native properties header, collapse state and accessibility first. An Obsidian theme ships CSS: use supported native disclosure behavior rather than assuming CSS can inject a working button or persist application state. If native behavior cannot support the requested default, document the limitation and present a feasible alternative before implementation.
- Reuse Arcubic's Toggle button visual roles for the open/closed state. Preserve native keyboard operation, focus and disclosure semantics; state must be conveyed beyond colour.
- Add the opt-out through the theme's existing settings mechanism. Disabling restores ordinary Properties behavior without leftover hiding rules. Do not add a Sports-specific setting or require Sports markup, IDs or JavaScript.
- Keep Reading View and Live Preview consistent. Leave raw Source YAML editable, metadata errors visible and the separate Properties sidebar unaffected. Check embedded notes deliberately.
- Keep user notes, frontmatter and Obsidian's global preferences unchanged. Document the option in the theme guide; keep explanatory text out of note views.

## Verification

Check collapsed/open states, teal active styling, keyboard access, note navigation, view changes and late rendering. Check light/dark themes, colour overrides, opt-out, other Properties customizations, raw Source and malformed metadata. Verify ordinary notes and Sports notes alike, including operation with Sports disabled. Run the existing Obsidian theme build, lint and relevant regression checks. Commit the completed implementation and archive this task; publishing is separate.

## Handoff

Sports no longer provides Properties controls or hiding styles. Its former Analytics-only and plugin-wide implementations have both been removed, including their setting. The existing generic Arcubic Toggle button remains reusable. Historical Sports-adoption evidence in `tasks/archive/toggle-button.md` describes an earlier integration, not the current implementation.
