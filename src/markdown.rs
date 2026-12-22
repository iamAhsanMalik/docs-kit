//! Typed Markdown IR ([`DocBlock`], [`MarkdownDoc`]) and [`MarkdownPage`] renderer.
//!
//! Designed so build-time Markdown compilers (e.g. `dx-docs-md`) or static Rust
//! definitions render directly through existing `dx-docs-kit` primitives (`DocHeader`,
//! `Callout`, `CodeTabs`, `Steps`, `CodeBlock`, tables) with zero runtime parser
//! or syntax-highlighter overhead in WASM.

use dioxus::prelude::*;

use crate::browser;
use crate::docs::{Callout, CalloutKind, CodeTab, CodeTabs, DocHeader, Step, Steps};
use crate::shell::TocEntry;

/// Heading depth for [`DocBlock::Heading`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeadingLevel {
    /// Section heading (`<h2>`).
    H2,
    /// Subsection heading (`<h3>`).
    H3,
    /// Minor heading (`<h4>`).
    H4,
}

/// Single step item inside [`DocBlock::Steps`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MarkdownStep {
    /// Step number label (e.g. `"1"`).
    pub number: &'static str,
    /// Step title.
    pub title: &'static str,
    /// Pre-rendered prose HTML for the step body.
    pub body_html: &'static str,
}

/// Structured GFM table rendered with `dx-docs-kit`'s scrollable table chrome.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MarkdownTable {
    /// Column header labels.
    pub headers: &'static [&'static str],
    /// Table body rows (each row is a slice of cell strings).
    pub rows: &'static [&'static [&'static str]],
}

/// Typed intermediate representation (IR) block for Markdown-first documentation pages.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DocBlock {
    /// Section heading with anchor ID and hover `#` deep link.
    Heading {
        /// HTML element `id` used for `#anchor` links and scroll-spy.
        id: &'static str,
        /// Heading level (`H2`, `H3`, or `H4`).
        level: HeadingLevel,
        /// Visible heading text.
        text: &'static str,
    },
    /// Pre-rendered Markdown/GFM prose HTML styled by `.kit-prose`.
    Prose {
        /// HTML body (paragraphs, lists, blockquotes, links, task lists, footnotes).
        html: &'static str,
    },
    /// Semantic admonition mapped to [`Callout`].
    Callout {
        /// Admonition tone (`Info`, `Tip`, `Warning`, `Danger`).
        kind: CalloutKind,
        /// Optional custom heading; defaults to the tone name.
        title: Option<&'static str>,
        /// Pre-rendered prose HTML for the callout body.
        body_html: &'static str,
    },
    /// Framed code block supporting optional pre-highlighted token HTML.
    CodeBlock {
        /// Filename or language header label.
        title: &'static str,
        /// Optional language tag shown as a subtle badge (e.g. `"rust"`, `"toml"`).
        lang: Option<&'static str>,
        /// Raw source code copied to the clipboard on `Copy`.
        raw: &'static str,
        /// Optional build-time highlighted HTML using `.kit-hl-*` token classes.
        highlighted_html: Option<&'static str>,
    },
    /// Multi-tab code group mapped directly to [`CodeTabs`].
    CodeGroup {
        /// Ordered tabs to display.
        tabs: &'static [CodeTab],
    },
    /// Numbered vertical stepper mapped directly to [`Steps`] / [`Step`].
    Steps {
        /// Ordered step items.
        items: &'static [MarkdownStep],
    },
    /// GFM table mapped to `.kit-table-scroll > table.kit-api-table`.
    Table(MarkdownTable),
    /// Named slot for embedding live interactive Dioxus components (e.g. `PreviewWindow`).
    Component {
        /// Component slot identifier passed to `render_component`.
        name: &'static str,
    },
}

/// Complete compiled Markdown document ready to render inside [`MarkdownPage`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MarkdownDoc {
    /// Section eyebrow label (e.g. `"Guide"`).
    pub eyebrow: &'static str,
    /// Optional status/version pill next to the eyebrow.
    pub badge: Option<&'static str>,
    /// Page display title (`<h1>`).
    pub title: &'static str,
    /// Introductory lead summary.
    pub description: &'static str,
    /// Raw Markdown source wired directly into `DocHeader`'s Copy-Markdown button.
    pub raw_markdown: &'static str,
    /// Extracted `ON THIS PAGE` entries for [`crate::shell::DocsShell`].
    pub toc: &'static [TocEntry],
    /// Ordered content blocks.
    pub blocks: &'static [DocBlock],
}

/// Code block renderer supporting optional pre-highlighted `.kit-hl-*` HTML while copying `raw`.
#[component]
fn HighlightedCodeBlock(
    title: &'static str,
    lang: Option<&'static str>,
    raw: &'static str,
    highlighted_html: Option<&'static str>,
) -> Element {
    let mut copied = use_signal(|| false);
    let is_copied = *copied.read();

    rsx! {
        div { class: "kit-code-card",
            div { class: "kit-code-card-head",
                div { class: "kit-code-card-meta",
                    span { "{title}" }
                    if let Some(l) = lang {
                        span { class: "kit-code-lang", "{l}" }
                    }
                }
                button {
                    r#type: "button",
                    class: if is_copied { "kit-copy-btn kit-copy-btn--copied" } else { "kit-copy-btn" },
                    title: "Copy code",
                    "data-copied": if is_copied { "true" } else { "false" },
                    onclick: move |_| {
                        browser::copy_text(raw);
                        copied.set(true);
                        spawn(async move {
                            browser::sleep_ms(1800).await;
                            copied.set(false);
                        });
                    },
                    if is_copied { "Copied ✓" } else { "Copy" }
                }
            }
            if let Some(html) = highlighted_html {
                pre { class: "kit-code-block", tabindex: "0",
                    code { dangerous_inner_html: "{html}" }
                }
            } else {
                pre { class: "kit-code-block", tabindex: "0",
                    code { "{raw}" }
                }
            }
        }
    }
}

/// Renders a [`MarkdownDoc`] using `dx-docs-kit`'s editorial design system,
/// heading anchor links, `.kit-prose` typography, and optional interactive Dioxus slots.
#[component]
pub fn MarkdownPage(
    /// Compiled Markdown document to render.
    doc: &'static MarkdownDoc,
    /// Optional callback resolving [`DocBlock::Component`] slots into live Dioxus elements.
    #[props(default)]
    render_component: Option<Callback<&'static str, Element>>,
) -> Element {
    rsx! {
        article { class: "kit-md-article",
            DocHeader {
                eyebrow: doc.eyebrow,
                badge: doc.badge,
                title: doc.title,
                description: doc.description,
                markdown: if doc.raw_markdown.is_empty() { None } else { Some(doc.raw_markdown) },
            }
            for (idx, block) in doc.blocks.iter().enumerate() {
                div { key: "md-blk-{idx}", class: "kit-md-block",
                    match *block {
                        DocBlock::Heading { id, level, text } => match level {
                            HeadingLevel::H2 => rsx! {
                                h2 { id: "{id}", class: "kit-md-heading kit-md-h2",
                                    span { "{text}" }
                                    a {
                                        class: "kit-heading-anchor",
                                        href: "#{id}",
                                        "aria-label": "Link to {text}",
                                        "#"
                                    }
                                }
                            },
                            HeadingLevel::H3 => rsx! {
                                h3 { id: "{id}", class: "kit-md-heading kit-md-h3",
                                    span { "{text}" }
                                    a {
                                        class: "kit-heading-anchor",
                                        href: "#{id}",
                                        "aria-label": "Link to {text}",
                                        "#"
                                    }
                                }
                            },
                            HeadingLevel::H4 => rsx! {
                                h4 { id: "{id}", class: "kit-md-heading kit-md-h4",
                                    span { "{text}" }
                                    a {
                                        class: "kit-heading-anchor",
                                        href: "#{id}",
                                        "aria-label": "Link to {text}",
                                        "#"
                                    }
                                }
                            },
                        },
                        DocBlock::Prose { html } => rsx! {
                            div { class: "kit-prose", dangerous_inner_html: "{html}" }
                        },
                        DocBlock::Callout { kind, title, body_html } => rsx! {
                            Callout { kind: kind, title: title,
                                div { class: "kit-prose kit-prose--compact", dangerous_inner_html: "{body_html}" }
                            }
                        },
                        DocBlock::CodeBlock { title, lang, raw, highlighted_html } => rsx! {
                            HighlightedCodeBlock {
                                title: title,
                                lang: lang,
                                raw: raw,
                                highlighted_html: highlighted_html,
                            }
                        },
                        DocBlock::CodeGroup { tabs } => rsx! {
                            CodeTabs { tabs: tabs }
                        },
                        DocBlock::Steps { items } => rsx! {
                            Steps {
                                for step in items.iter() {
                                    Step { key: "{step.number}-{step.title}", number: step.number, title: step.title,
                                        div { class: "kit-prose kit-prose--compact", dangerous_inner_html: "{step.body_html}" }
                                    }
                                }
                            }
                        },
                        DocBlock::Table(table) => rsx! {
                            div {
                                class: "kit-table-scroll",
                                role: "region",
                                tabindex: "0",
                                "aria-label": "Data table",
                                table { class: "kit-api-table",
                                    if !table.headers.is_empty() {
                                        thead {
                                            tr {
                                                for h in table.headers.iter() {
                                                    th { key: "{h}", "{h}" }
                                                }
                                            }
                                        }
                                    }
                                    tbody {
                                        for (r_idx, row) in table.rows.iter().enumerate() {
                                            tr { key: "r-{r_idx}",
                                                for (c_idx, cell) in row.iter().enumerate() {
                                                    td { key: "c-{c_idx}", "{cell}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        },
                        DocBlock::Component { name } => rsx! {
                            if let Some(cb) = render_component {
                                {cb.call(name)}
                            }
                        },
                    }
                }
            }
        }
    }
}
