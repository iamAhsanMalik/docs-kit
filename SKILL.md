---
name: dx-docs-kit
description: Build, upgrade, test, and deploy a conflict-free Linear/Vercel Geist/GPUI 3-column Dioxus 0.8 documentation site (CSS @layer/@scope isolation, multi-version, multi-language/RTL, scalable mobile drill-down sheets, showcase catalog, responsive PreviewWindow with optional iframe sandbox, Cmd+K search, and cached Playwright + GitHub Pages CI) in one step.
---

# dx-docs-kit Skill

Use this skill whenever a user wants to create, modernize, or publish a documentation site for a Rust or Dioxus 0.8 crate using `dx-docs-kit`.

---

## 1. One-Step Setup

### `preview/Cargo.toml`

```toml
[package]
name = "my-crate-docs"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
dioxus = { version = "=0.8.0-alpha.4", git = "https://github.com/DioxusLabs/dioxus", rev = "d2a18ae3dc7a4cf51ed684e074e38590a46334ee", default-features = true, features = ["web"] }
dx-docs-kit = { git = "https://github.com/iamAhsanMalik/docs-kit" }

[workspace]
```

### Cargo Features (Zero-Conflict CSS)

| Feature | Default | What It Loads |
| --- | --- | --- |
| `dioxus-ui-theme` | **ON** | `dx-components-theme.css` variables + layered `kit-bridge.css` |
| `default-features = false` | — | **Only** layered `kit-bridge.css` (`@layer dx-kit.*`) — safest for custom design systems |
| `tailwind` | OFF | Opt-in Tailwind v4 utilities (kept off by default so consumer Tailwind builds never collide) |
| `legacy-css` | OFF | Opt-in legacy `main.css`, `linear-shell.css`, `hero.css` |

### `preview/Dioxus.toml` & `preview/index.html`

```toml
[application]
name = "my-crate-docs"

[web.app]
title = "my-crate — Documentation"
```

```html
<!DOCTYPE html>
<html lang="en">
  <head>
    <title>{app_title}</title>
    <meta content="text/html;charset=utf-8" http-equiv="Content-Type" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <meta charset="UTF-8" />
    <style>
      html, body { margin: 0; padding: 0; background: #09090b; color: #fafafa; }
    </style>
  </head>
  <body>
    <div id="main"></div>
  </body>
</html>
```

---

## 2. Complete Public API (`use dx_docs_kit::prelude::*;`)

### `DocsShell` (3-Column Shell + Multi-Version + i18n/RTL + Scalable Mobile Sheets)

| Prop | Type | Required | Behavior |
| --- | --- | --- | --- |
| `brand_name` | `&'static str` | Yes | Top-left navbar brand title |
| `version` | `&'static str` | Yes | Fallback version chip when `versions` is empty |
| `github_url` | `&'static str` | Yes | External GitHub icon link |
| `quick_install` | `&'static str` | Yes | Right-rail `$` command with working 1-click Copy |
| `nav_groups` | `&'static [&'static str]` | Yes | Ordered collapsible sidebar group headings |
| `nav_items` | `&'static [NavEntry]` | Yes | Drives sidebar tree, `⌘K` palette, and Prev/Next footer pager |
| `active_id` | `&'static str` | Yes | Currently active page ID (auto-scrolls to top on change) |
| `on_select` | `EventHandler<&'static str>` | Yes | Invoked on sidebar, topbar, pager, or `⌘K` selection |
| `toc_items` | `&'static [TocEntry]` | Yes | Right-rail `ON THIS PAGE` + collapsible mobile/tablet TOC |
| `snapshot_stats` | `&'static [SnapshotStat]` | Yes | Right-rail `LIBRARY SNAPSHOT` metric rows |
| `versions` | `&'static [VersionOption]` | No | Enables scrollable navbar dropdown + mobile drill-down Version sheet (searchable when > 4) |
| `active_version` / `on_version_change` | `Option<&'static str>` / `Option<EventHandler<&'static str>>` | No | Controlled version state |
| `locales` | `&'static [LocaleOption]` | No | Enables scrollable navbar language menu + mobile drill-down Language sheet (searchable when > 4, auto `dir="rtl"` when `rtl: true`) |
| `active_locale` / `on_locale_change` | `Option<&'static str>` / `Option<EventHandler<&'static str>>` | No | Controlled locale state |
| `labels` | `Option<ShellLabels>` | No | Localizes all shell chrome text (search, rail, pager, mobile nav) |
| `ai_skill_cmd` / `llms_txt_url` | `Option<&'static str>` | No | Renders `AI & LLM READY` right-rail box & mobile sheet buttons |
| `header_extra` | `Option<Element>` | No | Extra top-right navbar controls |

### Other Exported Components
- **`DocsHero`:** Pill eyebrow, `h1`, summary, copyable `$` CLI bar, primary + optional secondary CTAs.
- **`PreviewWindow`:** GPUI frame with `DEMO`/`CODE` tabs, Desktop/Tablet/Mobile viewport presets (`viewport_controls: bool`), `@scope` demo isolation (`data-dx-demo-boundary`), optional `iframe_src` + `iframe_height` sandbox, working `Copy`, `on_reset`, and `Expand`/`Escape` fullscreen.
- **`ShowcaseGrid` & `ShowcaseCard`:** Category-tabbed, searchable catalog grid with dot-matrix preview stages.
- **`DocHeader`:** Eyebrow, optional badge, `h1`, lead copy, and optional 1-click **Copy Markdown** for LLMs.
- **`Callout`:** `CalloutKind::{Info, Tip, Warning, Danger}` semantic boxes.
- **`Steps` & `Step`:** Numbered vertical stepper with connecting rail.
- **`CodeTabs` & `CodeTab`:** Multi-tab code switcher with per-tab Copy.
- **`CopyCommand`:** Standalone `$ command` bar with clipboard copy.
- **`CardGrid` & `FeatureCard`:** 2-column feature/architecture card grid.
- **`PropsTable`, `PartsTable`, `CodeBlock`:** Scrollable API tables and copyable monospace code cards.

---

## 3. Minimal Production Starter (`preview/src/main.rs`)

```rust
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const VERSIONS: &[VersionOption] = &[
    VersionOption { id: "v0.2", label: "v0.2.0", badge: Some("Latest") },
    VersionOption { id: "v0.1", label: "v0.1.0", badge: Some("Stable") },
];

const LOCALES: &[LocaleOption] = &[
    LocaleOption { code: "en", label: "EN", native_label: "English", rtl: false },
    LocaleOption { code: "ur", label: "UR", native_label: "اردو", rtl: true },
];

const INSTALL_SNIPPET: &str = r#"[dependencies]
my-crate = "0.2""#;

fn main() {
    dioxus::launch(App);
}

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
                subtitle: "Dioxus 0.8 · Zero-Conflict CSS",
                title: "Build fast Rust documentation.",
                summary: "Multi-version, i18n/RTL, showcase catalog, and GPUI live previews.",
                command: "cargo add my-crate",
                primary_label: "Get Started",
                on_primary: move |_| page.set("overview"),
            }
            CodeBlock { title: "Cargo.toml", code: INSTALL_SNIPPET }
        }
    }
}
```

---

## 4. Zero-Conflict CSS Isolation Rules

1. Every kit rule lives inside `@layer dx-kit.reset, dx-kit.tokens, dx-kit.shell;` — unlayered consumer demo CSS always wins automatically.
2. Element resets are bounded by `@scope (.dx-app-shell) to ([data-dx-demo-boundary])` and stop hard at `PreviewWindow`'s live demo stage.
3. For full-page demos with custom global stylesheets, pass `iframe_src: Some("/demo-route")` to `PreviewWindow`.

---

## 5. Common Pitfalls & Guardrails

- **Never use `document::eval`:** Clipboard copy, `localStorage` theme persistence, and scroll restoration are implemented via typed `web_sys` in `dx_docs_kit::browser`.
- **RSX curly-brace strings:** Never pass inline string literals containing `{ ... }` (e.g. Cargo inline tables) directly to RSX props — extract them to `const SNIPPET: &str = r#"..."#;`.
- **Dioxus 0.8 `<iframe>` attributes:** Quote non-typed attributes like `"loading": "lazy"` (unquoted `loading:` only exists on `<img>`).
- **GitHub Pages `base_path`:** In CI, append `base_path = "<repo-name>"` to `preview/Dioxus.toml`, copy `SKILL.md` and `preview/public/llms.txt` into `dist-pages/`, and copy `index.html` to `404.html`.
- **Verify before shipping:** Run `cargo check --no-default-features`, `cargo check --all-features`, `cargo check --target wasm32-unknown-unknown`, and `cd playwright && npm test`.
