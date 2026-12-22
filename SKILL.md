---
name: dx-docs-kit
description: Add a Linear/Vercel Geist/GPUI 3-column Dioxus 0.8 documentation site (multi-version, multi-language/RTL, showcase catalog, responsive PreviewWindow, Cmd+K search, and GitHub Pages CI) in one step.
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

Create `Dioxus.toml`:

```toml
[application]
name = "my-crate-docs"

[web.app]
title = "my-crate — Documentation"
```

## 2. Core Primitives (`use dx_docs_kit::prelude::*;`)

### `DocsShell` (3-Column Shell + Multi-Version + i18n/RTL + AI Rail)

Required props:
- `brand_name: &'static str`
- `version: &'static str`
- `github_url: &'static str`
- `quick_install: &'static str`
- `nav_groups: &'static [&'static str]`
- `nav_items: &'static [NavEntry]`
- `active_id: &'static str`
- `on_select: EventHandler<&'static str>`
- `toc_items: &'static [TocEntry]`
- `snapshot_stats: &'static [SnapshotStat]`

Optional props (`#[props(default)]`):
- `header_extra: Option<Element>` — custom topbar controls
- `versions: &'static [VersionOption]` — turns the version chip into an interactive dropdown
- `active_version: Option<&'static str>` & `on_version_change: Option<EventHandler<&'static str>>`
- `locales: &'static [LocaleOption]` — adds a language switcher with automatic `dir="rtl"` when `rtl: true`
- `active_locale: Option<&'static str>` & `on_locale_change: Option<EventHandler<&'static str>>`
- `labels: Option<ShellLabels>` — localize all shell chrome labels
- `ai_skill_cmd: Option<&'static str>` — renders one-click `Add AI Skill` copy box in the right rail
- `llms_txt_url: Option<&'static str>` — renders `llms.txt ↗` link in the right rail

### `DocsHero`
Linear-style hero banner with pill eyebrow, display `h1`, summary, one-click copyable `$ command`, and primary/secondary CTAs.

### `PreviewWindow`
GPUI-inspired live preview chrome with:
- `DEMO` / `CODE` segmented tabs
- Built-in Desktop / Tablet (720px) / Mobile (390px) viewport switcher (`viewport_controls: bool`, default `true`)
- One-click `Copy`, optional `on_reset`, and `Expand` / `Escape` fullscreen mode

### `ShowcaseGrid` & `ShowcaseCard`
Filterable catalog grid with category tabs, live search input, and dot-matrix preview cards.

### Documentation Primitives (`dx_docs_kit::docs`)
- `DocHeader` — eyebrow, badge, `h1`, lead copy, and optional one-click **Copy Markdown** button for LLMs
- `Callout` — `CalloutKind::{Info, Tip, Warning, Danger}`
- `Steps` / `Step` — numbered vertical stepper with connecting rail
- `CodeTabs` / `CodeTab` — multi-tab code switcher with one-click Copy
- `CopyCommand` — `$ command` pill with clipboard copy
- `CardGrid` / `FeatureCard` — 2-column architectural card grid

### API Tables (`dx_docs_kit::tables`)
- `PropsTable` (`&'static [PropRow]`)
- `PartsTable` (`&'static [PartRow]`)
- `CodeBlock` (`title`, `code`, built-in Copy button)

## 3. Minimal Working Example

```rust
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const VERSIONS: &[VersionOption] = &[
    VersionOption { id: "v0.2", label: "v0.2", badge: Some("Latest") },
    VersionOption { id: "v0.1", label: "v0.1", badge: Some("Stable") },
];

const LOCALES: &[LocaleOption] = &[
    LocaleOption { code: "en", label: "EN", native_label: "English", rtl: false },
    LocaleOption { code: "ur", label: "UR", native_label: "اردو", rtl: true },
];

#[component]
fn App() -> Element {
    let mut page = use_signal(|| "overview");
    let mut ver = use_signal(|| "v0.2");
    let mut loc = use_signal(|| "en");

    rsx! {
        DocsShell {
            brand_name: "my-crate",
            version: *ver.read(),
            versions: VERSIONS,
            active_version: Some(*ver.read()),
            on_version_change: move |v| ver.set(v),
            locales: LOCALES,
            active_locale: Some(*loc.read()),
            on_locale_change: move |c| loc.set(c),
            github_url: "https://github.com/owner/my-crate",
            quick_install: "cargo add my-crate",
            ai_skill_cmd: Some("curl -fsSL https://owner.github.io/my-crate/SKILL.md -o SKILL.md"),
            llms_txt_url: Some("https://owner.github.io/my-crate/llms.txt"),
            nav_groups: &["Guide"],
            nav_items: &[NavEntry { id: "overview", label: "Overview", group: "Guide", badge: None }],
            active_id: *page.read(),
            on_select: move |id| page.set(id),
            toc_items: &[TocEntry { id: "overview-hero", label: "Overview" }],
            snapshot_stats: &[SnapshotStat { label: "Dioxus", value: "0.8" }],
            DocsHero {
                subtitle: "Dioxus 0.8 · Zero eval",
                title: "Build fast Rust documentation.",
                summary: "Multi-version, i18n/RTL, showcase catalog, and GPUI live previews.",
                command: "cargo add my-crate",
                primary_label: "Get Started",
                on_primary: move |_| page.set("overview"),
            }
        }
    }
}
```

## 4. GitHub Pages Workflow (`.github/workflows/pages.yml`)

```yaml
name: Pages
on:
  push:
    branches: [main]
  workflow_dispatch:
permissions:
  contents: write
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: DioxusLabs/dioxus-ci/actions/setup-dioxus@v0.1.0
        with:
          toolchain: 1.98.1
          targets: x86_64-unknown-linux-gnu,wasm32-unknown-unknown
      - uses: DioxusLabs/dioxus-ci/actions/install-dioxus-cli@v0.1.0
        with:
          version: 0.7.9
      - run: printf '\nbase_path = "%s"\n' "${{ github.event.repository.name }}" >> preview/Dioxus.toml
      - run: cd ./preview && dx bundle --web --release
      - run: |
          PUBLIC_DIR=$(find target preview/target -type f -path '*/web/public/index.html' -printf '%h\n' 2>/dev/null | head -n 1)
          mkdir -p dist-pages
          cp -r "$PUBLIC_DIR"/. dist-pages/
          [ -d preview/public ] && cp -r preview/public/. dist-pages/
          cp dist-pages/index.html dist-pages/404.html
      - uses: peaceiris/actions-gh-pages@v4
        with:
          github_token: ${{ secrets.GITHUB_TOKEN }}
          publish_dir: ./dist-pages
          publish_branch: gh-pages
          force_orphan: true
```

## 5. Rules & Guardrails
- Never use `document::eval` — all interactivity (themes, accents, modals, copy, RTL) runs via pure Dioxus signals and declarative DOM attributes.
- Keep `#![warn(missing_docs)]` clean.
- Always test dark and light themes plus mobile (`<= 820px`) bottom-sheet navigation.
