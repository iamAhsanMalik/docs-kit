# dx-docs-kit

Shared Dioxus 0.8 documentation design system based on `dioxus-ui` — engineered for instant adoption with a 3-column Linear/Geist `DocsShell`, multi-version switcher, multi-language / RTL localization, filterable `ShowcaseGrid`, GPUI `PreviewWindow` (with Desktop/Tablet/Mobile viewport simulation), rich docs primitives (`DocHeader`, `Callout`, `Steps`, `CodeTabs`, `CopyCommand`, `PropsTable`, `PartsTable`), and zero `document::eval`.

- **Live Docs (GitHub Pages):** https://iamahsanmalik.github.io/docs-kit/
- **One-Click AI Skill (`SKILL.md`):** https://iamahsanmalik.github.io/docs-kit/SKILL.md
- **LLM Index (`llms.txt`):** https://iamahsanmalik.github.io/docs-kit/llms.txt

## One-Click Adoption

Drop the AI skill into any repo (works with Claude Code, Cursor, Windsurf, Copilot, and Gemini CLI):

```bash
curl -fsSL https://iamahsanmalik.github.io/docs-kit/SKILL.md -o SKILL.md
```

Or add the crate directly in `Cargo.toml`:

```toml
[dependencies]
dx-docs-kit = { git = "https://github.com/iamAhsanMalik/docs-kit" }
```

## Highlights

- **3-Column `DocsShell`:** Sticky glass navbar, 256px sidebar with 58px collapsible icon rail, 960px editorial stage, sticky right rail (`ON THIS PAGE`, one-click copy `QUICK INSTALL`, `LIBRARY SNAPSHOT`, `AI & LLM READY`), `⌘K` Command Palette, and mobile 4-tab bottom sheets.
- **Multi-Version & Multi-Language (LTR + RTL):** Pass `versions`, `locales`, and `ShellLabels` to enable navbar & mobile switchers with automatic `dir="rtl"` and logical CSS mirroring.
- **Showcase Catalog:** Drop in `ShowcaseGrid` + `ShowcaseCard` for category-filtered, searchable visual catalogs.
- **GPUI `PreviewWindow`:** Segmented `DEMO` / `CODE` tabs, live Desktop / Tablet (720px) / Mobile (390px) viewport switcher, one-click `Copy`, `Reset`, and `Expand` / `Esc` fullscreen.
- **Documentation Primitives:** `DocHeader` (with Copy-as-Markdown for LLMs), `Callout` (`Info`, `Tip`, `Warning`, `Danger`), `Steps` / `Step`, `CodeTabs`, `CopyCommand`, `CardGrid`, `FeatureCard`, `PropsTable`, `PartsTable`, and `CodeBlock`.

## Local Preview

```bash
cd preview
dx serve --web
```
