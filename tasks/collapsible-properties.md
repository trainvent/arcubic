# Collapsible note properties

Status: planned. User requested moving this feature out of Sports and into Arcubic on 2026-12-01.

## Goal

If feasible within an Obsidian theme, start the native Properties section collapsed across notes. Keep its existing heading and arrow available so users can expand, view and edit properties normally. Do not add a custom button or teal active treatment. Retain a theme opt-out for people using another solution.

## Implementation

- Inspect Obsidian's native properties header and collapse state first. Establish whether the theme can reliably set an initially collapsed state while preserving native expansion. An Obsidian theme ships CSS; do not assume it can set application state. If the requested default is not feasible, record the limitation rather than replacing it with hidden properties, a custom control or a Sports implementation.
- Preserve the native disclosure, keyboard operation and focus. Apply only the initial default; do not force the section closed again after the user expands it. Keep Obsidian's Properties in document set to Visible: Hidden removes access to the section and does not satisfy this task.
- Add the opt-out through the theme's existing settings mechanism. Disabling restores ordinary Properties behavior without leftover hiding rules. Do not add a Sports-specific setting or require Sports markup, IDs or JavaScript.
- Keep Reading View and Live Preview consistent. Leave raw Source YAML editable, metadata errors visible and the separate Properties sidebar unaffected. Check embedded notes deliberately.
- Keep user notes, frontmatter and Obsidian's global preferences unchanged. Document the option in the theme guide; keep explanatory text out of note views.

## Verification

Check initial collapse, native expansion and editing, keyboard access, note navigation, view changes and late rendering. Ensure an expanded section stays usable. Check light/dark themes, opt-out, other Properties customizations, raw Source and malformed metadata. Verify ordinary notes and Sports notes alike, including operation with Sports disabled. Run the existing Obsidian theme build, lint and relevant regression checks. Commit the completed implementation and archive this task; publishing is separate.

## Handoff

Sports no longer provides Properties controls or hiding styles. Its former Analytics-only and plugin-wide implementations have both been removed, including their setting. Historical Sports-adoption evidence in `tasks/archive/toggle-button.md` describes an earlier integration, not the current implementation.
