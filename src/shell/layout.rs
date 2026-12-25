//! 3-column documentation layout grid isolating `compact_sidebar` state from the outer shell.

use dioxus::prelude::*;

use crate::icons::NavIcon;
use crate::loader::DocsLoadingOverlay;

use super::right_rail::RightRail;
use super::sidebar::SidebarNav;
use super::types::{MobileSheet, NavEntry, RailPromo, ShellLabels, SnapshotStat, TocEntry};

#[component]
pub(super) fn DocsLayout(
    nav_groups: &'static [&'static str],
    nav_items: &'static [NavEntry],
    active_id: &'static str,
    on_select: EventHandler<&'static str>,
    toc_items: &'static [TocEntry],
    mut active_toc_id: Signal<Option<&'static str>>,
    quick_install: &'static str,
    snapshot_stats: &'static [SnapshotStat],
    ai_skill_cmd: Option<&'static str>,
    llms_txt_url: Option<&'static str>,
    rail_promo: Option<RailPromo>,
    rail_extra: Option<Element>,
    nav_icons: &'static [(&'static str, NavIcon)],
    nav_group_icons: &'static [(&'static str, NavIcon)],
    prev_entry: Option<NavEntry>,
    next_entry: Option<NavEntry>,
    labels: ShellLabels,
    compact_sidebar: Signal<bool>,
    mobile_sheet: Signal<MobileSheet>,
    loading: bool,
    loading_label: Option<&'static str>,
    footer: Option<Element>,
    children: Element,
) -> Element {
    let is_compact = *compact_sidebar.read();
    let cur_toc_id = *active_toc_id.read();

    rsx! {
        div {
            class: if is_compact { "dx-docs-layout dx-docs-layout-compact" } else { "dx-docs-layout" },
            aside { class: "dx-docs-sidebar", "aria-label": "Sidebar navigation",
                SidebarNav {
                    nav_groups,
                    nav_items,
                    active_id,
                    on_select,
                    nav_icons,
                    nav_group_icons,
                    labels,
                    compact_sidebar,
                    mobile_sheet,
                    close_mobile: false,
                }
            }
            main {
                id: "dx-main-content",
                class: "kit-main dx-docs-content",
                "aria-busy": if loading { "true" } else { "false" },
                if loading {
                    DocsLoadingOverlay { label: loading_label }
                }
                div { class: "kit-main-inner",
                    if toc_items.len() > 1 {
                        nav { class: "kit-topic-bar", "aria-label": "Page topics",
                            span { class: "kit-topic-bar-label", "{labels.on_this_page}" }
                            div { class: "kit-topic-pills",
                                for item in toc_items.iter() {
                                    {
                                        let tid = item.id;
                                        let is_active = cur_toc_id == Some(tid);
                                        rsx! {
                                            a {
                                                key: "topic-{tid}",
                                                class: if is_active { "kit-topic-pill kit-topic-pill--active" } else { "kit-topic-pill" },
                                                href: "#{tid}",
                                                onclick: move |_| active_toc_id.set(Some(tid)),
                                                "{item.label}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if !toc_items.is_empty() {
                        details { class: "kit-mobile-toc",
                            summary { class: "kit-mobile-toc-summary",
                                span { "{labels.on_this_page}" }
                                svg {
                                    width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                                    stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                    "aria-hidden": "true",
                                    polyline { points: "6 9 12 15 18 9" }
                                }
                            }
                            ul { class: "kit-mobile-toc-list",
                                for item in toc_items.iter() {
                                    li { key: "mtoc-{item.id}",
                                        a { class: "kit-toc-link", href: "#{item.id}", "{item.label}" }
                                    }
                                }
                            }
                        }
                    }

                    {children}

                    if prev_entry.is_some() || next_entry.is_some() {
                        nav { class: "dx-component-pager", "aria-label": "Page navigation",
                            if let Some(prev) = prev_entry {
                                button {
                                    r#type: "button",
                                    class: "dx-pager-card",
                                    onclick: move |_| on_select.call(prev.id),
                                    span { class: "dx-pager-dir", "← {labels.previous}" }
                                    span { class: "dx-pager-name", "{prev.label}" }
                                }
                            } else {
                                div {}
                            }
                            if let Some(next) = next_entry {
                                button {
                                    r#type: "button",
                                    class: "dx-pager-card dx-pager-next",
                                    onclick: move |_| on_select.call(next.id),
                                    span { class: "dx-pager-dir", "{labels.next} →" }
                                    span { class: "dx-pager-name", "{next.label}" }
                                }
                            }
                        }
                    }

                    if let Some(f) = footer {
                        {f}
                    }
                }
            }
            RightRail {
                toc_items,
                active_toc_id,
                quick_install,
                snapshot_stats,
                ai_skill_cmd,
                llms_txt_url,
                rail_promo,
                rail_extra,
                labels,
            }
        }
    }
}
