# dx-docs-kit

<p>
  <a href="https://iamahsanmalik.github.io/docs-kit/"><img src="https://img.shields.io/badge/Live%20Demo-GitHub%20Pages-5e6ad2?style=flat-square" alt="Live Demo" /></a>
  <img src="https://img.shields.io/badge/Dioxus-0.8-0ea5e9?style=flat-square" alt="Dioxus 0.8" />
  <img src="https://img.shields.io/badge/document%3A%3Aeval-0-10b981?style=flat-square" alt="Zero document::eval" />
  <img src="https://img.shields.io/badge/CSS-Layered%20%2B%20%40scope-f59e0b?style=flat-square" alt="Zero-Conflict CSS" />
  <img src="https://img.shields.io/badge/WCAG-2.1%20AA-22c55e?style=flat-square" alt="WCAG 2.1 AA" />
  <img src="https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-71717a?style=flat-square" alt="License" />
</p>

**A conflict-free, production-grade documentation & landing page framework for Rust and Dioxus 0.8.**

Ship a Linear / Vercel Geist / GPUI-grade docs site for your crate, UI library, CLI, or programming language in **30 seconds** — complete with optional Landing mode, custom branding, searchable Version & Language/RTL comboboxes, live isolated component previews, WCAG 2.1 AA accessibility, and a 10-line reusable GitHub Pages workflow.

- **Live Demo:** https://iamahsanmalik.github.io/docs-kit/
- **One-Command Scaffolder:** https://iamahsanmalik.github.io/docs-kit/init.sh
- **AI Agent Skill (`SKILL.md`):** https://iamahsanmalik.github.io/docs-kit/SKILL.md
- **LLM Index (`llms.txt`):** https://iamahsanmalik.github.io/docs-kit/llms.txt

---

## Visual Preview

<table>
  <tr>
    <td width="50%">
      <strong>Landing Page (Dark Mode)</strong><br />
      <a href="https://iamahsanmalik.github.io/docs-kit/">
        <img src="https://iamahsanmalik.github.io/docs-kit/screenshots/landing-dark.png" alt="dx-docs-kit Landing Page in Dark Mode" />
      </a>
    </td>
    <td width="50%">
      <strong>3-Column Docs Shell (Dark Mode)</strong><br />
      <a href="https://iamahsanmalik.github.io/docs-kit/">
        <img src="https://iamahsanmalik.github.io/docs-kit/screenshots/docs-dark.png" alt="dx-docs-kit 3-Column Documentation in Dark Mode" />
      </a>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <strong>3-Column Docs Shell (Light Mode)</strong><br />
      <a href="https://iamahsanmalik.github.io/docs-kit/">
        <img src="https://iamahsanmalik.github.io/docs-kit/screenshots/docs-light.png" alt="dx-docs-kit 3-Column Documentation in Light Mode" />
      </a>
    </td>
    <td width="50%" align="center">
      <strong>Mobile Bottom Navigation & Sheets (390px)</strong><br />
      <a href="https://iamahsanmalik.github.io/docs-kit/">
        <img src="https://iamahsanmalik.github.io/docs-kit/screenshots/mobile-sheet.png" alt="dx-docs-kit Mobile Bottom Sheet" width="240" />
      </a>
    </td>
  </tr>
</table>

---

## Quickest Way to Integrate (30 Seconds)

### Option 1: One-Command Scaffolder (Recommended)

Run this in any Rust repository root to generate `preview/` (Landing + Docs + Favicon + `Cargo.toml` with optimized WASM release profile) **and** a 10-line `.github/workflows/pages.yml`:

```bash
curl -fsSL https://iamahsanmalik.github.io/docs-kit/init.sh | sh -s -- my-crate
```

### Option 2: Hand `SKILL.md` to Your AI Coding Agent

Works with Claude Code, Cursor, Windsurf, GitHub Copilot, and Gemini CLI:

```bash
curl -fsSL https://iamahsanmalik.github.io/docs-kit/SKILL.md -o SKILL.md
```

### Option 3: Add Directly to `Cargo.toml`

```toml
[dependencies]
dx-docs-kit = { git = "https://github.com/iamAhsanMalik/docs-kit" }
```

### 10-Line Reusable GitHub Pages CI

Never copy-paste 80-line Dioxus CI files again. Call the maintained reusable workflow directly:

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

---

## Why `dx-docs-kit`?

| Capability | What You Get Out of the Box |
| --- | --- |
| **Zero-Conflict CSS** | Every rule lives inside `@layer dx-kit.reset, dx-kit.tokens, dx-kit.shell`. Element resets stop hard at `PreviewWindow`'s `[data-dx-demo-boundary]` via `@scope` so your live demos never clash with the shell. |
| **Fast Load & Tiny WASM** | Zero render-blocking `@import` in CSS, preconnected `Geist` + `Geist Mono` (`display=swap`), `opt-level = "z"` + LTO release profile, and **zero** `document::eval`. |
| **Landing + Docs in One Shell** | Toggle `ShellMode::Landing` vs `ShellMode::Docs` while sharing the exact sticky navbar, search palette, and footer. Includes `LandingHero`, `MetricStrip`, `BuiltWithGrid`, and `DocsFooter`. |
| **Full Branding & Monetization** | Custom inline SVG/`<img>` `logo`, `favicon_href`, dynamic `page_title`, SEO `meta_description`, custom `top_nav` links, dismissible `Announcement` bar, right-rail `RailPromo` sponsor card, and `rail_extra` slot. |
| **Searchable Versions & RTL i18n** | Keyboard-first searchable comboboxes (`↑`/`↓`/`Enter`/`Esc`) on desktop and searchable drill-down sub-sheets on mobile with automatic `dir="rtl"` mirroring. |
| **Topic Navigation + Right Rail** | Compact per-page Topic Jump Bar at the top of docs pages paired with a sticky right rail (`ON THIS PAGE` + `↑ Back to top`, 1-click copy `QUICK INSTALL`, `LIBRARY SNAPSHOT`, `AI & LLM READY`, and `RailPromo`). |
| **GPUI `PreviewWindow`** | `DEMO` / `CODE` tabs, Desktop / Tablet (720px) / Mobile (390px) viewport simulation, optional `iframe_src` sandbox, typed `web_sys` Copy with 1.8s auto-reset, `Reset`, and edge-to-edge Fullscreen (`Esc`). |
| **WCAG 2.1 AA Verified** | Automated Axe-core accessibility scans in Dark & Light modes, keyboard-navigable `⌘K` Command Palette (native bottom sheet on mobile), and `localStorage` theme/accent persistence. |

---

## Component & API Quick Reference

Import everything with `use dx_docs_kit::prelude::*;`:

| Module | Exports | Purpose |
| --- | --- | --- |
| `shell` | `DocsShell`, `ShellMode`, `TopNavItem`, `Announcement`, `RailPromo`, `NavEntry`, `TocEntry`, `SnapshotStat`, `VersionOption`, `LocaleOption`, `ShellLabels` | 3-column docs + full-width landing layout, branding, searchable comboboxes, `⌘K` palette, mobile sheets |
| `landing` | `LandingHero`, `MetricStrip`, `MetricItem`, `BuiltWithGrid`, `BuiltWithItem`, `DocsFooter`, `FooterColumn`, `FooterLink` | Marketing hero, metric strip, filterable portfolio showcase, multi-column footer |
| `window` | `PreviewWindow` | GPUI live preview frame with `@scope` isolation, viewport presets, `iframe_src`, Copy, Reset, Fullscreen |
| `showcase` | `ShowcaseGrid`, `ShowcaseCard`, `ShowcaseItem` | Category-tabbed, searchable component/feature catalog |
| `docs` | `DocHeader`, `Callout`, `CalloutKind`, `Steps`, `Step`, `CodeTabs`, `CodeTab`, `CopyCommand`, `CardGrid`, `FeatureCard` | Editorial documentation primitives & Copy-Markdown for LLMs |
| `tables` | `PropsTable`, `PropRow`, `PartsTable`, `PartRow`, `CodeBlock` | Scrollable API reference tables & copyable code cards |
| `hero` | `DocsHero` | Editorial docs hero with `$` CLI copy bar & CTAs |
| `theme` | `ColorTheme`, `AccentTheme` | Dark/Light modes + Ocean, Neutral, Emerald, Rose presets |
| `browser` | `copy_text`, `register_global_shortcuts`, `focus_selector`, `scroll_to_top`, `load_theme`, `save_theme`, `load_accent`, `save_accent` | Typed `web_sys` browser utilities (strictly zero `document::eval`) |

### Cargo Features

| Feature | Default | Description |
| --- | --- | --- |
| `dioxus-ui-theme` | **ON** | Bundles `dx-components-theme.css` variables + layered `kit-bridge.css` |
| `default-features = false` | — | Pure layered `kit-bridge.css` only — safest for custom design systems |
| `tailwind` | OFF | Opt-in Tailwind v4 utilities (kept off by default so consumer Tailwind builds never collide) |
| `legacy-css` | OFF | Opt-in legacy stylesheets |

---

## Minimal Example

```rust
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

#[component]
fn App() -> Element {
    let mut page = use_signal(|| "home");
    let current = *page.read();

    rsx! {
        DocsShell {
            brand_name: "my-crate",
            version: "v0.1.0",
            layout_mode: if current == "home" { ShellMode::Landing } else { ShellMode::Docs },
            page_title: Some("my-crate — Documentation"),
            favicon_href: Some("./favicon.svg"),
            github_url: "https://github.com/owner/my-crate",
            quick_install: "cargo add my-crate",
            nav_groups: &["Guide"],
            nav_items: &[NavEntry { id: "overview", label: "Overview", group: "Guide", badge: None }],
            active_id: current,
            on_select: move |id| page.set(id),
            toc_items: &[TocEntry { id: "intro", label: "Overview" }],
            snapshot_stats: &[SnapshotStat { label: "Dioxus", value: "0.8" }],
            if current == "home" {
                LandingHero {
                    eyebrow: Some("Rust · Dioxus 0.8"),
                    title: "Ship crisp docs in seconds.",
                    description: "Zero-conflict CSS, searchable comboboxes, and live previews.",
                    command: Some("cargo add my-crate"),
                    primary_label: "Read the Docs →",
                    on_primary: move |_| page.set("overview"),
                }
            } else {
                section { id: "intro", class: "dx-doc-section",
                    DocHeader {
                        eyebrow: "Guide",
                        title: "Overview",
                        description: "Welcome to my-crate documentation.",
                    }
                }
            }
        }
    }
}
```

---

## Local Development & Playwright Suite

```bash
cd preview && dx serve --web
```

Run the 10-test Playwright E2E, Landing, Mobile, CSS Isolation & WCAG 2.1 AA suite:

```bash
cd preview && dx bundle --web --release
cd ../playwright && npm install && npm run install:browsers && npm test
```
