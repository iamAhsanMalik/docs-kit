//! Interactive showcase catalog grid with category tabs, live search, and preview cards.

use dioxus::prelude::*;

/// Metadata for an item rendered inside [`ShowcaseGrid`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ShowcaseItem {
    /// Unique identifier passed to `on_select`.
    pub id: &'static str,
    /// Display title on the card.
    pub title: &'static str,
    /// Category label used for tab filtering.
    pub category: &'static str,
    /// Concise 1–2 line summary.
    pub description: &'static str,
    /// Optional pill badge (e.g. `"New"`, `"GPUI"`, `"AA"`).
    pub badge: Option<&'static str>,
}

/// Standalone showcase card with a dot-matrix preview stage and metadata footer.
#[component]
pub fn ShowcaseCard(
    /// Card title.
    title: &'static str,
    /// Category pill label.
    category: &'static str,
    /// Concise description.
    description: &'static str,
    /// Optional highlight badge.
    #[props(default)]
    badge: Option<&'static str>,
    /// Optional click handler.
    #[props(default)]
    on_click: Option<EventHandler<()>>,
    /// Live miniature preview rendered inside the top dot-grid stage.
    children: Element,
) -> Element {
    let body = rsx! {
        div { class: "kit-showcase-stage", {children} }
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
                {body}
            }
        }
    } else {
        rsx! {
            article { class: "kit-showcase-card", {body} }
        }
    }
}

/// Filterable component/example catalog with category tabs and search input.
#[component]
pub fn ShowcaseGrid(
    /// Ordered category filter tabs (`"All"` is prepended automatically).
    categories: &'static [&'static str],
    /// Catalog entries to display and filter.
    items: &'static [ShowcaseItem],
    /// Callback invoked when the user clicks a showcase card.
    on_select: EventHandler<&'static str>,
    /// Optional search placeholder text.
    #[props(default = "Filter showcase...")]
    search_placeholder: &'static str,
) -> Element {
    let mut selected_cat = use_signal(|| "All");
    let mut query = use_signal(String::new);

    let active_cat = *selected_cat.read();
    let q = query.read().trim().to_lowercase();

    let filtered: Vec<ShowcaseItem> = items
        .iter()
        .copied()
        .filter(|item| {
            let cat_ok = active_cat == "All" || item.category == active_cat;
            let q_ok = q.is_empty()
                || item.title.to_lowercase().contains(&q)
                || item.category.to_lowercase().contains(&q)
                || item.description.to_lowercase().contains(&q);
            cat_ok && q_ok
        })
        .collect();

    rsx! {
        div { class: "kit-showcase-wrap",
            div { class: "kit-showcase-controls",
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
                input {
                    class: "kit-showcase-search",
                    r#type: "search",
                    placeholder: "{search_placeholder}",
                    "aria-label": "{search_placeholder}",
                    value: "{query}",
                    oninput: move |evt| query.set(evt.value()),
                }
            }

            if filtered.is_empty() {
                div { class: "kit-showcase-empty", "No matching showcase items." }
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
                                    div { class: "kit-showcase-mini-preview",
                                        span { class: "kit-showcase-mini-dot" }
                                        span { class: "kit-showcase-mini-label", "{item.title}" }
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
