//! Reusable API reference tables and copyable code cards.

use dioxus::prelude::*;

use crate::browser;

/// Row for [`PropsTable`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PropRow {
    /// Prop or method identifier.
    pub name: &'static str,
    /// Rust type signature.
    pub ty: &'static str,
    /// Default value or `"—"`.
    pub default: &'static str,
    /// Concise behavior description.
    pub desc: &'static str,
}

/// Row for [`PartsTable`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PartRow {
    /// Component part or variant name.
    pub name: &'static str,
    /// Role, category, or ARIA summary.
    pub role: &'static str,
    /// Concise description.
    pub desc: &'static str,
}

/// Framed monospace code snippet card with one-click copy button and auto-reset feedback.
#[component]
pub fn CodeBlock(
    /// Filename or language label in the card header.
    title: &'static str,
    /// Raw source code text (also copied on click).
    code: &'static str,
    /// Optional pre-highlighted HTML spans (`<span class="kit-syn-*">`) emitted at build time.
    #[props(default)]
    highlighted_html: Option<&'static str>,
) -> Element {
    let mut copied = use_signal(|| false);
    let is_copied = *copied.read();

    rsx! {
        div { class: "kit-code-card",
            div { class: "kit-code-card-head",
                span { "{title}" }
                button {
                    r#type: "button",
                    class: if is_copied { "kit-copy-btn kit-copy-btn--copied" } else { "kit-copy-btn" },
                    title: "Copy code",
                    "data-copied": if is_copied { "true" } else { "false" },
                    onclick: move |_| {
                        browser::copy_text(code);
                        copied.set(true);
                        spawn(async move {
                            browser::sleep_ms(1800).await;
                            copied.set(false);
                        });
                    },
                    if is_copied { "Copied ✓" } else { "Copy" }
                }
            }
            pre { class: "kit-code-block", tabindex: "0",
                if let Some(html) = highlighted_html {
                    code { dangerous_inner_html: "{html}" }
                } else {
                    code { "{code}" }
                }
            }
        }
    }
}

/// Scrollable 4-column Props & API reference table.
#[component]
pub fn PropsTable(
    /// Rows to display.
    rows: &'static [PropRow],
) -> Element {
    rsx! {
        div {
            class: "kit-table-scroll",
            role: "region",
            tabindex: "0",
            "aria-label": "Props and API reference",
            table { class: "kit-api-table",
                thead {
                    tr {
                        th { "PROP / METHOD" }
                        th { "TYPE" }
                        th { "DEFAULT" }
                        th { "DESCRIPTION" }
                    }
                }
                tbody {
                    for row in rows.iter() {
                        tr { key: "{row.name}",
                            td { code { class: "kit-inline-code", "{row.name}" } }
                            td { code { class: "kit-inline-code kit-inline-code--accent", "{row.ty}" } }
                            td { code { class: "kit-inline-code", "{row.default}" } }
                            td { "{row.desc}" }
                        }
                    }
                }
            }
        }
    }
}

/// Scrollable 3-column Component Parts / Enum table.
#[component]
pub fn PartsTable(
    /// Rows to display.
    rows: &'static [PartRow],
) -> Element {
    rsx! {
        div {
            class: "kit-table-scroll",
            role: "region",
            tabindex: "0",
            "aria-label": "Component parts reference",
            table { class: "kit-api-table",
                thead {
                    tr {
                        th { "PART / KIND" }
                        th { "ROLE / GROUP" }
                        th { "DESCRIPTION" }
                    }
                }
                tbody {
                    for row in rows.iter() {
                        tr { key: "{row.name}",
                            td { code { class: "kit-inline-code", "{row.name}" } }
                            td { "{row.role}" }
                            td { "{row.desc}" }
                        }
                    }
                }
            }
        }
    }
}
