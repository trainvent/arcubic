# Arcubic GPUI components

Application-owned loading, compact/bar progress, refresh and buttons, built on unmodified GPUI Kit Base. Theme artwork and tokens come from the shared Arcubic export. No ThemeRegistry renderer hooks or GPUI Kit fork are used.

Use the component crate from this release in your app:

```toml
[dependencies]
arcubic-gpui = { git = "https://github.com/trainvent/arcubic", tag = "0.8.0" }
```

Alternatively, extract the GPUI release archive and use its `Arcubic/rust` directory as a path dependency. The component crate has its own version, currently 0.1.0; Arcubic's overall release is 0.8.0.

```rust,ignore
let theme = arcubic_gpui::Theme::bundled().remove(0);
arcubic_gpui::Spinner::new(theme.clone());
arcubic_gpui::Progress::new("download", theme.clone()).value(50.).bar();
arcubic_gpui::RefreshIndicator::new(theme.clone());
arcubic_gpui::Button::new("save", theme).label("Save").loading(true);
```

Choose the theme variant in the application and pass it to the components. Each indicator is independently usable; applications may put them behind a shared UI facade. Progress values are real percentages, with `loading(true)` selecting indeterminate work. Base owns button activation/focus and numeric progress accessibility; Arcubic owns artwork and motion. Reduced motion freezes the initial spinner/refresh tracer and preserves measured progress updates.

This crate, its integration checks and documentation were created with AI assistance from OpenAI; the artwork comes from the existing Arcubic theme.


Run the native preview with `cargo run --manifest-path ports/gpui/rust/Cargo.toml --example preview`. The dropdown and sun/moon control switch themes and appearance in the same window. Add `-- --screenshots /tmp/arcubic-gpui-preview` to export light/dark captures of both component styles.

Run the behavior checks with `cargo test --manifest-path ports/gpui/rust/Cargo.toml --tests`, and the preview interaction check with `cargo test --manifest-path ports/gpui/rust/Cargo.toml --example preview`.

## Component sandbox

From the repository root, `npm run dev:gpui` opens the native component workbench. Use `npm run test:gpui` for its UI integration tests and `npm run screenshot:gpui` to test and regenerate both website captures. All three commands share one Cargo build directory and load the repository's interface and code fonts without installing them. See the [sandbox guide](https://github.com/trainvent/arcubic/blob/main/docs/dev/gpui-sandbox.md) for platform requirements, isolation and capture details.

For direct Cargo use, the workbench is `--example sandbox`; its `--screenshots OUTPUT_DIRECTORY` option renders light and dark captures. The indicator-only `preview` example remains available separately.
