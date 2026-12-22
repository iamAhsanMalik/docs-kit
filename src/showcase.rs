//! Category-filtered, searchable visual component/feature showcase grid.

use dioxus::prelude::*;

/// Item displayed inside [`ShowcaseGrid`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ShowcaseItem {
    /// Target page ID passed to `on_select` when clicked.
    pub id: &'static str,
    /// Card heading (e.g. `"Button"`, `"Area Chart"`, `"Command Palette"`).
    pub title: &'static str,
    /// Category label used for tab filtering (e.g. `"Layout"`, `"Charts"`, `"Inputs"`).
    pub category: &'static str,
    /// Concise 1–2 line summary.
    pub description: &'static str,
    /// Optional pill badge (e.g. `"New"`, `"3D"`, `"RTL"`, `"AA"`).
    pub badge: Option<&'static str>,
}

/// Interactive category-tabbed & searchable catalog grid.
#[component]
pub fn ShowcaseGrid(
    /// Ordered category names (`"All"` is prepended automatically).
    categories: &'static [&'static str],
    /// Items to render in the grid.
    items: &'static [ShowcaseItem],
    /// Callback invoked with `item.id` when the user clicks a card.
    on_select: EventHandler<&'static str>,
    /// Optional search input placeholder.
    #[props(default = "Filter showcase...")]
    search_placeholder: &'static str,
) -> Element {
    let mut selected_cat = use_signal(|| "All");
    let mut query = use_signal(String::new);

    let active_cat = *selected_cat.read();
    let q = query.read().trim().to_lowercase();
    let has_query = !q.is_empty();

    let filtered: Vec<ShowcaseItem> = items
        .iter()
        .copied()
        .filter(|item| {
            let cat_ok = active_cat == "All" || item.category == active_cat;
            let q_ok = q.is_empty()
                || item.title.to_lowercase().contains(&q)
                || item.description.to_lowercase().contains(&q)
                || item.category.to_lowercase().contains(&q);
            cat_ok && q_ok
        })
        .collect();

    rsx! {
        div { class: "kit-showcase-wrap",
            div { class: "kit-showcase-controls",
                div { class: "kit-showcase-search-wrap",
                    svg {
                        class: "kit-showcase-search-icon",
                        width: "14",
                        height: "14",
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
                        class: "kit-showcase-search",
                        r#type: "search",
                        placeholder: "{search_placeholder}",
                        "aria-label": "Filter showcase items",
                        value: "{query}",
                        oninput: move |evt| query.set(evt.value()),
                    }
                    if has_query {
                        button {
                            r#type: "button",
                            class: "kit-showcase-search-clear",
                            title: "Clear search",
                            "aria-label": "Clear showcase search",
                            onclick: move |_| query.set(String::new()),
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
                div { class: "kit-showcase-tabs", role: "tablist", "aria-label": "Showcase categories",
                    button {
                        r#type: "button",
                        role: "tab",
                        class: if active_cat == "All" { "kit-showcase-tab kit-showcase-tab--active" } else { "kit-showcase-tab" },
                        "aria-selected": if active_cat == "All" { "true" } else { "false" },
                        onclick: move |_| selected_cat.set("All"),
                        "All ({items.len()})"
                    }
                    for cat in categories.iter() {
                        {
                            let c = *cat;
                            let is_active = active_cat == c;
                            rsx! {
                                button {
                                    key: "{c}",
                                    r#type: "button",
                                    role: "tab",
                                    class: if is_active { "kit-showcase-tab kit-showcase-tab--active" } else { "kit-showcase-tab" },
                                    "aria-selected": if is_active { "true" } else { "false" },
                                    onclick: move |_| selected_cat.set(c),
                                    "{c}"
                                }
                            }
                        }
                    }
                }
            }

            if filtered.is_empty() {
                div { class: "kit-showcase-empty", "No showcase items match your filter." }
            } else {
                div { class: "kit-showcase-grid",
                    for item in filtered.iter() {
                        {
                            let id = item.id;
                            rsx! {
                                ShowcaseCard {
                                    key: "{id}",
                                    title: item.title,
                                    category: item.category,
                                    description: item.description,
                                    badge: item.badge,
                                    on_click: move |_| on_select.call(id),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Standalone visual showcase card with an optional live preview slot.
#[component]
pub fn ShowcaseCard(
    /// Card heading.
    title: &'static str,
    /// Category tag label.
    category: &'static str,
    /// Concise description.
    description: &'static str,
    /// Optional status pill badge.
    #[props(default)]
    badge: Option<&'static str>,
    /// Optional click handler.
    #[props(default)]
    on_click: Option<EventHandler<()>>,
    /// Optional custom miniature preview rendered in the dotted stage header.
    #[props(default)]
    preview: Option<Element>,
) -> Element {
    let stage = rsx! {
        div { class: "kit-showcase-stage",
            if let Some(el) = preview {
                {el}
            } else {
                div { class: "kit-showcase-mini-preview",
                    span { class: "kit-showcase-mini-dot", "aria-hidden": "true" }
                    span { "{title}" }
                }
            }
        }
        div { class: "kit-showcase-body",
            div { class: "kit-showcase-top",
                h3 { class: "kit-showcase-title", "{title}" }
                div { class: "kit-showcase-tags",
                    if let Some(b) = badge {
                        span { class: "kit-showcase-badge", "{b}" }
                    }
                    span { class: "kit-showcase-cat", "{category}" }
                }
            }
            p { class: "kit-showcase-desc", "{description}" }
        }
    };

    if let Some(cb) = on_click {
        rsx! {
            button {
                r#type: "button",
                class: "kit-showcase-card kit-showcase-card--interactive",
                onclick: move |_| cb.call(()),
                {stage}
            }
        }
    } else {
        rsx! {
            div { class: "kit-showcase-card", {stage} }
        }
    }
}
