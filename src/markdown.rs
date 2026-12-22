//! Typed Markdown-first documentation IR (`DocBlock`, `DocPage`, `CodeGroupEntry`)
//! and Dioxus renderer (`MarkdownPage`) with interactive component slots,
//! keeping the browser bundle free of heavy parser or highlighter dependencies.

use dioxus::prelude::*;

use crate::docs::{Callout, CalloutKind, CodeTabs, CodeTab, DocHeader, Step, Steps};
use crate::shell::{NavEntry, TocEntry};
use crate::tables::{CodeBlock, PartRow, PartsTable, PropRow, PropsTable};

/// Named entry inside a [`DocBlock::CodeGroup`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodeGroupEntry {
    /// Tab label (e.g. `"Cargo.toml"`, `"Rust"`, `"CLI"`).
    pub label: &'static str,
    /// Optional language tag for syntax theming.
    pub lang: Option<&'static str>,
    /// Source snippet or command.
    pub code: &'static str,
}

/// Typed intermediate representation for Markdown-first documentation blocks.
///
/// Can be authored directly in Rust or emitted at build time by a host-side
/// Markdown/GFM compiler (e.g. `pulldown-cmark` + CSS-class token highlighting).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DocBlock {
    /// Section heading with automatic anchor ID and optional TOC participation.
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
        /// Body text or pre-rendered HTML.
        body: &'static str,
    },
    /// Single fenced code block with optional filename/title.
    CodeBlock {
        /// Header label or filename.
        title: &'static str,
        /// Source code.
        code: &'static str,
    },
    /// Tabbed code group.
    CodeGroup(&'static [CodeGroupEntry]),
    /// Vertical numbered step.
    Step {
        /// Step number badge.
        number: &'static str,
        /// Step title.
        title: &'static str,
        /// Body HTML or text.
        body: &'static str,
    },
    /// 4-column API props table.
    PropsTable(&'static [PropRow]),
    /// 3-column component parts table.
    PartsTable(&'static [PartRow]),
    /// Embedded interactive Dioxus slot resolved by `name` in [`MarkdownPage`].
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
    /// Optional slot renderer for embedded interactive Dioxus components.
    #[props(default)]
    render_slot: Option<EventHandler<&'static str>>,
) -> Element {
    let _ = render_slot;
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
                        DocBlock::CodeBlock { title, code } => rsx! {
                            CodeBlock { key: "blk-{idx}", title, code }
                        },
                        DocBlock::CodeGroup(entries) => {
                            let tabs: Vec<CodeTab> = entries
                                .iter()
                                .map(|e| CodeTab { label: e.label, code: e.code })
                                .collect();
                            let leaked: &'static [CodeTab] = Box::leak(tabs.into_boxed_slice());
                            rsx! { CodeTabs { key: "blk-{idx}", tabs: leaked } }
                        }
                        DocBlock::Step { number, title, body } => rsx! {
                            Steps { key: "blk-{idx}",
                                Step { number, title,
                                    div { dangerous_inner_html: "{body}" }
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
                                if let Some(cb) = render_slot {
                                    button {
                                        r#type: "button",
                                        class: "kit-pill-btn",
                                        onclick: move |_| cb.call(name),
                                        "Mount slot: {name}"
                                    }
                                }
                            }
                        },
                    }
                }
            }
        }
    }
}
