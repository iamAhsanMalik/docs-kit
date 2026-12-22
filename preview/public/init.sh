#!/usr/bin/env sh
# One-command scaffolder for dx-docs-kit documentation + landing sites.
#
# Usage:
#   RSX / Component Library mode:
#     curl -fsSL https://iamahsanmalik.github.io/docs-kit/init.sh | sh -s -- my-crate
#
#   Markdown-First mode (compiles all .md files from ./docs or custom folder at build time):
#     curl -fsSL https://iamahsanmalik.github.io/docs-kit/init.sh | sh -s -- my-crate --markdown
#     curl -fsSL https://iamahsanmalik.github.io/docs-kit/init.sh | sh -s -- my-crate --markdown content

set -eu

CRATE_NAME="my-crate"
DOCS_DIR="preview"
MODE="rsx"
CONTENT_DIR="docs"

while [ "$#" -gt 0 ]; do
  case "$1" in
    --markdown|--md)
      MODE="markdown"
      if [ "${2:-}" != "" ] && [ "${2#-}" = "$2" ]; then
        CONTENT_DIR="$2"
        shift
      fi
      ;;
    --dir)
      if [ "${2:-}" != "" ]; then
        DOCS_DIR="$2"
        shift
      fi
      ;;
    -*)
      echo "Unknown option: $1" >&2
      exit 1
      ;;
    *)
      if [ "$CRATE_NAME" = "my-crate" ]; then
        CRATE_NAME="$1"
      else
        DOCS_DIR="$1"
      fi
      ;;
  esac
  shift
done

echo "Scaffolding dx-docs-kit (${MODE} mode) for '${CRATE_NAME}' into ./${DOCS_DIR} ..."

mkdir -p "${DOCS_DIR}/src" "${DOCS_DIR}/public" ".github/workflows"

if [ "$MODE" = "markdown" ]; then
  cat > "${DOCS_DIR}/Cargo.toml" <<EOF
[package]
name = "${CRATE_NAME}-docs"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
dioxus = { version = "=0.8.0-alpha.4", git = "https://github.com/DioxusLabs/dioxus", rev = "d2a18ae3dc7a4cf51ed684e074e38590a46334ee", default-features = true, features = ["web"] }
dx-docs-kit = { git = "https://github.com/iamAhsanMalik/docs-kit" }

[build-dependencies]
dx-docs-md = { git = "https://github.com/iamAhsanMalik/docs-kit" }

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true

[workspace]
EOF
else
  cat > "${DOCS_DIR}/Cargo.toml" <<EOF
[package]
name = "${CRATE_NAME}-docs"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
dioxus = { version = "=0.8.0-alpha.4", git = "https://github.com/DioxusLabs/dioxus", rev = "d2a18ae3dc7a4cf51ed684e074e38590a46334ee", default-features = true, features = ["web"] }
dx-docs-kit = { git = "https://github.com/iamAhsanMalik/docs-kit" }

[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true

[workspace]
EOF
fi

cat > "${DOCS_DIR}/Dioxus.toml" <<EOF
[application]
name = "${CRATE_NAME}-docs"

[web.app]
title = "${CRATE_NAME} — Documentation"
EOF

cat > "${DOCS_DIR}/index.html" <<'EOF'
<!DOCTYPE html>
<html lang="en">
  <head>
    <title>{app_title}</title>
    <meta content="text/html;charset=utf-8" http-equiv="Content-Type" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <meta charset="UTF-8" />
    <link rel="preconnect" href="https://fonts.googleapis.com" />
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin />
    <link
      rel="stylesheet"
      href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700&family=Geist+Mono:wght@400;500;600&display=swap"
    />
    <style>
      @layer dx-kit.reset {
        html, body { margin: 0; padding: 0; background: #09090b; color: #fafafa; overscroll-behavior: none; }
      }
    </style>
  </head>
  <body>
    <div id="main"></div>
  </body>
</html>
EOF

cat > "${DOCS_DIR}/public/favicon.svg" <<'EOF'
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32" fill="none">
  <rect width="32" height="32" rx="8" fill="#09090b" stroke="#232329" stroke-width="1.5"/>
  <rect x="6" y="17" width="5" height="9" rx="1.5" fill="#5e6ad2"/>
  <rect x="13.5" y="11" width="5" height="15" rx="1.5" fill="#38bdf8"/>
  <rect x="21" y="6" width="5" height="20" rx="1.5" fill="#10b981"/>
</svg>
EOF

if [ "$MODE" = "markdown" ]; then
  mkdir -p "${CONTENT_DIR}"
  if [ -z "$(find "${CONTENT_DIR}" -maxdepth 3 -name '*.md' 2>/dev/null)" ]; then
    cat > "${CONTENT_DIR}/01-overview.md" <<EOF
---
id: overview
title: Overview
eyebrow: Guide
description: Welcome to ${CRATE_NAME} documentation — compiled at build time from Markdown.
badge: New
group: Getting Started
order: 1
---

## Quick Start

Add **${CRATE_NAME}** to your project and drop Markdown files into \`${CONTENT_DIR}/\`.

> [!TIP]
> All Markdown parsing and syntax highlighting run at build time via \`dx-docs-md\` — zero parser weight in WASM.

\`\`\`rust title="main.rs"
fn main() {
    println!("Hello from ${CRATE_NAME}!");
}
\`\`\`
EOF
  fi

  cat > "${DOCS_DIR}/build.rs" <<EOF
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let content_dir = Path::new("../${CONTENT_DIR}");
    println!("cargo:rerun-if-changed={}", content_dir.display());

    let pages = dx_docs_md::compile_dir(content_dir).expect("failed to compile markdown docs");
    let generated_rs = dx_docs_md::emit_rust_module(&pages);

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR not set");
    fs::write(Path::new(&out_dir).join("generated_docs.rs"), generated_rs)
        .expect("failed to write generated_docs.rs");

    let llms = dx_docs_md::emit_llms_txt("${CRATE_NAME}", "https://example.com/${CRATE_NAME}", &pages);
    let _ = fs::write(Path::new("public/llms.txt"), llms);
}
EOF

  cat > "${DOCS_DIR}/src/main.rs" <<EOF
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

include!(concat!(env!("OUT_DIR"), "/generated_docs.rs"));

const TOP_NAV: &[TopNavItem] = &[
    TopNavItem { id: "home", label: "Home", href: None, active_ids: &["home"] },
    TopNavItem { id: "docs", label: "Docs", href: None, active_ids: &[] },
];

const FOOTER_COLS: &[FooterColumn] = &[
    FooterColumn {
        title: "Documentation",
        links: &[
            FooterLink { label: "Home", href: None, page_id: Some("home") },
            FooterLink { label: "Docs", href: None, page_id: Some("docs") },
        ],
    },
];

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let first_doc_id = PAGES.first().map(|p| p.id).unwrap_or("home");
    let mut active = use_signal(|| "home");
    let current = *active.read();
    let mode = if current == "home" { ShellMode::Landing } else { ShellMode::Docs };
    let current_page = PAGES
        .iter()
        .find(|p| p.id == current)
        .or_else(|| PAGES.first());
    let toc = current_page.map(|p| p.toc).unwrap_or(&[]);

    rsx! {
        DocsShell {
            brand_name: "${CRATE_NAME}",
            version: "v0.1.0",
            layout_mode: mode,
            page_title: Some(current_page.map(|p| p.title).unwrap_or("${CRATE_NAME} — Documentation")),
            favicon_href: Some("./favicon.svg"),
            top_nav: TOP_NAV,
            github_url: "https://github.com/owner/${CRATE_NAME}",
            quick_install: "cargo add ${CRATE_NAME}",
            llms_txt_url: Some("./llms.txt"),
            nav_groups: NAV_GROUPS,
            nav_items: NAV_ITEMS,
            active_id: current,
            on_select: move |id| {
                if id == "docs" {
                    active.set(first_doc_id);
                } else {
                    active.set(id);
                }
            },
            toc_items: toc,
            snapshot_stats: &[SnapshotStat { label: "Engine", value: "dx-docs-md" }],
            footer: Some(rsx! {
                DocsFooter {
                    brand_name: "${CRATE_NAME}",
                    tagline: "Markdown-first documentation powered by dx-docs-kit.",
                    columns: FOOTER_COLS,
                    copyright: "MIT OR Apache-2.0",
                    on_select: move |id| {
                        if id == "docs" {
                            active.set(first_doc_id);
                        } else {
                            active.set(id);
                        }
                    },
                }
            }),
            if current == "home" {
                LandingHero {
                    eyebrow: Some("Markdown-First · Dioxus 0.8"),
                    title: "Build fast with ${CRATE_NAME}.",
                    description: "Every Markdown file in ${CONTENT_DIR}/ compiles at build time with syntax highlighting, auto-TOC, and zero WASM parser bloat.",
                    command: Some("cargo add ${CRATE_NAME}"),
                    primary_label: "Read the Docs →",
                    on_primary: move |_| active.set(first_doc_id),
                }
            } else if let Some(page) = current_page {
                MarkdownPage { page: *page }
            }
        }
    }
}
EOF
else
  cat > "${DOCS_DIR}/src/main.rs" <<EOF
use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const TOP_NAV: &[TopNavItem] = &[
    TopNavItem { id: "home", label: "Home", href: None, active_ids: &["home"] },
    TopNavItem { id: "overview", label: "Docs", href: None, active_ids: &["overview", "installation"] },
];

const NAV_GROUPS: &[&str] = &["Guide"];
const NAV_ITEMS: &[NavEntry] = &[
    NavEntry { id: "overview", label: "Overview", group: "Guide", badge: None },
    NavEntry { id: "installation", label: "Installation", group: "Guide", badge: None },
];

const INSTALL_TOML: &str = r#"[dependencies]
${CRATE_NAME} = "0.1""#;

const FOOTER_COLS: &[FooterColumn] = &[
    FooterColumn {
        title: "Documentation",
        links: &[
            FooterLink { label: "Overview", href: None, page_id: Some("overview") },
            FooterLink { label: "Installation", href: None, page_id: Some("installation") },
        ],
    },
];

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut page = use_signal(|| "home");
    let current = *page.read();
    let mode = if current == "home" { ShellMode::Landing } else { ShellMode::Docs };

    rsx! {
        DocsShell {
            brand_name: "${CRATE_NAME}",
            version: "v0.1.0",
            layout_mode: mode,
            page_title: Some(if current == "home" { "${CRATE_NAME} — Documentation" } else { "Docs — ${CRATE_NAME}" }),
            favicon_href: Some("./favicon.svg"),
            top_nav: TOP_NAV,
            github_url: "https://github.com/owner/${CRATE_NAME}",
            quick_install: "cargo add ${CRATE_NAME}",
            nav_groups: NAV_GROUPS,
            nav_items: NAV_ITEMS,
            active_id: current,
            on_select: move |id| page.set(id),
            toc_items: &[TocEntry { id: "intro", label: "Overview" }],
            snapshot_stats: &[SnapshotStat { label: "Crate", value: "${CRATE_NAME}" }],
            footer: Some(rsx! {
                DocsFooter {
                    brand_name: "${CRATE_NAME}",
                    tagline: "Built with dx-docs-kit for Dioxus 0.8.",
                    columns: FOOTER_COLS,
                    copyright: "MIT OR Apache-2.0",
                    on_select: move |id| page.set(id),
                }
            }),
            match current {
                "home" => rsx! {
                    LandingHero {
                        eyebrow: Some("Rust · Dioxus 0.8"),
                        title: "Build fast with ${CRATE_NAME}.",
                        description: "A clean landing page and 3-column documentation site powered by dx-docs-kit.",
                        command: Some("cargo add ${CRATE_NAME}"),
                        primary_label: "Read the Docs →",
                        on_primary: move |_| page.set("overview"),
                    }
                },
                "installation" => rsx! {
                    section { id: "intro", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Getting Started",
                            title: "Installation",
                            description: "Add ${CRATE_NAME} to your Cargo.toml to get started.",
                        }
                        CodeBlock { title: "Cargo.toml", code: INSTALL_TOML }
                    }
                },
                _ => rsx! {
                    section { id: "intro", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Guide",
                            title: "Overview",
                            description: "Welcome to ${CRATE_NAME} documentation.",
                        }
                    }
                },
            }
        }
    }
}
EOF
fi

if [ ! -f ".github/workflows/pages.yml" ]; then
  cat > ".github/workflows/pages.yml" <<EOF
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
      preview_dir: "${DOCS_DIR}"
EOF
fi

echo "Done! Next steps:"
if [ "$MODE" = "markdown" ]; then
  echo "  1. Drop .md files into ./${CONTENT_DIR}/ (frontmatter: id, title, group, order, description)"
  echo "  2. cd ${DOCS_DIR} && dx serve --web"
  echo "  3. Push to main — GitHub Actions builds and publishes to gh-pages automatically."
else
  echo "  1. cd ${DOCS_DIR} && dx serve --web"
  echo "  2. Push to main — GitHub Actions publishes to gh-pages automatically."
fi
