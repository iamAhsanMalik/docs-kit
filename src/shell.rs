//! Exact `dioxus-ui` 3-column documentation shell powered by `linear-shell.css`,
//! `main.css`, and `hero.css` with `⌘K` Command Palette, collapsible sidebar,
//! 4 live accent dots, and crisp inline SVG icons (zero `document::eval`).

use std::collections::HashSet;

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
    /// Display label in the sidebar and `⌘K` palette.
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

/// Reusable 3-column documentation shell matching `iamahsanmalik.github.io/dioxus-ui/`.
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
    /// Callback invoked when the user selects a page from sidebar, navbar, or `⌘K`.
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
    let mut cmd_open = use_signal(|| false);
    let mut cmd_query = use_signal(String::new);
    let mut compact_sidebar = use_signal(|| false);
    let mut mobile_open = use_signal(|| false);
    let mut collapsed_groups = use_signal(HashSet::<&'static str>::new);

    let cur_theme = *theme.read();
    let cur_accent = *accent.read();
    let is_light = cur_theme == ColorTheme::Light;
    let is_compact = *compact_sidebar.read();
    let is_mobile = *mobile_open.read();
    let is_cmd = *cmd_open.read();
    let q = filter_query.read().trim().to_lowercase();
    let cq = cmd_query.read().trim().to_lowercase();

    let home_id = nav_items.first().map(|n| n.id).unwrap_or("overview");
    let first_api_id = nav_items
        .iter()
        .find(|n| n.group.to_lowercase().contains("api"))
        .map(|n| n.id)
        .unwrap_or(home_id);
    let first_doc_id = nav_items.get(1).map(|n| n.id).unwrap_or(home_id);

    let cmd_matches: Vec<NavEntry> = nav_items
        .iter()
        .copied()
        .filter(|item| {
            cq.is_empty()
                || item.label.to_lowercase().contains(&cq)
                || item.group.to_lowercase().contains(&cq)
        })
        .collect();

    let render_sidebar_nav = |close_mobile: bool| {
        let collapsed_snapshot = collapsed_groups.read().clone();
        rsx! {
            div { class: "dx-sidebar-toolbar",
                input {
                    r#type: "search",
                    class: "dx-sidebar-filter",
                    placeholder: "Filter...",
                    "aria-label": "Filter documentation navigation",
                    value: "{filter_query}",
                    oninput: move |evt| filter_query.set(evt.value()),
                }
                if !close_mobile {
                    button {
                        r#type: "button",
                        class: "dx-sidebar-compact-btn",
                        title: if is_compact { "Expand sidebar" } else { "Collapse sidebar" },
                        "aria-label": if is_compact { "Expand sidebar" } else { "Collapse sidebar" },
                        "aria-pressed": if is_compact { "true" } else { "false" },
                        onclick: move |_| {
                            let next = !*compact_sidebar.read();
                            compact_sidebar.set(next);
                        },
                        svg {
                            width: "15",
                            height: "15",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            "aria-hidden": "true",
                            rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                            line { x1: "9", y1: "3", x2: "9", y2: "21" }
                        }
                    }
                }
            }
            nav { class: "dx-docs-sidebar-scroll", "aria-label": "Documentation navigation",
                for group in nav_groups.iter() {
                    {
                        let g = *group;
                        let is_collapsed = collapsed_snapshot.contains(g) && q.is_empty();
                        let items: Vec<NavEntry> = nav_items
                            .iter()
                            .copied()
                            .filter(|item| {
                                item.group == g
                                    && (q.is_empty()
                                        || item.label.to_lowercase().contains(&q)
                                        || item.group.to_lowercase().contains(&q))
                            })
                            .collect();
                        let count = items.len();
                        rsx! {
                            if !items.is_empty() {
                                div { key: "{g}", class: "dx-docs-sidebar-section",
                                    button {
                                        r#type: "button",
                                        class: "dx-sidebar-cat-btn",
                                        "aria-expanded": if is_collapsed { "false" } else { "true" },
                                        onclick: move |_| {
                                            let mut set = collapsed_groups.write();
                                            if !set.remove(g) {
                                                set.insert(g);
                                            }
                                        },
                                        span { class: "dx-docs-sidebar-heading", "{g}" }
                                        span { class: "dx-sidebar-cat-meta",
                                            span { class: "dx-sidebar-cat-count", "{count}" }
                                            span { class: "dx-sidebar-cat-toggle", "aria-hidden": "true",
                                                if is_collapsed { "▸" } else { "▾" }
                                            }
                                        }
                                    }
                                    if !is_collapsed {
                                        div { class: "dx-sidebar-cat-items",
                                            for item in items.iter() {
                                                {
                                                    let id = item.id;
                                                    let is_active = active_id == id;
                                                    rsx! {
                                                        button {
                                                            key: "{id}",
                                                            r#type: "button",
                                                            class: if is_active {
                                                                "dx-docs-sidebar-link dx-docs-sidebar-link-active"
                                                            } else {
                                                                "dx-docs-sidebar-link"
                                                            },
                                                            "aria-current": if is_active { "page" } else { "false" },
                                                            onclick: move |_| {
                                                                on_select.call(id);
                                                                if close_mobile {
                                                                    mobile_open.set(false);
                                                                }
                                                            },
                                                            span { class: "dx-sidebar-link-main",
                                                                svg {
                                                                    class: "dx-sidebar-item-icon",
                                                                    width: "14",
                                                                    height: "14",
                                                                    view_box: "0 0 24 24",
                                                                    fill: "none",
                                                                    stroke: "currentColor",
                                                                    stroke_width: "2",
                                                                    "aria-hidden": "true",
                                                                    rect { x: "3", y: "12", width: "4", height: "9", rx: "1" }
                                                                    rect { x: "10", y: "7", width: "4", height: "14", rx: "1" }
                                                                    rect { x: "17", y: "3", width: "4", height: "18", rx: "1" }
                                                                }
                                                                span { class: "dx-sidebar-link-label", "{item.label}" }
                                                            }
                                                            if let Some(badge) = item.badge {
                                                                span { class: "dx-sidebar-count-pill", "{badge}" }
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

    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        document::Stylesheet { href: LINEAR_SHELL_CSS }
        document::Stylesheet { href: HERO_CSS }
        document::Stylesheet { href: KIT_BRIDGE_CSS }

        div {
            class: "dx-app-shell kit-app-shell",
            "data-theme": cur_theme.as_str(),
            "data-accent": cur_accent.as_str(),
            onkeydown: move |evt| {
                if evt.key() == Key::Named(NamedKey::Escape) {
                    if *cmd_open.read() {
                        cmd_open.set(false);
                    }
                    if *mobile_open.read() {
                        mobile_open.set(false);
                    }
                } else if (evt.modifiers().ctrl() || evt.modifiers().meta())
                    && matches!(evt.key(), Key::Character(ref c) if c.eq_ignore_ascii_case("k"))
                {
                    evt.prevent_default();
                    let next = !*cmd_open.read();
                    cmd_open.set(next);
                }
            },

            header { class: "dx-preview-navbar",
                div { class: "dx-navbar-inner",
                    div { class: "dx-navbar-primary",
                        button {
                            r#type: "button",
                            class: "dx-icon-btn kit-mobile-btn",
                            "aria-label": "Toggle documentation menu",
                            "aria-expanded": if is_mobile { "true" } else { "false" },
                            onclick: move |_| {
                                let cur = *mobile_open.read();
                                mobile_open.set(!cur);
                            },
                            svg {
                                width: "16",
                                height: "16",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                "aria-hidden": "true",
                                line { x1: "3", y1: "6", x2: "21", y2: "6" }
                                line { x1: "3", y1: "12", x2: "21", y2: "12" }
                                line { x1: "3", y1: "18", x2: "21", y2: "18" }
                            }
                        }
                        button {
                            r#type: "button",
                            class: "dx-navbar-brand",
                            onclick: move |_| {
                                on_select.call(home_id);
                                mobile_open.set(false);
                            },
                            svg {
                                width: "22",
                                height: "22",
                                view_box: "0 0 32 32",
                                "aria-hidden": "true",
                                rect { width: "32", height: "32", rx: "8", fill: "#101013", stroke: "#232329", stroke_width: "1.5" }
                                rect { x: "6", y: "17", width: "4.5", height: "9", rx: "1.5", fill: "#5e6ad2" }
                                rect { x: "13.75", y: "11", width: "4.5", height: "15", rx: "1.5", fill: "#38bdf8" }
                                rect { x: "21.5", y: "6", width: "4.5", height: "20", rx: "1.5", fill: "#10b981" }
                            }
                            span { "{brand_name}" }
                        }
                        span { class: "dx-version-badge", "{version}" }
                        nav { class: "dx-navbar-nav", "aria-label": "Top links",
                            button {
                                r#type: "button",
                                class: if active_id == home_id { "dx-navbar-link dx-navbar-link-active" } else { "dx-navbar-link" },
                                onclick: move |_| on_select.call(home_id),
                                "Showcase"
                            }
                            button {
                                r#type: "button",
                                class: if active_id == first_doc_id { "dx-navbar-link dx-navbar-link-active" } else { "dx-navbar-link" },
                                onclick: move |_| on_select.call(first_doc_id),
                                "Docs"
                            }
                            button {
                                r#type: "button",
                                class: if active_id == first_api_id { "dx-navbar-link dx-navbar-link-active" } else { "dx-navbar-link" },
                                onclick: move |_| on_select.call(first_api_id),
                                "API"
                            }
                        }
                    }

                    div { class: "dx-navbar-utilities",
                        if let Some(extra) = header_extra {
                            {extra}
                        }
                        button {
                            r#type: "button",
                            class: "dx-search-trigger",
                            "aria-label": "Search documentation (Ctrl+K)",
                            onclick: move |_| {
                                cmd_query.set(String::new());
                                cmd_open.set(true);
                            },
                            span { class: "dx-search-trigger-left",
                                svg {
                                    width: "13",
                                    height: "13",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    "aria-hidden": "true",
                                    circle { cx: "11", cy: "11", r: "8" }
                                    line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
                                }
                                span { "Search docs..." }
                            }
                            kbd { class: "dx-kbd", "⌘K" }
                        }
                        div {
                            class: "dx-accent-group",
                            role: "group",
                            "aria-label": "Accent color theme",
                            button {
                                r#type: "button",
                                class: if cur_accent == AccentTheme::Neutral { "dx-accent-dot dx-accent-dot-neutral dx-accent-dot-active" } else { "dx-accent-dot dx-accent-dot-neutral" },
                                "aria-label": "Neutral accent",
                                "aria-pressed": if cur_accent == AccentTheme::Neutral { "true" } else { "false" },
                                onclick: move |_| accent.set(AccentTheme::Neutral),
                            }
                            button {
                                r#type: "button",
                                class: if cur_accent == AccentTheme::Ocean { "dx-accent-dot dx-accent-dot-ocean dx-accent-dot-active" } else { "dx-accent-dot dx-accent-dot-ocean" },
                                "aria-label": "Ocean accent",
                                "aria-pressed": if cur_accent == AccentTheme::Ocean { "true" } else { "false" },
                                onclick: move |_| accent.set(AccentTheme::Ocean),
                            }
                            button {
                                r#type: "button",
                                class: if cur_accent == AccentTheme::Emerald { "dx-accent-dot dx-accent-dot-emerald dx-accent-dot-active" } else { "dx-accent-dot dx-accent-dot-emerald" },
                                "aria-label": "Emerald accent",
                                "aria-pressed": if cur_accent == AccentTheme::Emerald { "true" } else { "false" },
                                onclick: move |_| accent.set(AccentTheme::Emerald),
                            }
                            button {
                                r#type: "button",
                                class: if cur_accent == AccentTheme::Rose { "dx-accent-dot dx-accent-dot-rose dx-accent-dot-active" } else { "dx-accent-dot dx-accent-dot-rose" },
                                "aria-label": "Rose accent",
                                "aria-pressed": if cur_accent == AccentTheme::Rose { "true" } else { "false" },
                                onclick: move |_| accent.set(AccentTheme::Rose),
                            }
                        }
                        a {
                            class: "dx-icon-btn",
                            href: "{github_url}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "aria-label": "Open GitHub repository",
                            svg {
                                width: "16",
                                height: "16",
                                view_box: "0 0 24 24",
                                fill: "currentColor",
                                "aria-hidden": "true",
                                path { d: "M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.57.1.78-.25.78-.55v-1.94c-3.2.7-3.88-1.54-3.88-1.54-.52-1.33-1.28-1.68-1.28-1.68-1.05-.72.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.7 1.26 3.36.96.1-.75.4-1.26.73-1.55-2.55-.29-5.24-1.28-5.24-5.68 0-1.25.45-2.28 1.19-3.08-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.17 1.18a11.03 11.03 0 0 1 5.78 0c2.2-1.49 3.17-1.18 3.17-1.18.63 1.59.23 2.76.11 3.05.74.8 1.19 1.83 1.19 3.08 0 4.41-2.69 5.39-5.25 5.67.41.36.78 1.06.78 2.14v3.17c0 .31.21.66.79.55A11.51 11.51 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5Z" }
                            }
                        }
                        button {
                            r#type: "button",
                            class: "dx-dark-mode-toggle",
                            "data-testid": "toggle-theme",
                            "aria-label": if is_light { "Switch to dark theme" } else { "Switch to light theme" },
                            "aria-pressed": if is_light { "true" } else { "false" },
                            onclick: move |_| {
                                let next = theme.read().toggle();
                                theme.set(next);
                            },
                            if is_light {
                                svg {
                                    width: "16",
                                    height: "16",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    "aria-hidden": "true",
                                    path { d: "M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" }
                                }
                            } else {
                                svg {
                                    width: "16",
                                    height: "16",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    "aria-hidden": "true",
                                    circle { cx: "12", cy: "12", r: "5" }
                                    line { x1: "12", y1: "1", x2: "12", y2: "3" }
                                    line { x1: "12", y1: "21", x2: "12", y2: "23" }
                                    line { x1: "4.22", y1: "4.22", x2: "5.64", y2: "5.64" }
                                    line { x1: "18.36", y1: "18.36", x2: "19.78", y2: "19.78" }
                                    line { x1: "1", y1: "12", x2: "3", y2: "12" }
                                    line { x1: "21", y1: "12", x2: "23", y2: "12" }
                                    line { x1: "4.22", y1: "19.78", x2: "5.64", y2: "18.36" }
                                    line { x1: "18.36", y1: "5.64", x2: "19.78", y2: "4.22" }
                                }
                            }
                        }
                    }
                }
            }

            if is_cmd {
                div {
                    class: "kit-cmd-backdrop",
                    onclick: move |_| cmd_open.set(false),
                    div {
                        class: "kit-cmd-dialog",
                        role: "dialog",
                        "aria-modal": "true",
                        "aria-label": "Search documentation",
                        onclick: move |evt| evt.stop_propagation(),
                        div { class: "kit-cmd-head",
                            input {
                                r#type: "search",
                                class: "kit-cmd-input",
                                placeholder: "Jump to chart, guide, or API...",
                                autofocus: true,
                                value: "{cmd_query}",
                                oninput: move |evt| cmd_query.set(evt.value()),
                            }
                            button {
                                r#type: "button",
                                class: "kit-pill-btn",
                                onclick: move |_| cmd_open.set(false),
                                "Esc"
                            }
                        }
                        div { class: "kit-cmd-list",
                            for item in cmd_matches.iter() {
                                {
                                    let id = item.id;
                                    rsx! {
                                        button {
                                            key: "cmd-{id}",
                                            r#type: "button",
                                            class: "kit-cmd-item",
                                            onclick: move |_| {
                                                on_select.call(id);
                                                cmd_open.set(false);
                                            },
                                            span { "{item.label}" }
                                            span { class: "kit-cmd-group", "{item.group}" }
                                        }
                                    }
                                }
                            }
                            if cmd_matches.is_empty() {
                                div { class: "kit-cmd-empty", "No matching documentation pages." }
                            }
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
                        {render_sidebar_nav(true)}
                    }
                }
            }

            div {
                class: if is_compact { "dx-docs-layout dx-docs-layout-compact" } else { "dx-docs-layout" },
                aside { class: "dx-docs-sidebar", "aria-label": "Sidebar navigation",
                    {render_sidebar_nav(false)}
                }
                main { class: "kit-main",
                    {children}
                }
                aside { class: "dx-right-panel kit-rail", "aria-label": "On this page",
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
