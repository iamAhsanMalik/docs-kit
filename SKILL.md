---
name: dx-docs-kit
description: Add a conflict-free Linear/Vercel Geist/GPUI 3-column Dioxus 0.8 documentation site (CSS @layer/@scope isolation, multi-version, multi-language/RTL, showcase catalog, responsive PreviewWindow with optional iframe sandbox, Cmd+K search, and GitHub Pages CI) in one step.
---

# dx-docs-kit Skill

Use this skill whenever a user wants to build, upgrade, or publish a documentation site for a Rust or Dioxus 0.8 crate using `dx-docs-kit`.

## 1. Quick Install (One Step)

Add `dx-docs-kit` to your documentation/preview crate's `Cargo.toml`:

```toml
[package]
name = "my-crate-docs"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
dioxus = { version = "=0.8.0-alpha.4", git = "https://github.com/DioxusLabs/dioxus", rev = "d2a18ae3dc7a4cf51ed684e074e38590a46334ee", default-features = true, features = ["web"] }
dx-docs-kit = { git = "https://github.com/iamAhsanMalik/docs-kit" }
```

### Cargo Features (Zero-Conflict CSS)
- `default = ["dioxus-ui-theme"]` — loads `dx-components-theme.css` variables plus conflict-free layered `kit-bridge.css`.
- `default-features = false` — loads **only** layered `kit-bridge.css` (`@layer dx-kit.reset, dx-kit.tokens, dx-kit.shell;`) so consumer themes never collide.
- `tailwind` — opt-in Tailwind v4 utility sheet (disabled by default to avoid colliding with a consumer's own Tailwind build).
- `legacy-css` — opt-in legacy `main.css` / `linear-shell.css` / `hero.css`.

## 2. CSS Conflict-Free Guarantees
- Every rule in `kit-bridge.css` lives inside `@layer dx-kit.*`, so unlayered consumer demo CSS always wins.
- Element resets are donut-scoped via `@scope (.dx-app-shell) to ([data-dx-demo-boundary])` and stop at `PreviewWindow`'s demo container.
- For full-page demos with their own global stylesheets, pass `iframe_src: Some("/demo-route")` to `PreviewWindow` for browser-level isolation.

## 3. Core Primitives (`use dx_docs_kit::prelude::*;`)

### `DocsShell` (3-Column Shell + Multi-Version + i18n/RTL + AI Rail)
Required props: `brand_name`, `version`, `github_url`, `quick_install`, `nav_groups`, `nav_items`, `active_id`, `on_select`, `toc_items`, `snapshot_stats`.
Optional props (`#[props(default)]`): `header_extra`, `versions`, `active_version`, `on_version_change`, `locales`, `active_locale`, `on_locale_change`, `labels`, `ai_skill_cmd`, `llms_txt_url`.

### `PreviewWindow`
GPUI preview chrome with `DEMO` / `CODE` tabs, Desktop/Tablet/Mobile viewport switcher (`viewport_controls: bool`), CSS donut boundary (`data-dx-demo-boundary`), optional `iframe_src` + `iframe_height` sandbox, one-click `Copy`, `on_reset`, and `Expand` / `Escape` fullscreen.

### `DocsHero`, `ShowcaseGrid`, `ShowcaseCard`, `DocHeader`, `Callout`, `Steps`, `Step`, `CodeTabs`, `CodeTab`, `CopyCommand`, `CardGrid`, `FeatureCard`, `PropsTable`, `PartsTable`, `CodeBlock`
All re-exported from `dx_docs_kit::prelude::*`.

## 4. Rules & Guardrails
- Never use `document::eval` — all interactivity (themes, accents, modals, copy, RTL) runs via pure Dioxus signals and declarative DOM attributes.
- Keep `#![warn(missing_docs)]` clean.
- Verify all feature permutations in CI (`--no-default-features`, `--all-targets`, `--all-features`).
