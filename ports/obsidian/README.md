# Arcubic for Obsidian

See the [theme README](../../README.md) for features, installation and font settings.

Build instructions, source details and regression checks live in the [Obsidian developer guide](../../docs/dev/obsidian.md). The wider design system is documented in the [Arcubic project guide](../../docs/dev/general.md).

Plugins can opt a native button into Arcubic's persistent toggle appearance:

```html
<button type="button" class="arc-toggle-button" data-state="on" aria-pressed="true">Pin</button>
```

Update `data-state` (`on` / `off`) and `aria-pressed` from the same application state.
For a disclosure such as Properties, use `aria-expanded` and `aria-controls` instead.
The theme supplies appearance; the plugin supplies behaviour. See the developer
guide for disclosure markup and colour overrides.
