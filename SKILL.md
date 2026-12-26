---
name: dx-docs-kit
description: Build conflict-free Linear/Vercel Geist landing & 3-column documentation sites for Rust/Dioxus crates or Markdown repositories using dx-docs-kit and dx-docs-md.
---

# dx-docs-kit AI Agent Skill

Use this skill whenever the user wants to **create** or **migrate** a documentation site (either a **Markdown-first docs folder** or a **Dioxus 0.8 component library**) onto `dx-docs-kit`.

## 1. Pick the Right One-Click Adoption Path

### Path A: Existing or New Markdown Docs Repo (Zero Boilerplate)
Compiles every `.md` file in `./docs` (or a custom folder) at **build time** via `dx-docs-md` (0 KB parser/highlighter in WASM), auto-generates `NAV_GROUPS`, `NAV_ITEMS`, `PAGES`, `toc`, syntax highlighting, and `public/llms.txt`:

```bash
curl -fsSL https://iamahsanmalik.github.io/docs-kit/init.sh | sh -s -- my-crate --markdown
# Custom Markdown folder (e.g. ./content):
curl -fsSL https://iamahsanmalik.github.io/docs-kit/init.sh | sh -s -- my-crate --markdown content
```

Supported Markdown features out of the box:
- Frontmatter (`---` YAML): `id`, `title`, `eyebrow`, `description`, `badge`, `group`, `order`, `draft`
- Full GFM: tables, strikethrough, task lists (`- [x]`), footnotes, heading attributes
- GFM Callout Alerts: `> [!NOTE]`, `> [!TIP]`, `> [!WARNING]`, `> [!CAUTION]`, `> [!IMPORTANT]`
- Fenced code blocks with optional `title="main.rs"` and build-time CSS-class syntax highlighting (`kit-syn-*`)
- Interactive Dioxus component embedding inside Markdown via `::component{name="counter-preview"}` + `MarkdownPage { page, render_slot: Some(my_slot_fn) }`

### Path B: New Rust / Dioxus Library Docs + Landing Site
```bash
curl -fsSL https://iamahsanmalik.github.io/docs-kit/init.sh | sh -s -- my-crate
```

### Path C: Migrating an Existing Dioxus Component Library (`dioxus-ui`, `dioxus-charts`, `dioxus-components`)
1. Add `dx-docs-kit = { git = "https://github.com/iamAhsanMalik/docs-kit" }` to `preview/Cargo.toml` (use `default-features = false` if the repo already loads its own `dx-components-theme.css` or custom design system).
2. Replace the custom layout/navbar/sidebar shell with `DocsShell { .. }`. Keep all existing component demos untouched inside `PreviewWindow` — `@layer dx-kit.*` + `@scope (.dx-app-shell) to ([data-dx-demo-boundary])` guarantees zero CSS conflicts.
3. Replace custom `.github/workflows/pages.yml` with the 10-line reusable workflow below.

## 2. 10-Line Reusable GitHub Pages CI

```yaml
name: Pages

on:
  push:
    branches: [main]
  workflow_dispatch:

permissions:
  contents: write

jobs:
  pages:
    uses: iamAhsanMalik/docs-kit/.github/workflows/reusable-pages.yml@main
    with:
      preview_dir: "preview"
```

## 3. Core API Quick Reference (`use dx_docs_kit::prelude::*;`)

- **Shell & Branding (`DocsShell`):**
  - `layout_mode: ShellMode::Landing | ShellMode::Docs` (Landing aligns navbar with boxed 1520px hero/footer; Docs expands full-width)
  - `brand_name`, `logo: Option<Element>`, `favicon_href`, `page_title`, `meta_description`, `top_nav: &[TopNavItem]`
  - `announcement: Option<Announcement>`, `rail_promo: Option<RailPromo>`, `rail_extra`, `footer: Option<Element>`
  - `versions: &[VersionOption]` + `locales: &[LocaleOption]` (searchable desktop comboboxes + mobile drill-down sheets + automatic `dir="rtl"`)
  - Built-in `⌘K` Command Palette, scroll-spy TOC, top topic jump bar, 4 accent presets, Dark/Light persistence, **zero `document::eval`**
- **Landing & Portfolio:** `LandingHero`, `MetricStrip`, `BuiltWithGrid`, `DocsFooter`
- **Markdown Renderer:** `MarkdownPage`, `DocPage`, `DocBlock`, `DocStep`
- **Live Previews & Catalog:** `PreviewWindow` (`DEMO`/`CODE`, Desktop/Tablet/Mobile viewports, `@scope` isolation, `iframe_src`, Copy, Reset, Fullscreen), `ShowcaseGrid` (left-aligned search bar + category tabs), `ShowcaseCard`
- **Docs & API Tables:** `DocHeader` (Copy Markdown), `Callout` (`CalloutKind`), `Steps`/`Step`, `CodeTabs`/`CodeTab`, `CopyCommand`, `CardGrid`/`FeatureCard`, `PropsTable`/`PropRow`, `PartsTable`/`PartRow`, `CodeBlock` (`highlighted_html`)
- **Loading & Preloaders:** `DocsSpinner` (`SpinnerSize::Sm | Md | Lg`), `DocsLoadingOverlay` (inline or `fullscreen`), `DocsSkeleton` (multi-line shimmer), plus `DocsShell { loading, loading_label }` and zero-JS CSS `#dx-boot-splash` in `index.html`

## 4. Strict Guardrails
- **Zero `document::eval`:** Use `dx_docs_kit::browser::*` typed `web_sys` helpers only.
- **No render-blocking `@import` in CSS:** Load Google Fonts via `<link rel="preconnect">` in `index.html`.
- **Keep WASM lean:** Always compile Markdown on the host via `dx-docs-md` in `build.rs`, never in WASM.
- **Optimize release WASM:** Include `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true` in `preview/Cargo.toml`.
