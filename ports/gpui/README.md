# Arcubic for GPUI Kit

`arcubic.json` is a GPUI Kit theme set with Arcubic Light and Arcubic Dark, generated with `npm run build:gpui` from the shared palette. Load it with GPUI Kit's theme config (`ThemeSet` / `ThemeConfig`) and apply the variant that matches the window's mode.

The theme names its fonts but doesn't ship them: embed Chakra Petch (interface) and Geist Mono (code) in the app, for example with `add_fonts`. Both are under the SIL Open Font License; the TTFs are on Google Fonts.

Solid colours (primary, danger, warning, success, info) use the lightest step of their family whose text reaches 4.5:1, so they can differ between light and dark. The build fails when a main text pair drops below that.

Corners are square (`radius` 0), as everywhere in Arcubic, and the base font size is the UI size (13px).

Each theme also has an `arcubic` section with what GPUI Kit's format can't hold; GPUI Kit ignores it, apps that know Arcubic read it:

- `type` and `leading`: the caption, UI, body and heading sizes and line heights.
- `border`: the border width.
- `text`: the text roles (`title`, `section`, `detail`, `active`, `secondary`, `link`, …).
- `bevel`: the raised controls' face and edge colours (`face`, `high`, `low`, and `accent_high`/`accent_low` for primary buttons). Raised buttons draw `high` on the top and left edge and `low` on the bottom and right; pressed, the edges swap.
- `switch`: the triangle switch, with its height, ratios of that height, and the off and on colours (rim gradient high → mid → low, chamber top → bottom, triangle light → dark). The bevel roles come from `bevel` in `src/core/design.ts`.
- `loader`: the triangle fuse. `route` is the triangle's polyline as flat x, y pairs inside `view_box` (x, y, width, height); a dash of `fuse_ratio` of the route's length, `stroke_width` wide with round ends, travels along it once every `duration` seconds. Draw it in the colour of whatever it replaces, never draw the route itself, and freeze the initial dash under reduced motion.

- `fuse_progress`: the determinate triangle's view box, stroke, burning-end length, colors and shared stepped sizzle keyframes. Its route is `loader.route`; draw from the start to the measured percentage, with no sizzle at 0 or 100%.
- `refresh`: the existing sync SVG route, arrow polygon, dash ratio, stroke and duration. It includes the enclosing circle; reduced motion freezes the initial dash and its leading arrow, as in the React sync control.
- `progress_bar`: the existing square inset track's background and border roles. Use the standard progress color for the fill and preserve the application's measured value and direction.

These are artwork tokens, not serialized Rust callbacks. The reusable `rust/` crate builds loading, progress (compact/bar), refresh and buttons on unmodified GPUI Kit Base and reads these exported values. Applications choose the theme variant in their own UI layer; no ThemeRegistry renderer hooks are required. See [the Rust component guide](rust/README.md).

The GPUI release download includes both this export and the Rust source. Native preview screenshots: [Arcubic light](screenshots/theme-indicator-light.png), [Arcubic dark](screenshots/theme-indicator-dark.png), [standard light](screenshots/theme-indicator-standard-light.png), [standard dark](screenshots/theme-indicator-standard-dark.png).

The repository also includes a native component workbench: `npm run dev:gpui`, `npm run test:gpui` and `npm run screenshot:gpui`. Its [light](screenshots/sandbox-light.png) and [dark](screenshots/sandbox-dark.png) captures are used by the website. See the [sandbox guide](https://github.com/trainvent/arcubic/blob/main/docs/dev/gpui-sandbox.md).
