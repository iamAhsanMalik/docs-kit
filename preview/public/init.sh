#!/usr/bin/env sh
# One-command scaffolder for dx-docs-kit documentation + landing sites.
# Usage:
#   curl -fsSL https://iamahsanmalik.github.io/docs-kit/init.sh | sh -s -- my-crate

set -eu

CRATE_NAME="${1:-my-crate}"
DOCS_DIR="${2:-preview}"

echo "Scaffolding dx-docs-kit site for '${CRATE_NAME}' into ./${DOCS_DIR} ..."

mkdir -p "${DOCS_DIR}/src" "${DOCS_DIR}/public" ".github/workflows"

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
echo "  1. cd ${DOCS_DIR} && dx serve --web"
echo "  2. Push to main — GitHub Actions will publish to gh-pages automatically."
