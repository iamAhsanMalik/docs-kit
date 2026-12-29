# Contributing to `dx-docs-kit`

Thank you for contributing to `dx-docs-kit`.

## Prerequisites

- **Rust**: Edition `2024` (stable toolchain)
- **WASM target**: `rustup target add wasm32-unknown-unknown`
- **Dioxus CLI** (for the `preview` app): `dioxus-cli 0.7.9`
- **Node.js LTS** (optional, for Playwright E2E, CSS isolation, and Axe accessibility tests)

## Repository Layout

- `src/`: `dx-docs-kit` library crate — `DocsShell`, `PreviewWindow`, `DemoControlGroup`, `LandingHero`, editorial docs primitives, tables, and typed `web-sys` browser helpers.
- `assets/`: Conflict-free layered CSS (`kit-bridge.css`, `kit-extensions.css`, `kit-loader.css`) and optional theme stylesheets.
- `crates/dx-docs-md`: Markdown-to-docs compiler and static documentation utilities.
- `preview/`: Live documentation & showcase app deployed to GitHub Pages.
- `playwright/`: End-to-end, CSS isolation, mobile sheet, and WCAG 2.1 AA Axe accessibility tests.

## Verification Checklist

Run these checks locally before opening a pull request:

```bash
# 1. Formatting
cargo fmt --all -- --check

# 2. Library checks across feature & target combinations
cargo check --no-default-features
cargo check --all-targets
cargo check --all-features
cargo check --target wasm32-unknown-unknown

# 3. Markdown crate tests
cargo test --manifest-path crates/dx-docs-md/Cargo.toml

# 4. Preview WASM check
cargo check --manifest-path preview/Cargo.toml --target wasm32-unknown-unknown
```

For browser E2E & WCAG 2.1 AA verification:

```bash
cd preview && dx bundle --web --release
cd ../playwright
npm install
npm run install:browsers
npm test
```

## Guidelines

- **Zero `document::eval`:** Use typed `web-sys` bindings gated behind `#[cfg(target_arch = "wasm32")]`.
- **Preserve CSS Isolation:** Keep shell rules inside `@layer dx-kit.*` and never break `@scope (.dx-app-shell) to ([data-dx-demo-boundary])` in `assets/kit-bridge.css` or `data-dx-demo-boundary` in `src/window/mod.rs`.
- **Document Public APIs:** The crate enables `#![warn(missing_docs)]` — include rustdoc comments on all public items and props.
- **Keep Sidebar & Theme Switches 1-Frame:** Avoid non-composited layout transitions (such as animating `grid-template-columns`) that trigger full-page SVG/chart reflows.
