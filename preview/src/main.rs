use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const PREVIEW_CSS: Asset = asset!("/assets/preview.css");

const NAV_GROUPS: &[&str] = &["Getting Started", "Components", "Reference"];

const NAV_ITEMS: &[NavEntry] = &[
    NavEntry {
        id: "overview",
        label: "Overview",
        group: "Getting Started",
        badge: None,
    },
    NavEntry {
        id: "installation",
        label: "Installation",
        group: "Getting Started",
        badge: None,
    },
    NavEntry {
        id: "theming",
        label: "Theming & Tokens",
        group: "Getting Started",
        badge: Some("4"),
    },
    NavEntry {
        id: "docs-shell",
        label: "DocsShell",
        group: "Components",
        badge: Some("3-Col"),
    },
    NavEntry {
        id: "preview-window",
        label: "PreviewWindow",
        group: "Components",
        badge: Some("GPUI"),
    },
    NavEntry {
        id: "api-tables",
        label: "Tables & Code",
        group: "Components",
        badge: None,
    },
    NavEntry {
        id: "accessibility",
        label: "Accessibility",
        group: "Reference",
        badge: Some("AA"),
    },
];

const SNAPSHOT_STATS: &[SnapshotStat] = &[
    SnapshotStat {
        label: "Dioxus",
        value: "0.8",
    },
    SnapshotStat {
        label: "document::eval",
        value: "0",
    },
    SnapshotStat {
        label: "Accents",
        value: "4",
    },
    SnapshotStat {
        label: "WCAG",
        value: "2.1 AA",
    },
];

const SHELL_PROPS: &[PropRow] = &[
    PropRow {
        name: "brand_name",
        ty: "&'static str",
        default: "—",
        desc: "Product title shown in the top-left navbar.",
    },
    PropRow {
        name: "version",
        ty: "&'static str",
        default: "—",
        desc: "Monospace version chip next to the brand mark.",
    },
    PropRow {
        name: "github_url",
        ty: "&'static str",
        default: "—",
        desc: "External repository URL for the navbar GitHub icon.",
    },
    PropRow {
        name: "quick_install",
        ty: "&'static str",
        default: "—",
        desc: "Install command rendered in the right rail.",
    },
    PropRow {
        name: "nav_groups",
        ty: "&'static [&'static str]",
        default: "—",
        desc: "Ordered sidebar category headings.",
    },
    PropRow {
        name: "nav_items",
        ty: "&'static [NavEntry]",
        default: "—",
        desc: "Sidebar entries, Command Palette items, and footer pager order.",
    },
    PropRow {
        name: "active_id",
        ty: "&'static str",
        default: "—",
        desc: "Currently active page identifier.",
    },
    PropRow {
        name: "on_select",
        ty: "EventHandler<&'static str>",
        default: "—",
        desc: "Invoked on sidebar, topbar, pager, or ⌘K selection.",
    },
    PropRow {
        name: "toc_items",
        ty: "&'static [TocEntry]",
        default: "—",
        desc: "Anchor links shown in the right-rail ON THIS PAGE list.",
    },
    PropRow {
        name: "snapshot_stats",
        ty: "&'static [SnapshotStat]",
        default: "—",
        desc: "Key/value rows displayed in the LIBRARY SNAPSHOT card.",
    },
    PropRow {
        name: "header_extra",
        ty: "Option<Element>",
        default: "None",
        desc: "Optional custom controls rendered in the top-right utility bar.",
    },
];

const WINDOW_PROPS: &[PropRow] = &[
    PropRow {
        name: "title",
        ty: "&'static str",
        default: "—",
        desc: "Centered label in the macOS/GPUI window chrome bar.",
    },
    PropRow {
        name: "code",
        ty: "&'static str",
        default: "—",
        desc: "Monospace Rust/RSX snippet shown inside the CODE tab.",
    },
    PropRow {
        name: "on_reset",
        ty: "Option<EventHandler<()>>",
        default: "None",
        desc: "Optional callback rendered as a Reset button in the chrome.",
    },
    PropRow {
        name: "children",
        ty: "Element",
        default: "—",
        desc: "Interactive live preview rendered inside the DEMO tab.",
    },
];

const THEME_PARTS: &[PartRow] = &[
    PartRow {
        name: "--kit-bg",
        role: "Surface",
        desc: "Page canvas (#09090b dark / #ffffff light).",
    },
    PartRow {
        name: "--kit-surface-1",
        role: "Surface",
        desc: "Elevated card and panel background (#101013 / #fafafa).",
    },
    PartRow {
        name: "--kit-border",
        role: "Stroke",
        desc: "1px structural hairlines for sidebar, rail, and cards.",
    },
    PartRow {
        name: "--kit-accent",
        role: "Accent",
        desc: "Live accent switched via data-accent (Ocean, Neutral, Emerald, Rose).",
    },
    PartRow {
        name: "--kit-mono",
        role: "Typography",
        desc: "Geist Mono stack for CLI commands, badges, and API signatures.",
    },
];

const TABLE_PARTS: &[PartRow] = &[
    PartRow {
        name: "PropsTable",
        role: "4-Column Grid",
        desc: "Scrollable Prop / Type / Default / Description API table.",
    },
    PartRow {
        name: "PartsTable",
        role: "3-Column Grid",
        desc: "Anatomy, tokens, or enum variant reference table.",
    },
    PartRow {
        name: "CodeBlock",
        role: "Code Card",
        desc: "Framed monospace snippet with filename header bar.",
    },
];

const INSTALL_CARGO: &str = r#"[dependencies]
dx-docs-kit = { git = "https://github.com/iamAhsanMalik/docs-kit" }"#;

const QUICKSTART_RS: &str = r#"use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

#[component]
fn App() -> Element {
    let mut page = use_signal(|| "overview");
    rsx! {
        DocsShell {
            brand_name: "my-crate",
            version: "v0.1",
            github_url: "https://github.com/iamAhsanMalik/docs-kit",
            quick_install: "cargo add my-crate",
            nav_groups: &["Guide"],
            nav_items: &[NavEntry {
                id: "overview",
                label: "Overview",
                group: "Guide",
                badge: None,
            }],
            active_id: *page.read(),
            on_select: move |id| page.set(id),
            toc_items: &[TocEntry { id: "overview-hero", label: "Overview" }],
            snapshot_stats: &[SnapshotStat { label: "Dioxus", value: "0.8" }],
            DocsHero {
                subtitle: "Dioxus 0.8 · Zero eval",
                title: "Ship crisp documentation fast.",
                summary: "Three-column Linear shell, GPUI preview window, and live themes.",
                command: "cargo add my-crate",
                primary_label: "Get Started",
                on_primary: move |_| page.set("overview"),
            }
        }
    }
}"#;

const WINDOW_DEMO_CODE: &str = r#"let mut count = use_signal(|| 3_i32);

PreviewWindow {
    title: "counter-preview.rs",
    code: WINDOW_DEMO_CODE,
    on_reset: move |_| count.set(3),
    div { class: "preview-demo-box",
        span { "{count}" }
        button { onclick: move |_| count += 1, "Increment" }
    }
}"#;

fn toc_for(page: &str) -> &'static [TocEntry] {
    match page {
        "overview" => &[
            TocEntry {
                id: "overview-hero",
                label: "Overview",
            },
            TocEntry {
                id: "architecture",
                label: "Architecture",
            },
            TocEntry {
                id: "live-preview",
                label: "Live Preview",
            },
        ],
        "installation" => &[
            TocEntry {
                id: "install-dep",
                label: "Cargo Dependency",
            },
            TocEntry {
                id: "minimal-app",
                label: "Minimal Shell",
            },
        ],
        "theming" => &[
            TocEntry {
                id: "accents",
                label: "Accent Presets",
            },
            TocEntry {
                id: "tokens",
                label: "CSS Tokens",
            },
        ],
        "docs-shell" => &[
            TocEntry {
                id: "shell-overview",
                label: "3-Column Layout",
            },
            TocEntry {
                id: "shell-props",
                label: "Props Reference",
            },
        ],
        "preview-window" => &[
            TocEntry {
                id: "window-demo",
                label: "Interactive Demo",
            },
            TocEntry {
                id: "window-props",
                label: "Props Reference",
            },
        ],
        "api-tables" => &[
            TocEntry {
                id: "table-components",
                label: "Components",
            },
            TocEntry {
                id: "code-card-demo",
                label: "CodeBlock",
            },
        ],
        _ => &[
            TocEntry {
                id: "a11y-standards",
                label: "WCAG 2.1 AA",
            },
            TocEntry {
                id: "keyboard-nav",
                label: "Keyboard UX",
            },
        ],
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut active_page = use_signal(|| "overview");
    let mut counter = use_signal(|| 3_i32);

    let current = *active_page.read();
    let toc = toc_for(current);

    rsx! {
        document::Stylesheet { href: PREVIEW_CSS }

        DocsShell {
            brand_name: "dx-docs-kit",
            version: "v0.1.0",
            github_url: "https://github.com/iamAhsanMalik/docs-kit",
            quick_install: "cargo add dx-docs-kit",
            nav_groups: NAV_GROUPS,
            nav_items: NAV_ITEMS,
            active_id: current,
            on_select: move |id| active_page.set(id),
            toc_items: toc,
            snapshot_stats: SNAPSHOT_STATS,

            match current {
                "installation" => rsx! {
                    section { id: "install-dep", class: "dx-doc-section",
                        span { class: "dx-docs-eyebrow", "Getting Started" }
                        h1 { class: "dx-h1", "Installation" }
                        p { class: "dx-lead",
                            "Add dx-docs-kit to any Dioxus 0.8 web crate. All dioxus-ui stylesheets and design tokens are bundled automatically."
                        }
                        CodeBlock { title: "Cargo.toml", code: INSTALL_CARGO }
                    }
                    section { id: "minimal-app", class: "dx-doc-section",
                        h2 { "Minimal Shell" }
                        p { "Wrap your routes or page state in DocsShell to get the sticky navbar, collapsible icon-rail sidebar, ⌘K palette, and mobile bottom sheets." }
                        CodeBlock { title: "src/main.rs", code: QUICKSTART_RS }
                    }
                },
                "theming" => rsx! {
                    section { id: "accents", class: "dx-doc-section",
                        span { class: "dx-docs-eyebrow", "Design System" }
                        h1 { class: "dx-h1", "Theming & Tokens" }
                        p { class: "dx-lead",
                            "Switch between Dark and Light modes or toggle the 4 live accent presets in the top bar. Everything updates through CSS custom properties without calling document::eval."
                        }
                        div { class: "preview-swatch-grid",
                            div { class: "preview-swatch-card",
                                div { class: "preview-swatch-bar", style: "background: #5e6ad2;" }
                                span { class: "preview-swatch-name", "Ocean" }
                                span { class: "preview-swatch-hex", "#5e6ad2" }
                            }
                            div { class: "preview-swatch-card",
                                div { class: "preview-swatch-bar", style: "background: #a1a1aa;" }
                                span { class: "preview-swatch-name", "Neutral" }
                                span { class: "preview-swatch-hex", "#e4e4e7" }
                            }
                            div { class: "preview-swatch-card",
                                div { class: "preview-swatch-bar", style: "background: #10b981;" }
                                span { class: "preview-swatch-name", "Emerald" }
                                span { class: "preview-swatch-hex", "#10b981" }
                            }
                            div { class: "preview-swatch-card",
                                div { class: "preview-swatch-bar", style: "background: #f43f5e;" }
                                span { class: "preview-swatch-name", "Rose" }
                                span { class: "preview-swatch-hex", "#f43f5e" }
                            }
                        }
                    }
                    section { id: "tokens", class: "dx-doc-section",
                        h2 { "Core CSS Variables" }
                        PartsTable { rows: THEME_PARTS }
                    }
                },
                "docs-shell" => rsx! {
                    section { id: "shell-overview", class: "dx-doc-section",
                        span { class: "dx-docs-eyebrow", "Component" }
                        h1 { class: "dx-h1", "DocsShell" }
                        p { class: "dx-lead",
                            "Full-width 3-column layout with a 256px collapsible sidebar (58px icon rail), centered editorial main column, and 244px contextual right rail."
                        }
                        div { class: "preview-callout",
                            strong { "Try it live: " }
                            "Press ⌘K / Ctrl+K to open the Command Palette, hit Enter to jump to the top match, or collapse the left sidebar into icon-rail mode."
                        }
                    }
                    section { id: "shell-props", class: "dx-doc-section",
                        h2 { "Props" }
                        PropsTable { rows: SHELL_PROPS }
                    }
                },
                "preview-window" => rsx! {
                    section { id: "window-demo", class: "dx-doc-section",
                        span { class: "dx-docs-eyebrow", "Component" }
                        h1 { class: "dx-h1", "PreviewWindow" }
                        p { class: "dx-lead",
                            "GPUI-inspired preview chrome with segmented DEMO / CODE tabs, dot-matrix stage, optional Reset trigger, and Escape-to-exit fullscreen zoom."
                        }
                        PreviewWindow {
                            title: "counter-preview.rs",
                            code: WINDOW_DEMO_CODE,
                            on_reset: move |_| counter.set(3),
                            div { class: "preview-demo-box",
                                div { class: "preview-metric-pill",
                                    span { class: "preview-metric-value", "{counter}" }
                                    span { class: "preview-metric-label", "active items" }
                                }
                                div { class: "preview-btn-row",
                                    button {
                                        r#type: "button",
                                        class: "kit-pill-btn",
                                        onclick: move |_| counter -= 1,
                                        "- Decrement"
                                    }
                                    button {
                                        r#type: "button",
                                        class: "dx-btn-primary",
                                        onclick: move |_| counter += 1,
                                        "+ Increment"
                                    }
                                }
                            }
                        }
                    }
                    section { id: "window-props", class: "dx-doc-section",
                        h2 { "Props" }
                        PropsTable { rows: WINDOW_PROPS }
                    }
                },
                "api-tables" => rsx! {
                    section { id: "table-components", class: "dx-doc-section",
                        span { class: "dx-docs-eyebrow", "Components" }
                        h1 { class: "dx-h1", "Tables & Code Cards" }
                        p { class: "dx-lead",
                            "Structured API documentation primitives with keyboard-focusable horizontal scroll regions and Geist Mono type chips."
                        }
                        PartsTable { rows: TABLE_PARTS }
                    }
                    section { id: "code-card-demo", class: "dx-doc-section",
                        h2 { "CodeBlock" }
                        CodeBlock { title: "Cargo.toml", code: INSTALL_CARGO }
                    }
                },
                "accessibility" => rsx! {
                    section { id: "a11y-standards", class: "dx-doc-section",
                        span { class: "dx-docs-eyebrow", "Reference" }
                        h1 { class: "dx-h1", "Accessibility" }
                        p { class: "dx-lead",
                            "Engineered for WCAG 2.1 AA contrast, predictable focus rings, semantic landmarks, and zero runtime script evaluation."
                        }
                        div { class: "preview-grid",
                            div { class: "preview-card",
                                span { class: "preview-card-eyebrow", "Contrast" }
                                h3 { "AA/AAA Verified Surfaces" }
                                p { "High-contrast dark (#09090b) and light (#ffffff) palettes with tuned muted text tokens." }
                            }
                            div { class: "preview-card",
                                span { class: "preview-card-eyebrow", "Zero Eval" }
                                h3 { "Pure Reactive DOM" }
                                p { "Theme, accent, search palette, and mobile sheets run strictly through Dioxus signals and CSS attributes." }
                            }
                        }
                    }
                    section { id: "keyboard-nav", class: "dx-doc-section",
                        h2 { "Keyboard Shortcuts" }
                        PartsTable {
                            rows: &[
                                PartRow { name: "⌘K / Ctrl+K", role: "Global", desc: "Toggle the quick-jump Command Palette." },
                                PartRow { name: "Enter", role: "Palette", desc: "Jump directly to the top matching page." },
                                PartRow { name: "Escape", role: "Overlay", desc: "Close active modal, mobile sheet, or fullscreen preview." },
                            ]
                        }
                    }
                },
                _ => rsx! {
                    DocsHero {
                        subtitle: "Dioxus 0.8 · dioxus-ui Design System",
                        title: "Top-notch docs for Rust & Dioxus crates.",
                        summary: "A reusable 3-column Linear & Vercel Geist documentation shell with GPUI preview windows, ⌘K quick navigation, live accent themes, and native mobile bottom sheets.",
                        command: "cargo add dx-docs-kit",
                        primary_label: "Get Started",
                        on_primary: move |_| active_page.set("installation"),
                        secondary_label: "Explore DocsShell",
                        on_secondary: move |_| active_page.set("docs-shell"),
                    }

                    section { id: "architecture", class: "dx-doc-section",
                        h2 { "Built for dioxus-ui Parity" }
                        p { "Drop a single crate into your workspace to get a cohesive, accessible documentation site ready for GitHub Pages." }
                        div { class: "preview-grid",
                            div { class: "preview-card",
                                span { class: "preview-card-eyebrow", "Layout" }
                                h3 { "3-Column + Compact Rail" }
                                p { "Edge-to-edge sidebar, centered 960px editorial stage, and sticky right rail that collapses cleanly down to mobile bottom sheets." }
                            }
                            div { class: "preview-card",
                                span { class: "preview-card-eyebrow", "Chrome" }
                                h3 { "GPUI PreviewWindow" }
                                p { "Interactive DEMO / CODE switcher, dot-grid stage, optional state reset, and Escape-aware fullscreen zoom." }
                            }
                            div { class: "preview-card",
                                span { class: "preview-card-eyebrow", "Navigation" }
                                h3 { "⌘K Command Palette" }
                                p { "Instant client-side filtering across guides, components, and APIs with Enter-to-jump keyboard navigation." }
                            }
                            div { class: "preview-card",
                                span { class: "preview-card-eyebrow", "Deploy" }
                                h3 { "GitHub Pages Ready" }
                                p { "Ships with a self-documenting preview crate and automated dx bundle workflow targeting gh-pages." }
                            }
                        }
                    }

                    section { id: "live-preview", class: "dx-doc-section",
                        h2 { "Live PreviewWindow" }
                        p { "Switch between DEMO and CODE, reset state, or expand to fullscreen right inside the shell." }
                        PreviewWindow {
                            title: "counter-preview.rs",
                            code: WINDOW_DEMO_CODE,
                            on_reset: move |_| counter.set(3),
                            div { class: "preview-demo-box",
                                div { class: "preview-metric-pill",
                                    span { class: "preview-metric-value", "{counter}" }
                                    span { class: "preview-metric-label", "active items" }
                                }
                                div { class: "preview-btn-row",
                                    button {
                                        r#type: "button",
                                        class: "kit-pill-btn",
                                        onclick: move |_| counter -= 1,
                                        "- Decrement"
                                    }
                                    button {
                                        r#type: "button",
                                        class: "dx-btn-primary",
                                        onclick: move |_| counter += 1,
                                        "+ Increment"
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}
