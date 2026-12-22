# dx-docs-kit

Shared Dioxus 0.8 documentation design system based on `dioxus-ui`, providing a 3-column Linear/Geist `DocsShell`, GPUI-style `PreviewWindow`, `DocsHero`, API reference tables (`PropsTable`, `PartsTable`, `CodeBlock`), and live Dark/Light + 4-accent theming with zero `document::eval`.

**Live Demo (GitHub Pages):** https://iamahsanmalik.github.io/docs-kit/

## Usage

Add `dx-docs-kit` to your Dioxus 0.8 documentation crate:

```toml
[dependencies]
dx-docs-kit = { git = "https://github.com/iamAhsanMalik/docs-kit" }
```

## Local Preview

Run the self-documenting showcase site locally:

```bash
cd preview
dx serve --web
```

## GitHub Pages Deployment

Pushes to `main` automatically build `preview/` via `.github/workflows/pages.yml` (`dx bundle --web --release` with `base_path = "docs-kit"`) and publish the static bundle to the `gh-pages` branch. In repository settings (**Settings → Pages**), set the source branch to `gh-pages` (`/(root)`).
