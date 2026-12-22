//! Documentation primitives: headers with Copy-for-LLM, callouts, steppers, code tabs, and feature grids.

use dioxus::prelude::*;

use crate::browser;

/// Semantic callout tone for [`Callout`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CalloutKind {
    /// Neutral informational note.
    #[default]
    Info,
    /// Best practice or productivity tip.
    Tip,
    /// Caution or breaking-change notice.
    Warning,
    /// Critical warning or destructive action notice.
    Danger,
}

impl CalloutKind {
    /// CSS modifier class for this callout tone.
    pub fn class_name(self) -> &'static str {
        match self {
            CalloutKind::Info => "kit-callout kit-callout--info",
            CalloutKind::Tip => "kit-callout kit-callout--tip",
            CalloutKind::Warning => "kit-callout kit-callout--warning",
            CalloutKind::Danger => "kit-callout kit-callout--danger",
        }
    }

    /// Default heading label when `title` is omitted.
    pub fn default_title(self) -> &'static str {
        match self {
            CalloutKind::Info => "Note",
            CalloutKind::Tip => "Tip",
            CalloutKind::Warning => "Warning",
            CalloutKind::Danger => "Caution",
        }
    }
}

/// Highlighted documentation callout box (`Info`, `Tip`, `Warning`, `Danger`).
#[component]
pub fn Callout(
    /// Visual tone of the callout.
    #[props(default)]
    kind: CalloutKind,
    /// Optional custom title; defaults to the tone name.
    #[props(default)]
    title: Option<&'static str>,
    /// Body content inside the callout.
    children: Element,
) -> Element {
    let heading = title.unwrap_or_else(|| kind.default_title());
    rsx! {
        aside { class: "{kind.class_name()}", role: "note",
            div { class: "kit-callout-head",
                span { class: "kit-callout-icon", "aria-hidden": "true",
                    match kind {
                        CalloutKind::Info => rsx! {
                            svg {
                                width: "15", height: "15", view_box: "0 0 24 24", fill: "none",
                                stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                circle { cx: "12", cy: "12", r: "10" }
                                line { x1: "12", y1: "16", x2: "12", y2: "12" }
                                line { x1: "12", y1: "8", x2: "12.01", y2: "8" }
                            }
                        },
                        CalloutKind::Tip => rsx! {
                            svg {
                                width: "15", height: "15", view_box: "0 0 24 24", fill: "none",
                                stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                path { d: "M12 2a7 7 0 0 0-4 12.74V17a1 1 0 0 0 1 1h6a1 1 0 0 0 1-1v-2.26A7 7 0 0 0 12 2z" }
                                line { x1: "9", y1: "21", x2: "15", y2: "21" }
                            }
                        },
                        CalloutKind::Warning => rsx! {
                            svg {
                                width: "15", height: "15", view_box: "0 0 24 24", fill: "none",
                                stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                path { d: "M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z" }
                                line { x1: "12", y1: "9", x2: "12", y2: "13" }
                                line { x1: "12", y1: "17", x2: "12.01", y2: "17" }
                            }
                        },
                        CalloutKind::Danger => rsx! {
                            svg {
                                width: "15", height: "15", view_box: "0 0 24 24", fill: "none",
                                stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                circle { cx: "12", cy: "12", r: "10" }
                                line { x1: "15", y1: "9", x2: "9", y2: "15" }
                                line { x1: "9", y1: "9", x2: "15", y2: "15" }
                            }
                        },
                    }
                }
                span { class: "kit-callout-title", "{heading}" }
            }
            div { class: "kit-callout-body", {children} }
        }
    }
}

/// Editorial page header with eyebrow, H1, lead copy, and optional one-click Copy-Markdown button.
#[component]
pub fn DocHeader(
    /// Section eyebrow label (e.g. `"Getting Started"`).
    eyebrow: &'static str,
    /// Primary page title (`<h1>`).
    title: &'static str,
    /// Concise introductory lead paragraph.
    description: &'static str,
    /// Optional raw Markdown source copied to clipboard for LLM/AI workflows.
    #[props(default)]
    markdown: Option<&'static str>,
    /// Optional status/meta pill next to the eyebrow (e.g. `"v0.2"` or `"Stable"`).
    #[props(default)]
    badge: Option<&'static str>,
) -> Element {
    let mut copied = use_signal(|| false);
    let is_copied = *copied.read();

    rsx! {
        header { class: "kit-doc-header",
            div { class: "kit-doc-header-top",
                div { class: "kit-doc-header-meta",
                    span { class: "dx-docs-eyebrow", "{eyebrow}" }
                    if let Some(b) = badge {
                        span { class: "kit-doc-badge", "{b}" }
                    }
                }
                if let Some(md) = markdown {
                    button {
                        r#type: "button",
                        class: if is_copied { "kit-copy-btn kit-copy-btn--copied" } else { "kit-copy-btn" },
                        title: "Copy page as Markdown for LLMs",
                        "data-copied": if is_copied { "true" } else { "false" },
                        onclick: move |_| {
                            browser::copy_text(md);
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
                            span { "Copied Markdown" }
                        } else {
                            svg {
                                width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                                stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                "aria-hidden": "true",
                                rect { x: "9", y: "9", width: "13", height: "13", rx: "2" }
                                path { d: "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" }
                            }
                            span { "Copy Markdown" }
                        }
                    }
                }
            }
            h1 { class: "dx-h1", "{title}" }
            p { class: "dx-lead", "{description}" }
        }
    }
}

/// Reusable `$ command` bar with one-click copy to clipboard and auto-reset feedback.
#[component]
pub fn CopyCommand(
    /// Shell or CLI command text.
    command: &'static str,
    /// Optional prompt prefix (defaults to `"$"`).
    #[props(default = "$")]
    prompt: &'static str,
) -> Element {
    let mut copied = use_signal(|| false);
    let is_copied = *copied.read();

    rsx! {
        div { class: "kit-command-bar",
            span { class: "dx-hero-prompt", "aria-hidden": "true", "{prompt}" }
            code { class: "kit-command-code", tabindex: "0", "{command}" }
            button {
                r#type: "button",
                class: if is_copied { "kit-copy-icon-btn kit-copy-btn--copied" } else { "kit-copy-icon-btn" },
                title: if is_copied { "Copied!" } else { "Copy command" },
                "aria-label": if is_copied { "Copied command" } else { "Copy command" },
                "data-copied": if is_copied { "true" } else { "false" },
                onclick: move |_| {
                    browser::copy_text(command);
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
}

/// Tab entry for [`CodeTabs`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CodeTab {
    /// Tab button label (e.g. `"Cargo.toml"`, `"CLI"`, `"AI Skill"`).
    pub label: &'static str,
    /// Source code or command content for this tab.
    pub code: &'static str,
}

/// Multi-tab code switcher with one-click copy button and auto-reset feedback.
#[component]
pub fn CodeTabs(
    /// Ordered tabs to display.
    tabs: &'static [CodeTab],
) -> Element {
    let mut active = use_signal(|| 0_usize);
    let mut copied_idx = use_signal(|| None::<usize>);

    let idx = (*active.read()).min(tabs.len().saturating_sub(1));
    let current_code = tabs.get(idx).map(|t| t.code).unwrap_or("");
    let is_copied = *copied_idx.read() == Some(idx);

    rsx! {
        div { class: "kit-code-card",
            div { class: "kit-code-tabs-head",
                div { class: "kit-code-tab-list", role: "tablist", "aria-label": "Code examples",
                    for (i, tab) in tabs.iter().enumerate() {
                        button {
                            key: "{tab.label}",
                            r#type: "button",
                            role: "tab",
                            class: if i == idx { "kit-code-tab kit-code-tab--active" } else { "kit-code-tab" },
                            "aria-selected": if i == idx { "true" } else { "false" },
                            onclick: move |_| {
                                active.set(i);
                                copied_idx.set(None);
                            },
                            "{tab.label}"
                        }
                    }
                }
                button {
                    r#type: "button",
                    class: if is_copied { "kit-copy-btn kit-copy-btn--copied" } else { "kit-copy-btn" },
                    title: "Copy code",
                    "data-copied": if is_copied { "true" } else { "false" },
                    onclick: move |_| {
                        browser::copy_text(current_code);
                        copied_idx.set(Some(idx));
                        spawn(async move {
                            browser::sleep_ms(1800).await;
                            if *copied_idx.read() == Some(idx) {
                                copied_idx.set(None);
                            }
                        });
                    },
                    if is_copied { "Copied ✓" } else { "Copy" }
                }
            }
            pre { class: "kit-code-block", role: "tabpanel", tabindex: "0",
                code { "{current_code}" }
            }
        }
    }
}

/// Numbered vertical step container for guides and onboarding flows.
#[component]
pub fn Steps(
    /// One or more [`Step`] items.
    children: Element,
) -> Element {
    rsx! {
        ol { class: "kit-steps", {children} }
    }
}

/// Individual step inside [`Steps`].
#[component]
pub fn Step(
    /// Step number displayed in the circular badge.
    number: &'static str,
    /// Step heading.
    title: &'static str,
    /// Step body content.
    children: Element,
) -> Element {
    rsx! {
        li { class: "kit-step",
            span { class: "kit-step-num", "aria-hidden": "true", "{number}" }
            div { class: "kit-step-content",
                h3 { class: "kit-step-title", "{title}" }
                div { class: "kit-step-body", {children} }
            }
        }
    }
}

/// Responsive 2-column feature/architecture card grid.
#[component]
pub fn CardGrid(
    /// [`FeatureCard`] items.
    children: Element,
) -> Element {
    rsx! {
        div { class: "kit-card-grid", {children} }
    }
}

/// Editorial feature card with eyebrow, title, description, and optional click action.
#[component]
pub fn FeatureCard(
    /// Small monospace category label.
    eyebrow: &'static str,
    /// Card heading.
    title: &'static str,
    /// Concise description.
    description: &'static str,
    /// Optional click handler (renders the card as an interactive button).
    #[props(default)]
    on_click: Option<EventHandler<()>>,
) -> Element {
    if let Some(cb) = on_click {
        rsx! {
            button {
                r#type: "button",
                class: "kit-feature-card kit-feature-card--interactive",
                onclick: move |_| cb.call(()),
                span { class: "kit-feature-eyebrow", "{eyebrow}" }
                h3 { class: "kit-feature-title", "{title}" }
                p { class: "kit-feature-desc", "{description}" }
            }
        }
    } else {
        rsx! {
            div { class: "kit-feature-card",
                span { class: "kit-feature-eyebrow", "{eyebrow}" }
                h3 { class: "kit-feature-title", "{title}" }
                p { class: "kit-feature-desc", "{description}" }
            }
        }
    }
}
