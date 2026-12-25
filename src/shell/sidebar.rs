//! Collapsible sidebar navigation tree with isolated filter and group-collapse state.

use std::collections::HashSet;

use dioxus::prelude::*;

use crate::icons::{NavIcon, render_nav_icon, sidebar_item_icon};

use super::types::{MobileSheet, NavEntry, PackageSection, ShellLabels};

#[component]
pub(super) fn SidebarNav(
    packages: &'static [PackageSection],
    active_package: Option<&'static str>,
    on_package_change: Option<EventHandler<&'static str>>,
    nav_groups: &'static [&'static str],
    nav_items: &'static [NavEntry],
    active_id: &'static str,
    on_select: EventHandler<&'static str>,
    nav_icons: &'static [(&'static str, NavIcon)],
    nav_group_icons: &'static [(&'static str, NavIcon)],
    labels: ShellLabels,
    mut compact_sidebar: Signal<bool>,
    mut mobile_sheet: Signal<MobileSheet>,
    close_mobile: bool,
) -> Element {
    let mut filter_query = use_signal(String::new);
    let mut collapsed_groups = use_signal(HashSet::<&'static str>::new);

    let is_compact = !close_mobile && *compact_sidebar.read();
    let q = filter_query.read().trim().to_lowercase();
    let has_filter = !q.is_empty();
    let collapsed_snapshot = collapsed_groups.read().clone();
    let any_sidebar_match = nav_items.iter().any(|item| {
        q.is_empty()
            || item.label.to_lowercase().contains(&q)
            || item.group.to_lowercase().contains(&q)
            || item.id.to_lowercase().contains(&q)
    });

    let cur_pkg_id = active_package.or_else(|| packages.first().map(|p| p.id));

    rsx! {
        if !packages.is_empty() {
            div {
                class: "dx-package-switcher",
                role: "tablist",
                "aria-label": "Documentation packages",
                for pkg in packages.iter() {
                    {
                        let pid = pkg.id;
                        let is_sel = cur_pkg_id == Some(pid);
                        let tip = pkg.description.unwrap_or(pkg.label);
                        rsx! {
                            button {
                                key: "pkg-{pid}",
                                r#type: "button",
                                role: "tab",
                                title: "{tip}",
                                "aria-selected": if is_sel { "true" } else { "false" },
                                class: if is_sel {
                                    "dx-package-tab dx-package-tab--active"
                                } else {
                                    "dx-package-tab"
                                },
                                onclick: move |_| {
                                    if let Some(cb) = on_package_change {
                                        cb.call(pid);
                                    }
                                },
                                if let Some(icon) = pkg.icon {
                                    span { class: "dx-package-tab-icon", "aria-hidden": "true",
                                        {render_nav_icon(icon)}
                                    }
                                }
                                span { class: "dx-package-tab-label", "{pkg.label}" }
                                if let Some(badge) = pkg.badge {
                                    span { class: "dx-package-tab-badge", "{badge}" }
                                }
                            }
                        }
                    }
                }
            }
        }
        div { class: "dx-sidebar-toolbar",
            div { class: "dx-sidebar-filter-wrap",
                svg {
                    class: "dx-sidebar-filter-icon",
                    width: "13",
                    height: "13",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    "aria-hidden": "true",
                    circle { cx: "11", cy: "11", r: "8" }
                    line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
                }
                input {
                    class: "dx-sidebar-filter",
                    r#type: "search",
                    placeholder: "{labels.sidebar_filter}",
                    "aria-label": "Filter documentation navigation",
                    value: "{filter_query}",
                    oninput: move |evt| filter_query.set(evt.value()),
                }
                if has_filter {
                    button {
                        r#type: "button",
                        class: "dx-sidebar-filter-clear",
                        title: "Clear filter",
                        "aria-label": "Clear filter",
                        onclick: move |_| filter_query.set(String::new()),
                        svg {
                            width: "12",
                            height: "12",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2.2",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            "aria-hidden": "true",
                            line { x1: "18", y1: "6", x2: "6", y2: "18" }
                            line { x1: "6", y1: "6", x2: "18", y2: "18" }
                        }
                    }
                }
            }
            if !close_mobile {
                button {
                    r#type: "button",
                    class: "dx-sidebar-compact-btn",
                    title: if is_compact { "Expand sidebar" } else { "Collapse sidebar" },
                    "aria-label": if is_compact { "Expand sidebar" } else { "Collapse sidebar" },
                    "aria-pressed": if is_compact { "true" } else { "false" },
                    onclick: move |_| {
                        let next = !*compact_sidebar.peek();
                        compact_sidebar.set(next);
                    },
                    svg {
                        width: "15",
                        height: "15",
                        view_box: "0 0 24 24",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "1.8",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                        line { x1: "9", y1: "3", x2: "9", y2: "21" }
                    }
                }
            }
        }
        nav { class: "dx-docs-sidebar-scroll", "aria-label": "Documentation navigation",
            if !any_sidebar_match {
                div { class: "dx-sidebar-empty",
                    span { "{labels.palette_empty}" }
                    button {
                        r#type: "button",
                        class: "kit-pill-btn",
                        onclick: move |_| filter_query.set(String::new()),
                        "Clear filter"
                    }
                }
            } else {
                for group in nav_groups.iter() {
                    {
                        let g = *group;
                        let is_collapsed =
                            !is_compact && collapsed_snapshot.contains(g) && q.is_empty();
                        let items: Vec<NavEntry> = nav_items
                            .iter()
                            .copied()
                            .filter(|item| {
                                item.group == g
                                    && (q.is_empty()
                                        || item.label.to_lowercase().contains(&q)
                                        || item.group.to_lowercase().contains(&q)
                                        || item.id.to_lowercase().contains(&q))
                            })
                            .collect();
                        let count = items.len();
                        let contains_active = items.iter().any(|item| item.id == active_id);
                        rsx! {
                            if !items.is_empty() {
                                div { key: "{g}", class: "dx-docs-sidebar-section",
                                    button {
                                        r#type: "button",
                                        class: if contains_active && is_collapsed {
                                            "dx-sidebar-cat-btn dx-sidebar-cat-btn--has-active"
                                        } else {
                                            "dx-sidebar-cat-btn"
                                        },
                                        "aria-expanded": if is_collapsed { "false" } else { "true" },
                                        onclick: move |_| {
                                            let mut set = collapsed_groups.write();
                                            if !set.remove(g) {
                                                set.insert(g);
                                            }
                                        },
                                        span { class: "dx-sidebar-cat-left",
                                            svg {
                                                class: if is_collapsed {
                                                    "dx-sidebar-chevron"
                                                } else {
                                                    "dx-sidebar-chevron dx-sidebar-chevron--open"
                                                },
                                                width: "12",
                                                height: "12",
                                                view_box: "0 0 24 24",
                                                fill: "none",
                                                stroke: "currentColor",
                                                stroke_width: "2.2",
                                                stroke_linecap: "round",
                                                stroke_linejoin: "round",
                                                "aria-hidden": "true",
                                                polyline { points: "9 18 15 12 9 6" }
                                            }
                                            if let Some((_, group_icon)) = nav_group_icons.iter().find(|(k, _)| *k == g) {
                                                span { class: "dx-sidebar-group-icon", "aria-hidden": "true",
                                                    {render_nav_icon(*group_icon)}
                                                }
                                            }
                                            span { class: "dx-docs-sidebar-heading", "{g}" }
                                        }
                                        span { class: "dx-sidebar-cat-meta",
                                            if contains_active && is_collapsed {
                                                span { class: "dx-sidebar-active-dot", "aria-hidden": "true" }
                                            }
                                            span { class: "dx-sidebar-group-count", "{count}" }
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
                                                            title: "{item.label}",
                                                            class: if is_active {
                                                                "dx-docs-sidebar-link dx-docs-sidebar-link-active"
                                                            } else {
                                                                "dx-docs-sidebar-link"
                                                            },
                                                            "aria-current": is_active.then_some("page"),
                                                            onclick: move |_| {
                                                                on_select.call(id);
                                                                if close_mobile {
                                                                    mobile_sheet.set(MobileSheet::None);
                                                                }
                                                            },
                                                            span { class: "dx-sidebar-item-icon", "aria-hidden": "true",
                                                                {sidebar_item_icon(id, nav_icons)}
                                                            }
                                                            span { class: "dx-sidebar-item-label", "{item.label}" }
                                                            if let Some(badge) = item.badge {
                                                                span { class: "dx-sidebar-item-badge", "{badge}" }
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
    }
}
