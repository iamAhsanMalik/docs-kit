//! Reusable API reference tables and code cards.

use dioxus::prelude::*;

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

/// Framed monospace code snippet card.
#[component]
pub fn CodeBlock(
    /// Filename or language label in the card header.
    title: &'static str,
    /// Source code text.
    code: &'static str,
) -> Element {
    rsx! {
        div { class: "kit-code-card",
            div { class: "kit-code-card-head", "{title}" }
            pre { class: "kit-code-block",
                code { "{code}" }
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
