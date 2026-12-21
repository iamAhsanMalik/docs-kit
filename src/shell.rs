//! 3-column `dioxus-ui` documentation shell (`DocsShell`).

use dioxus::prelude::*;

use crate::theme::{AccentTheme, ColorTheme};

const MAIN_CSS: Asset = asset!("/assets/main.css");
const LINEAR_SHELL_CSS: Asset = asset!("/assets/linear-shell.css");
const HERO_CSS: Asset = asset!("/assets/hero.css");
const KIT_BRIDGE_CSS: Asset = asset!("/assets/kit-bridge.css");

/// Sidebar navigation entry.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct NavEntry {
    /// Unique string identifier passed back to `on_select`.
    pub id: &'static str,
    /// Display label in the sidebar.
    pub label: &'static str,
    /// Group heading this item belongs to.
    pub group: &'static str,
    /// Optional pill badge (e.g. `"15"`, `"3D"`, `"AA"`).
    pub badge: Option<&'static str>,
}

/// Right-rail `ON THIS PAGE` anchor item.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TocEntry {
    /// HTML element `id` without leading `#`.
    pub id: &'static str,
    /// Visible link label.
    pub label: &'static str,
}

/// Right-rail `LIBRARY SNAPSHOT` metric row.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SnapshotStat {
    /// Metric label (e.g. `"ChartKinds"`).
    pub label: &'static str,
    /// Metric value (e.g. `"15"`).
    pub value: &'static str,
}

/// Reusable 3-column documentation shell powered by `dioxus-ui`'s verbatim stylesheets.
#[component]
pub fn DocsShell(
    /// Brand title shown in the top-left navbar.
    brand_name: &'static str,
    /// Version pill shown next to the brand (e.g. `"v0.8"`).
    version: &'static str,
    /// GitHub repository URL.
    github_url: &'static str,
    /// Quick install command displayed in the right rail.
    quick_install: &'static str,
    /// Ordered sidebar group headings.
    nav_groups: &'static [&'static str],
    /// Sidebar navigation entries.
    nav_items: &'static [NavEntry],
    /// Currently active navigation entry `id`.
    active_id: &'static str,
    /// Callback invoked when the user clicks a sidebar item or the brand logo.
    on_select: EventHandler<&'static str>,
    /// Current page's `ON THIS PAGE` anchor links.
    toc_items: &'static [TocEntry],
    /// Key/value rows shown in the right-rail `LIBRARY SNAPSHOT` card.
    snapshot_stats: &'static [SnapshotStat],
    /// Optional extra controls rendered in the top-right navbar before the accent picker.
    #[props(default)]
    header_extra: Option<Element>,
    /// Main documentation page content.
    children: Element,
) -> Element {
    let mut theme = use_signal(|| ColorTheme::Dark);
    let mut accent = use_signal(|| AccentTheme::Ocean);
    let mut filter_query = use_signal(String::new);
    let mut mobile_open = use_signal(|| false);

    let cur_theme = *theme.read();
    let cur_accent = *accent.read();
    let is_light = cur_theme == ColorTheme::Light;
    let is_mobile = *mobile_open.read();
    let q = filter_query.read().trim().to_lowercase();

    let render_nav = |close_mobile: bool| {
        rsx! {
            input {
                r#type: "search",
                class: "kit-filter-input",
                placeholder: "Filter...",
                "aria-label": "Filter documentation navigation",
                value: "{filter_query}",
                oninput: move |evt| filter_query.set(evt.value()),
            }
            nav { "aria-label": "Documentation navigation",
                for group in nav_groups.iter() {
                    {
                        let items: Vec<NavEntry> = nav_items
                            .iter()
                            .copied()
                            .filter(|item| {
                                item.group == *group
                                    && (q.is_empty()
                                        || item.label.to_lowercase().contains(&q)
                                        || item.group.to_lowercase().contains(&q))
                            })
                            .collect();
                        let count = items.len();
                        rsx! {
                            if !items.is_empty() {
                                div { key: "{group}", class: "kit-nav-group",
                                    div { class: "kit-nav-group-head",
                                        span { class: "kit-nav-group-title", "{group}" }
                                        span { class: "kit-nav-group-count", "{count}" }
                                    }
                                    ul { class: "kit-nav-list",
                                        for item in items.iter() {
                                            {
                                                let id = item.id;
                                                let is_active = active_id == id;
                                                rsx! {
                                                    li { key: "{id}",
                                                        button {
                                                            r#type: "button",
                                                            class: if is_active {
                                                                "kit-nav-link kit-nav-link-active"
                                                            } else {
                                                                "kit-nav-link"
                                                            },
                                                            "aria-current": if is_active { "page" } else { "false" },
                                                            onclick: move |_| {
                                                                on_select.call(id);
                                                                if close_mobile {
                                                                    mobile_open.set(false);
                                                                }
                                                            },
                                                            span { "{item.label}" }
                                                            if let Some(badge) = item.badge {
                                                                span { class: "kit-nav-badge", "{badge}" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };

    let home_id = nav_items.first().map(|n| n.id).unwrap_or("overview");

    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        document::Stylesheet { href: LINEAR_SHELL_CSS }
        document::Stylesheet { href: HERO_CSS }
        document::Stylesheet { href: KIT_BRIDGE_CSS }

        div {
            class: "kit-app-shell",
            "data-theme": cur_theme.as_str(),
            "data-accent": cur_accent.as_str(),
            onkeydown: move |evt| {
                if *mobile_open.read() && evt.key() == Key::Named(NamedKey::Escape) {
                    mobile_open.set(false);
                }
            },

            header { class: "kit-navbar",
                div { class: "kit-navbar-inner",
                    div { class: "kit-navbar-left",
                        button {
                            r#type: "button",
                            class: "kit-pill-btn kit-mobile-btn",
                            "aria-label": "Toggle documentation menu",
                            "aria-expanded": if is_mobile { "true" } else { "false" },
                            onclick: move |_| {
                                let cur = *mobile_open.read();
                                mobile_open.set(!cur);
                            },
                            "☰"
                        }
                        button {
                            r#type: "button",
                            class: "kit-brand",
                            onclick: move |_| {
                                on_select.call(home_id);
                                mobile_open.set(false);
                            },
                            span { class: "kit-brand-name", "{brand_name}" }
                        }
                        span { class: "kit-version-chip", "{version}" }
                    }

                    div { class: "kit-navbar-right",
                        if let Some(extra) = header_extra {
                            {extra}
                        }
                        div {
                            class: "kit-accent-picker",
                            role: "group",
                            "aria-label": "Accent color theme",
                            button {
                                r#type: "button",
                                class: if cur_accent == AccentTheme::Ocean { "kit-swatch-btn kit-swatch-btn-active" } else { "kit-swatch-btn" },
                                "aria-label": "Ocean accent",
                                "aria-pressed": if cur_accent == AccentTheme::Ocean { "true" } else { "false" },
                                onclick: move |_| accent.set(AccentTheme::Ocean),
                                span { class: "kit-swatch-dot kit-swatch-ocean", "aria-hidden": "true" }
                            }
                            button {
                                r#type: "button",
                                class: if cur_accent == AccentTheme::Neutral { "kit-swatch-btn kit-swatch-btn-active" } else { "kit-swatch-btn" },
                                "aria-label": "Neutral accent",
                                "aria-pressed": if cur_accent == AccentTheme::Neutral { "true" } else { "false" },
                                onclick: move |_| accent.set(AccentTheme::Neutral),
                                span { class: "kit-swatch-dot kit-swatch-neutral", "aria-hidden": "true" }
                            }
                            button {
                                r#type: "button",
                                class: if cur_accent == AccentTheme::Emerald { "kit-swatch-btn kit-swatch-btn-active" } else { "kit-swatch-btn" },
                                "aria-label": "Emerald accent",
                                "aria-pressed": if cur_accent == AccentTheme::Emerald { "true" } else { "false" },
                                onclick: move |_| accent.set(AccentTheme::Emerald),
                                span { class: "kit-swatch-dot kit-swatch-emerald", "aria-hidden": "true" }
                            }
                            button {
                                r#type: "button",
                                class: if cur_accent == AccentTheme::Rose { "kit-swatch-btn kit-swatch-btn-active" } else { "kit-swatch-btn" },
                                "aria-label": "Rose accent",
                                "aria-pressed": if cur_accent == AccentTheme::Rose { "true" } else { "false" },
                                onclick: move |_| accent.set(AccentTheme::Rose),
                                span { class: "kit-swatch-dot kit-swatch-rose", "aria-hidden": "true" }
                            }
                        }
                        button {
                            r#type: "button",
                            class: "kit-pill-btn",
                            "data-testid": "toggle-theme",
                            "aria-pressed": if is_light { "true" } else { "false" },
                            onclick: move |_| {
                                let next = theme.read().toggle();
                                theme.set(next);
                            },
                            if is_light { "Dark" } else { "Light" }
                        }
                        a {
                            class: "kit-pill-btn",
                            href: "{github_url}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "GitHub"
                        }
                    }
                }
            }

            if is_mobile {
                div {
                    class: "kit-mobile-backdrop",
                    onclick: move |_| mobile_open.set(false),
                    aside {
                        class: "kit-mobile-drawer",
                        "aria-label": "Mobile documentation menu",
                        onclick: move |evt| evt.stop_propagation(),
                        div { class: "kit-mobile-head",
                            span { class: "kit-brand-name", "{brand_name}" }
                            button {
                                r#type: "button",
                                class: "kit-pill-btn",
                                onclick: move |_| mobile_open.set(false),
                                "Close"
                            }
                        }
                        {render_nav(true)}
                    }
                }
            }

            div { class: "kit-shell-grid",
                aside { class: "kit-sidebar", "aria-label": "Sidebar navigation",
                    {render_nav(false)}
                }
                main { class: "kit-main",
                    {children}
                }
                aside { class: "kit-rail", "aria-label": "On this page",
                    div { class: "kit-rail-section",
                        div { class: "kit-rail-title", "ON THIS PAGE" }
                        ul { class: "kit-toc-list",
                            for item in toc_items.iter() {
                                li { key: "{item.id}",
                                    a { class: "kit-toc-link", href: "#{item.id}", "{item.label}" }
                                }
                            }
                        }
                    }
                    div { class: "kit-rail-section",
                        div { class: "kit-rail-title", "QUICK INSTALL" }
                        code { class: "kit-rail-cmd", "{quick_install}" }
                    }
                    if !snapshot_stats.is_empty() {
                        div { class: "kit-rail-section",
                            div { class: "kit-rail-title", "LIBRARY SNAPSHOT" }
                            div { class: "kit-snapshot-card",
                                for stat in snapshot_stats.iter() {
                                    div { key: "{stat.label}", class: "kit-snapshot-row",
                                        span { "{stat.label}" }
                                        strong { "{stat.value}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
