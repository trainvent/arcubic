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
