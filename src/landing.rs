//! Optional landing/marketing page blocks, portfolio showcase (`BuiltWithGrid`),
//! metric strips, and multi-column documentation footer.

use dioxus::prelude::*;

use crate::browser;

/// Two-column (or centered) hero section designed for landing/marketing pages.
#[component]
pub fn LandingHero(
    /// Optional pill badge displayed above the main headline.
    #[props(default)]
    eyebrow: Option<&'static str>,
    /// Main display headline (`<h1>`).
    title: &'static str,
    /// Value-proposition summary paragraph.
    description: &'static str,
    /// Optional copyable CLI install command.
    #[props(default)]
    command: Option<&'static str>,
    /// Primary CTA button label (e.g. `"Read the Docs"`).
    primary_label: &'static str,
    /// Primary CTA click handler.
    on_primary: EventHandler<()>,
    /// Optional secondary CTA button label (e.g. `"Explore Showcase"`).
    #[props(default)]
    secondary_label: Option<&'static str>,
    /// Optional secondary CTA click handler.
    #[props(default)]
    on_secondary: Option<EventHandler<()>>,
    /// Optional right-column live preview element (switches hero into a split layout).
    #[props(default)]
    preview: Option<Element>,
) -> Element {
    let mut copied = use_signal(|| false);
    let is_copied = *copied.read();
    let has_preview = preview.is_some();

    rsx! {
        section {
            class: if has_preview { "kit-landing-hero kit-landing-hero--split" } else { "kit-landing-hero" },
            "aria-label": "{title}",
            div { class: "kit-landing-hero-copy",
                if let Some(badge) = eyebrow {
                    span { class: "dx-hero-subtitle",
                        span { class: "dx-hero-eyebrow-dot", "aria-hidden": "true" }
                        "{badge}"
                    }
                }
                h1 { class: "kit-landing-title", "{title}" }
                p { class: "kit-landing-desc", "{description}" }
                if let Some(cmd) = command {
                    div { class: "dx-hero-command",
                        span { class: "dx-hero-prompt", "aria-hidden": "true", "$" }
                        code { tabindex: "0", "{cmd}" }
                        button {
                            r#type: "button",
                            class: if is_copied { "kit-copy-icon-btn kit-copy-btn--copied" } else { "kit-copy-icon-btn" },
                            title: if is_copied { "Copied!" } else { "Copy install command" },
                            "aria-label": if is_copied { "Copied install command" } else { "Copy install command" },
                            "data-copied": if is_copied { "true" } else { "false" },
                            onclick: move |_| {
                                browser::copy_text(cmd);
                                copied.set(true);
                                spawn(async move {
                                    browser::sleep_ms(1800).await;
                                    copied.set(false);
                                });
                            },
                            if is_copied {
                                svg {
                                    width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                                    stroke: "currentColor", stroke_width: "2.2", stroke_linecap: "round", stroke_linejoin: "round",
                                    "aria-hidden": "true",
                                    polyline { points: "20 6 9 17 4 12" }
                                }
                            } else {
                                svg {
                                    width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                                    stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                    "aria-hidden": "true",
                                    rect { x: "9", y: "9", width: "13", height: "13", rx: "2" }
                                    path { d: "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" }
                                }
                            }
                        }
                    }
                }
                div { class: "dx-hero-cta",
                    button {
                        r#type: "button",
                        class: "dx-hero-cta-primary",
                        onclick: move |_| on_primary.call(()),
                        "{primary_label}"
                    }
                    if let (Some(sec_lbl), Some(sec_cb)) = (secondary_label, on_secondary) {
                        button {
                            r#type: "button",
                            class: "kit-pill-btn",
                            onclick: move |_| sec_cb.call(()),
                            "{sec_lbl}"
                        }
                    }
                }
            }
            if let Some(preview_el) = preview {
                div { class: "kit-landing-hero-preview", {preview_el} }
            }
        }
    }
}

/// Single key metric displayed inside [`MetricStrip`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MetricItem {
    /// Highlighted monospace value (e.g. `"0"`, `"WCAG AA"`, `"< 15 KB"`).
    pub value: &'static str,
    /// Short metric title.
    pub label: &'static str,
    /// Optional secondary note.
    pub detail: Option<&'static str>,
}

/// Horizontal hairline-bordered metric strip for landing pages.
#[component]
pub fn MetricStrip(
    /// Ordered metrics to display (3 or 4 items look best).
    items: &'static [MetricItem],
) -> Element {
    rsx! {
        div { class: "kit-metrics-strip",
            for item in items.iter() {
                div { key: "{item.label}", class: "kit-metric-cell",
                    span { class: "kit-metric-val", "{item.value}" }
                    span { class: "kit-metric-label", "{item.label}" }
                    if let Some(detail) = item.detail {
                        span { class: "kit-metric-detail", "{detail}" }
                    }
                }
            }
        }
    }
}

/// Portfolio / ecosystem entry for [`BuiltWithGrid`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BuiltWithItem {
    /// Project or application name.
    pub name: &'static str,
    /// Category label used for filtering (e.g. `"UI Library"`, `"Charts"`, `"App"`).
    pub category: &'static str,
    /// Concise 1–2 line summary of how the project uses this library.
    pub description: &'static str,
    /// Live site or docs URL.
    pub href: &'static str,
    /// Optional source repository URL.
    pub repo_url: Option<&'static str>,
    /// Optional pill badge (e.g. `"Official"`, `"Production"`, `"OSS"`).
    pub badge: Option<&'static str>,
}

/// Filterable portfolio grid showcasing apps, templates, or libraries built with your project.
#[component]
pub fn BuiltWithGrid(
    /// Ordered category filter tabs (`"All"` is prepended automatically when non-empty).
    #[props(default)]
    categories: &'static [&'static str],
    /// Portfolio items to render.
    items: &'static [BuiltWithItem],
) -> Element {
    let mut selected_cat = use_signal(|| "All");
    let active_cat = *selected_cat.read();

    let filtered: Vec<BuiltWithItem> = items
        .iter()
        .copied()
        .filter(|item| active_cat == "All" || item.category == active_cat)
        .collect();

    rsx! {
        div { class: "kit-built-wrap",
            if !categories.is_empty() {
                div { class: "kit-showcase-tabs", role: "tablist", "aria-label": "Portfolio categories",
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
            div { class: "kit-built-grid",
                for item in filtered.iter() {
                    article { key: "{item.name}", class: "kit-built-card",
                        div { class: "kit-built-card-banner",
                            span { class: "kit-built-card-mark", "{item.name}" }
                            if let Some(badge) = item.badge {
                                span { class: "kit-showcase-badge", "{badge}" }
                            }
                        }
                        div { class: "kit-built-card-body",
                            div { class: "kit-showcase-top",
                                h3 { class: "kit-showcase-title", "{item.name}" }
                                span { class: "kit-showcase-cat", "{item.category}" }
                            }
                            p { class: "kit-showcase-desc", "{item.description}" }
                            div { class: "kit-built-card-links",
                                a {
                                    class: "kit-built-link kit-built-link--primary",
                                    href: "{item.href}",
                                    target: "_blank",
                                    rel: "noopener noreferrer",
                                    "Live Site ↗"
                                }
                                if let Some(repo) = item.repo_url {
                                    a {
                                        class: "kit-built-link",
                                        href: "{repo}",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "Source"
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

/// Link entry inside a [`FooterColumn`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct FooterLink {
    /// Visible link label.
    pub label: &'static str,
    /// Optional external URL (opens in a new tab).
    pub href: Option<&'static str>,
    /// Optional internal page ID passed to `on_select` when `href` is `None`.
    pub page_id: Option<&'static str>,
}

/// Vertical column of links inside [`DocsFooter`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct FooterColumn {
    /// Column heading (e.g. `"Documentation"`, `"Ecosystem"`, `"Community"`).
    pub title: &'static str,
    /// Ordered links in this column.
    pub links: &'static [FooterLink],
}

/// Multi-column footer designed to sit cleanly at the bottom of Landing and Docs pages.
#[component]
pub fn DocsFooter(
    /// Brand title displayed in the left column.
    brand_name: &'static str,
    /// Short project tagline.
    tagline: &'static str,
    /// Link columns rendered on the right.
    columns: &'static [FooterColumn],
    /// Bottom copyright or license line (e.g. `"MIT OR Apache-2.0 · Built with dx-docs-kit"`).
    copyright: &'static str,
    /// Optional custom brand logo element.
    #[props(default)]
    logo: Option<Element>,
    /// Optional handler for internal `FooterLink::page_id` navigation.
    #[props(default)]
    on_select: Option<EventHandler<&'static str>>,
) -> Element {
    rsx! {
        footer { class: "kit-footer",
            div { class: "kit-footer-inner",
                div { class: "kit-footer-brand-col",
                    div { class: "kit-footer-brand-row",
                        if let Some(custom_logo) = logo {
                            {custom_logo}
                        }
                        span { class: "kit-footer-brand-name", "{brand_name}" }
                    }
                    p { class: "kit-footer-tagline", "{tagline}" }
                }
                div { class: "kit-footer-cols",
                    for col in columns.iter() {
                        div { key: "{col.title}", class: "kit-footer-col",
                            h3 { class: "kit-footer-col-title", "{col.title}" }
                            ul { class: "kit-footer-link-list",
                                for link in col.links.iter() {
                                    li { key: "{link.label}",
                                        if let Some(url) = link.href {
                                            a {
                                                class: "kit-footer-link",
                                                href: "{url}",
                                                target: "_blank",
                                                rel: "noopener noreferrer",
                                                "{link.label}"
                                            }
                                        } else if let Some(pid) = link.page_id {
                                            button {
                                                r#type: "button",
                                                class: "kit-footer-link",
                                                onclick: move |_| {
                                                    if let Some(cb) = on_select {
                                                        cb.call(pid);
                                                    }
                                                },
                                                "{link.label}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "kit-footer-bottom",
                span { class: "kit-footer-copy", "{copyright}" }
            }
        }
    }
}
