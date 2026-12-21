# dx-docs-kit

Shared Dioxus 0.8 documentation design system used across `dioxus-ui`, `dioxus-charts`, `vlc-ui`, and companion Rust/Dioxus crates.

## Features
- Verbatim `dioxus-ui` stylesheets (`main.css`, `linear-shell.css`, `hero.css`) bundled via Dioxus `asset!()`.
- Zero `document::eval` — pure reactive Dioxus 0.8 `data-theme` (`dark` / `light`) and `data-accent` (`ocean` / `neutral` / `emerald` / `rose`).
- 3-column `DocsShell`: 54px translucent navbar, 256px filterable left sidebar with left accent indicator, mobile nav drawer, and 244px right rail (`ON THIS PAGE`, `QUICK INSTALL`, `LIBRARY SNAPSHOT`).
- GPUI-style `PreviewWindow` chrome (`DEMO` / `CODE` tabs, `Reset`, `Expand` / `Escape` fullscreen zoom, dotted grid backdrop).
- Source-grounded API reference primitives (`DocHeader`, `CodeBlock`, `PropsTable`, `PartsTable`, `TokensTable`, `KeyTable`).

## Usage

```toml
[dependencies]
dx-docs-kit = { git = "https://github.com/iamAhsanMalik/dx-docs-kit", branch = "main" }
```
"# docs-kit" 
