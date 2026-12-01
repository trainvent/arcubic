# @trainvent/arcubic

React 19 components, CSS tokens and bundled OFL fonts.

Install from the public npm registry:

```sh
npm install --save-exact @trainvent/arcubic
```

Commit package.json and package-lock.json together. The exact version keeps deployments reproducible; Dependabot can propose new releases in a PR without manually editing either file.

Import the stylesheet once in your application layout:

```tsx
import '@trainvent/arcubic/styles.css';
```

Use the components inside a theme. In Next.js, this provider component is a client component:

```tsx
'use client';

import { Theme, Button } from '@trainvent/arcubic';

export default function Example() {
  return <Theme appearance="dark"><Button>Get started</Button></Theme>;
}
```

In Next.js, render Theme inside a client provider. The package has a `use client` boundary and includes TypeScript declarations. Theme supplies the Arcubic classes, teal accent, gray neutrals, square geometry and an overlay host for themed portals. Set `appearance` to `light` or `dark`; persistence belongs to the application.

Build with `npm run build:react` or create an installable archive with `npm run pack:react` from the repository root (Node 24). The package version follows the root version. `npm run package:release` includes the React archive with the other theme artifacts. Pushing a numeric version tag matching package.json publishes to npm through `.github/workflows/publish-npm.yml` and creates companion downloads through `.github/workflows/release.yml`.

See the [maintainer release guide](https://github.com/trainvent/arcubic/blob/main/docs/npm-publishing.md) for the configured publishing workflow. GitHub release archives remain an alternative download format; consumers do not need their URLs for normal npm installation.

`styles.css` includes Radix base styles, tokens, components and local fonts. `tokens.css` and `fonts.css` are separate exports for applications needing only those layers. Chakra Petch is the interface font, Lora the reading font, and Geist Mono the code font. Font licenses ship beside the font files.

## Toggle button

`ToggleButton` uses a quiet neutral face when off and a persistent primary fill
when on. It forwards its button ref and supports the existing Button options,
including sizes, disabled and loading states. It always renders a native button;
`asChild` is not supported. Its state determines the fill regardless of `variant`.

The application owns the state:

```tsx
import { useState } from 'react';
import { ToggleButton } from '@trainvent/arcubic';

function PinButton() {
  const [pressed, setPressed] = useState(false);
  return <ToggleButton pressed={pressed} onPressedChange={setPressed}>Pin</ToggleButton>;
}
```

For a disclosure, use `expanded` / `onExpandedChange` with a stable controlled
region ID. This supplies `aria-expanded` instead of `aria-pressed`:

```tsx
function Properties() {
  const [expanded, setExpanded] = useState(false);
  return <>
    <ToggleButton expanded={expanded} onExpandedChange={setExpanded}
                  aria-controls="training-properties">Properties</ToggleButton>
    <div id="training-properties" hidden={!expanded}>Training properties</div>
  </>;
}
```

Use a unique region ID for each mounted disclosure (React's `useId` can supply
one). Keep toggle labels stable; icon-only buttons need an accessible name via
`aria-label` or `aria-labelledby`. Ordinary `onClick` handlers run first and can
cancel the state-change request with `event.preventDefault()`. The component
never stores state and does not request changes while disabled or loading.

Interactive examples are in **Components → Toggle buttons**, searchable as
`ToggleButton` or `Properties`.

Maintainer checks: `npm run test:react` builds the package and validates consumer
types. With the preview server running, `npm run test:react:browser` checks the
component collection and the package fixture. Pass a different preview URL after
`--` when the server uses another port. Browser checks require user authorization.

## Dropdowns

`Select` and `NativeSelect` share recessed field styling, quiet selected rows,
accent checkmarks and distinct hover/focus feedback. `NativeSelect` remains an
actual HTML select with its existing props and forwarded ref. Supporting browsers
also receive a themed native popup; older browsers keep their platform popup.

For an anchored themed popup, use `Select.Content position="popper" align="start"`.
The catalogue demonstrates this configuration. Existing positioning options and
component APIs remain available.
