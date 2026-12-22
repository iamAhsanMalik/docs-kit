//! Typed Markdown-first documentation IR (`DocBlock`, `DocPage`, `DocStep`)
//! and Dioxus renderer (`MarkdownPage`) with interactive component slots.
//! Keeps the WASM bundle free of heavy parser or highlighter crates.

use dioxus::prelude::*;

use crate::docs::{Callout, CalloutKind, CodeTab, CodeTabs, DocHeader, Step, Steps};
use crate::shell::{NavEntry, TocEntry};
use crate::tables::{CodeBlock, PartRow, PartsTable, PropRow, PropsTable};

/// Single numbered step inside [`DocBlock::Steps`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DocStep {
    /// Step number badge (e.g. `"1"`).
    pub number: &'static str,
    /// Step heading.
    pub title: &'static str,
    /// Body HTML or plain text.
    pub body: &'static str,
}

/// Typed intermediate representation for Markdown-first documentation blocks.
///
/// Author directly in Rust or generate at build time with `dx-docs-md`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DocBlock {
    /// Section heading with slugified anchor ID (`2`..=`6`).
    Heading {
        /// Heading level (`2`..=`6`).
        level: u8,
        /// Slugified anchor ID without leading `#`.
        id: &'static str,
        /// Heading text.
        text: &'static str,
    },
    /// Pre-rendered HTML prose fragment (paragraphs, lists, GFM tables, task lists, footnotes).
    ProseHtml(&'static str),
    /// Semantic admonition / callout block.
    Callout {
        /// Callout tone (`Info`, `Tip`, `Warning`, `Danger`).
        kind: CalloutKind,
        /// Optional title override.
        title: Option<&'static str>,
        /// Body HTML or plain text.
        body: &'static str,
    },
    /// Single fenced code block with optional filename/title and pre-highlighted HTML.
    CodeBlock {
        /// Header label or filename.
        title: &'static str,
        /// Raw source code (copied on click).
        code: &'static str,
        /// Optional pre-highlighted HTML spans (`<span class="kit-syn-*">`).
        highlighted_html: Option<&'static str>,
    },
    /// Tabbed code group reusing [`CodeTab`].
    CodeGroup(&'static [CodeTab]),
    /// Vertical numbered steps rendered inside a single `<ol class="kit-steps">`.
    Steps(&'static [DocStep]),
    /// 4-column API props table.
    PropsTable(&'static [PropRow]),
    /// 3-column component parts table.
    PartsTable(&'static [PartRow]),
    /// Embedded interactive Dioxus component slot resolved by `name` in [`MarkdownPage`].
    ComponentSlot {
        /// Slot identifier (e.g. `"counter-preview"`).
        name: &'static str,
    },
}

/// Frontmatter-derived metadata and content blocks for a single Markdown page.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DocPage {
    /// Route / sidebar ID.
    pub id: &'static str,
    /// Section eyebrow label.
    pub eyebrow: &'static str,
    /// Page `<h1>` title.
    pub title: &'static str,
    /// Short description / meta summary.
    pub description: &'static str,
    /// Optional status badge (`"New"`, `"Stable"`).
    pub badge: Option<&'static str>,
    /// Optional raw Markdown source for Copy-Markdown & `llms.txt`.
    pub raw_markdown: Option<&'static str>,
    /// Extracted table-of-contents anchors.
    pub toc: &'static [TocEntry],
    /// Ordered content blocks.
    pub blocks: &'static [DocBlock],
}

impl DocPage {
    /// Converts this page's metadata into a [`NavEntry`] for [`crate::shell::DocsShell`].
    pub const fn to_nav_entry(&self, group: &'static str) -> NavEntry {
        NavEntry {
            id: self.id,
            label: self.title,
            group,
            badge: self.badge,
        }
    }
}

/// Renders a [`DocPage`] inside the `.kit-prose` cascade layer, resolving any
/// [`DocBlock::ComponentSlot`] entries through `render_slot`.
#[component]
pub fn MarkdownPage(
    /// Page definition to render.
    page: DocPage,
    /// Optional slot renderer returning live Dioxus elements for [`DocBlock::ComponentSlot`].
    #[props(default)]
    render_slot: Option<fn(&'static str) -> Element>,
) -> Element {
    rsx! {
        article { class: "kit-prose-page",
            DocHeader {
                eyebrow: page.eyebrow,
                badge: page.badge,
                title: page.title,
                description: page.description,
                markdown: page.raw_markdown,
            }
            div { class: "kit-prose",
                for (idx, block) in page.blocks.iter().enumerate() {
                    match *block {
                        DocBlock::Heading { level, id, text } => match level {
                            2 => rsx! {
                                h2 { key: "blk-{idx}", id: "{id}", class: "kit-prose-heading",
                                    a { class: "kit-heading-anchor", href: "#{id}", "aria-label": "Link to {text}", "#" }
                                    "{text}"
                                }
                            },
                            3 => rsx! {
                                h3 { key: "blk-{idx}", id: "{id}", class: "kit-prose-heading",
                                    a { class: "kit-heading-anchor", href: "#{id}", "aria-label": "Link to {text}", "#" }
                                    "{text}"
                                }
                            },
                            _ => rsx! {
                                h4 { key: "blk-{idx}", id: "{id}", class: "kit-prose-heading",
                                    a { class: "kit-heading-anchor", href: "#{id}", "aria-label": "Link to {text}", "#" }
                                    "{text}"
                                }
                            },
                        },
                        DocBlock::ProseHtml(html) => rsx! {
                            div { key: "blk-{idx}", class: "kit-prose-html", dangerous_inner_html: "{html}" }
                        },
                        DocBlock::Callout { kind, title, body } => rsx! {
                            Callout { key: "blk-{idx}", kind, title,
                                div { dangerous_inner_html: "{body}" }
                            }
                        },
                        DocBlock::CodeBlock { title, code, highlighted_html } => {
                            if let Some(html) = highlighted_html {
                                rsx! {
                                    div { key: "blk-{idx}", class: "kit-code-card",
                                        div { class: "kit-code-card-head",
                                            span { "{title}" }
                                        }
                                        pre { class: "kit-code-block", tabindex: "0",
                                            code { dangerous_inner_html: "{html}" }
                                        }
                                    }
                                }
                            } else {
                                rsx! { CodeBlock { key: "blk-{idx}", title, code } }
                            }
                        }
                        DocBlock::CodeGroup(tabs) => rsx! {
                            CodeTabs { key: "blk-{idx}", tabs }
                        },
                        DocBlock::Steps(steps) => rsx! {
                            Steps { key: "blk-{idx}",
                                for (s_idx, s) in steps.iter().enumerate() {
                                    Step { key: "step-{s_idx}", number: s.number, title: s.title,
                                        div { dangerous_inner_html: "{s.body}" }
                                    }
                                }
                            }
                        },
                        DocBlock::PropsTable(rows) => rsx! {
                            PropsTable { key: "blk-{idx}", rows }
                        },
                        DocBlock::PartsTable(rows) => rsx! {
                            PartsTable { key: "blk-{idx}", rows }
                        },
                        DocBlock::ComponentSlot { name } => rsx! {
                            div {
                                key: "blk-{idx}",
                                class: "kit-prose-slot",
                                "data-slot": "{name}",
                                if let Some(renderer) = render_slot {
                                    {renderer(name)}
                                }
                            }
                        },
                    }
                }
            }
        }
    }
}
