# dx-docs-kit

Shared, **conflict-free** Dioxus 0.8 **documentation & landing page engine** based on `dioxus-ui` — engineered with CSS `@layer dx-kit.*` + `@scope` demo isolation, optional `ShellMode::Landing` marketing pages, full branding (`logo`, `favicon_href`, dynamic `page_title`, `meta_description`), custom top-bar pages, `BuiltWithGrid` portfolio showcase, right-rail sponsor/promo cards, multi-column `DocsFooter`, searchable Version & Language/RTL comboboxes (desktop + mobile), GPUI `PreviewWindow`, and a 10-line reusable GitHub Pages workflow.

- **Live Demo (GitHub Pages):** https://iamahsanmalik.github.io/docs-kit/
- **One-Command Scaffolder:** https://iamahsanmalik.github.io/docs-kit/init.sh
- **AI Skill (`SKILL.md`):** https://iamahsanmalik.github.io/docs-kit/SKILL.md
- **LLM Index (`llms.txt`):** https://iamahsanmalik.github.io/docs-kit/llms.txt

## 30-Second Adoption

Scaffold a full Landing + 3-column Docs site + 10-line GitHub Pages CI in any repository:

```bash
curl -fsSL https://iamahsanmalik.github.io/docs-kit/init.sh | sh -s -- my-crate
```

Or drop the AI skill into your repo (Claude Code, Cursor, Windsurf, Copilot, Gemini CLI):

```bash
curl -fsSL https://iamahsanmalik.github.io/docs-kit/SKILL.md -o SKILL.md
```

Or add the crate directly in `Cargo.toml`:

```toml
[dependencies]
dx-docs-kit = { git = "https://github.com/iamAhsanMalik/docs-kit" }
```

## Reusable GitHub Pages CI (10 Lines)

Any downstream repo can deploy automatically without copying build boilerplate:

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

## Highlights

- **Landing + Docs in One Shell:** Toggle `ShellMode::Landing` vs `ShellMode::Docs` while sharing the exact sticky navbar, search palette, and footer. Includes `LandingHero`, `MetricStrip`, `BuiltWithGrid` portfolio, and `DocsFooter`.
- **Full Branding & Monetization:** Custom inline SVG/image `logo`, `favicon_href`, dynamic `page_title`, `meta_description`, custom `top_nav` links, dismissible `Announcement` banner, and tasteful right-rail `RailPromo` sponsor/marketing card.
- **Zero-Conflict CSS Isolation:** All kit rules live inside `@layer dx-kit.*` and element resets stop hard at `PreviewWindow`'s `[data-dx-demo-boundary]` via `@scope`, with opt-in `dioxus-ui-theme` / `tailwind` / `legacy-css` Cargo features and optional `iframe_src` sandboxing.
- **Searchable Multi-Version & Multi-Language (LTR + RTL):** Keyboard-first searchable comboboxes on desktop (`↑`/`↓`/`Enter`/`Esc`) and searchable drill-down sub-sheets on mobile with automatic `dir="rtl"` mirroring.
- **GPUI `PreviewWindow` & Docs Primitives:** `DEMO`/`CODE` tabs, Desktop/Tablet/Mobile viewport simulation, working WASM `Copy` with auto-reset, `Reset`, edge-to-edge fullscreen, `DocHeader` (Copy-as-Markdown), `Callout`, `Steps`, `CodeTabs`, `ShowcaseGrid`, `PropsTable`, and `PartsTable`.

## Local Preview & Playwright Suite

```bash
cd preview && dx serve --web
```

```bash
cd preview && dx bundle --web --release
cd ../playwright && npm install && npm run install:browsers && npm test
```
