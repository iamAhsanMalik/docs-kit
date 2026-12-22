---
name: dx-docs-kit
description: Scaffold, brand, test, and deploy a conflict-free Linear/Vercel Geist/GPUI Dioxus 0.8 landing + 3-column documentation site (CSS @layer/@scope isolation, custom logo/favicon/titles, Built With portfolio, right-rail sponsor promo, footer, searchable Version/Language RTL comboboxes, and 10-line reusable GitHub Pages CI).
---

# dx-docs-kit Skill

Use this skill whenever a user wants to create, brand, modernize, or publish a documentation + landing site for a Rust or Dioxus 0.8 crate, language, or framework using `dx-docs-kit`.

---

## 1. Fastest Adoption (30 Seconds)

Run the one-line scaffolder in the target repository root:

```bash
curl -fsSL https://iamahsanmalik.github.io/docs-kit/init.sh | sh -s -- my-crate
```

This creates:
- `preview/Cargo.toml`, `preview/Dioxus.toml`, `preview/index.html`, `preview/public/favicon.svg`
- `preview/src/main.rs` (wired with `ShellMode::Landing` + `ShellMode::Docs`, custom branding, and `DocsFooter`)
- `.github/workflows/pages.yml` calling the 10-line reusable GitHub Pages workflow:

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

### Cargo Features (Zero-Conflict CSS)

| Feature | Default | What It Loads |
| --- | --- | --- |
| `dioxus-ui-theme` | **ON** | `dx-components-theme.css` variables + layered `kit-bridge.css` |
| `default-features = false` | — | **Only** layered `kit-bridge.css` (`@layer dx-kit.*`) — safest for custom design systems |
| `tailwind` | OFF | Opt-in Tailwind v4 utilities (kept off by default so consumer Tailwind builds never collide) |
| `legacy-css` | OFF | Opt-in legacy `main.css`, `linear-shell.css`, `hero.css` |

---

## 2. Complete Public API (`use dx_docs_kit::prelude::*;`)

### `DocsShell` (Landing + 3-Column Docs + Branding + Searchable Comboboxes)

Required props: `brand_name`, `version`, `github_url`, `quick_install`, `nav_groups`, `nav_items`, `active_id`, `on_select`, `toc_items`, `snapshot_stats`.

Optional props (`#[props(default)]`):
- **Layout & Branding:** `layout_mode: ShellMode` (`Docs` | `Landing`), `logo: Option<Element>`, `page_title: Option<&'static str>`, `meta_description: Option<&'static str>`, `favicon_href: Option<&'static str>`
- **Navigation & Marketing:** `top_nav: &'static [TopNavItem]`, `announcement: Option<Announcement>`, `rail_promo: Option<RailPromo>`, `rail_extra: Option<Element>`, `footer: Option<Element>`, `header_extra: Option<Element>`
- **Multi-Version & i18n/RTL:** `versions: &'static [VersionOption]`, `active_version`, `on_version_change`, `locales: &'static [LocaleOption]`, `active_locale`, `on_locale_change`, `labels: Option<ShellLabels>`
- **AI / LLM:** `ai_skill_cmd: Option<&'static str>`, `llms_txt_url: Option<&'static str>`

### Landing, Portfolio & Footer (`dx_docs_kit::landing`)
- `LandingHero` — split 2-column (with `preview: Option<Element>`) or centered marketing hero with copyable CLI bar and primary/secondary CTAs
- `MetricStrip` / `MetricItem` — 4-column hairline stats strip
- `BuiltWithGrid` / `BuiltWithItem` — filterable portfolio showcase for apps/libraries built with your project
- `DocsFooter` / `FooterColumn` / `FooterLink` — multi-column footer supporting internal `page_id` jumps and external links

### Docs & Preview Components
- `DocsHero`, `PreviewWindow` (DEMO/CODE tabs, Desktop/Tablet/Mobile viewport switcher, `@scope` isolation, optional `iframe_src`, Copy, Reset, edge-to-edge Fullscreen/Esc), `ShowcaseGrid`, `ShowcaseCard`
- `DocHeader` (with Copy-Markdown for LLMs), `Callout` (`Info`, `Tip`, `Warning`, `Danger`), `Steps`, `Step`, `CodeTabs`, `CodeTab`, `CopyCommand`, `CardGrid`, `FeatureCard`, `PropsTable`, `PartsTable`, `CodeBlock`

---

## 3. Rules & Guardrails
- **Zero `document::eval`:** Clipboard copy, global `⌘K`/`Escape` listeners, `localStorage` theme persistence, and scroll restoration run via typed `web_sys` in `dx_docs_kit::browser`.
- **RSX brace strings:** Extract code snippets containing `{ ... }` into `const SNIPPET: &str = r#"..."#;` before passing to RSX props.
- **Dioxus 0.8 `<iframe>` attributes:** Quote non-typed attributes like `"loading": "lazy"`.
- **Verify before shipping:** `cargo check --no-default-features`, `cargo check --all-features`, `cargo check --target wasm32-unknown-unknown`, and `cd playwright && npm test`.
