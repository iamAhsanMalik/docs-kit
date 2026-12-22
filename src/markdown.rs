//! Typed Markdown IR and Dioxus-native renderer (`MarkdownPage`).
//!
//! Keeps heavy Markdown parsers and syntax highlighters out of the WASM bundle:
//! build-time pipelines (or manual static definitions) produce [`MarkdownDoc`]
//! values that render directly through `dx-docs-kit` primitives and `.kit-prose`.

use dioxus::prelude::*;

use crate::browser;
use crate::docs::{Callout, CalloutKind, CodeTab, CodeTabs, DocHeader, Step, Steps};
use crate::shell::TocEntry;
use crate::tables::CodeBlock;

/// Single step rendered inside [`DocBlock::Steps`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct StepBlock {
    /// Step number badge (e.g. `"1"`).
    pub number: &'static str,
    /// Step heading.
    pub title: &'static str,
    /// Pre-rendered HTML body shown inside `.kit-prose`.
    pub body_html: &'static str,
}

/// Code block payload supporting plain text or pre-highlighted HTML spans.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CodeBlockData {
    /// Optional title or filename shown in the header bar.
    pub title: Option<&'static str>,
    /// Optional language label (e.g. `"rust"`, `"toml"`, `"bash"`).
    pub lang: Option<&'static str>,
    /// Raw source text copied to clipboard on click.
    pub raw: &'static str,
    /// Optional pre-highlighted HTML using `.kit-hl-*` token classes.
    pub highlighted_html: Option<&'static str>,
    /// Whether to display line numbers alongside code lines.
    pub show_line_numbers: bool,
}

/// Typed content block inside a [`MarkdownDoc`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DocBlock {
    /// Section heading (`h2`–`h4`) with slugified `id` and hover `#` anchor link.
    Heading {
        /// Heading depth (2, 3, or 4).
        level: u8,
        /// HTML element `id` without `#`.
        id: &'static str,
        /// Visible heading text.
        text: &'static str,
    },
    /// Pre-rendered GFM prose HTML styled by `.kit-prose`.
    ProseHtml(&'static str),
    /// Semantic admonition / callout block mapped to [`Callout`].
    Callout {
        /// Callout severity tone.
        kind: CalloutKind,
        /// Optional heading override.
        title: Option<&'static str>,
        /// Pre-rendered HTML body inside the callout.
        body_html: &'static str,
    },
    /// Framed code block with optional build-time syntax highlighting.
    Code(CodeBlockData),
    /// Multi-tab code group mapped to [`CodeTabs`].
    CodeGroup(&'static [CodeTab]),
    /// Numbered vertical stepper mapped to [`Steps`].
    Steps(&'static [StepBlock]),
    /// Named slot resolved at runtime via [`SlotRenderer`] for interactive Dioxus demos.
    Slot(&'static str),
}

/// Complete compiled Markdown document with frontmatter metadata, TOC, and typed blocks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct MarkdownDoc {
    /// Unique route / page identifier.
    pub id: &'static str,
    /// Section eyebrow label for [`DocHeader`].
    pub eyebrow: &'static str,
    /// Primary page title (`<h1>`).
    pub title: &'static str,
    /// Introductory summary paragraph.
    pub description: &'static str,
    /// Optional status/version pill next to the eyebrow.
    pub badge: Option<&'static str>,
    /// Extracted heading anchors for right-rail TOC and topic jump bar.
    pub toc: &'static [TocEntry],
    /// Original raw Markdown source wired into `DocHeader`'s Copy Markdown button.
    pub raw_markdown: &'static str,
    /// Ordered content blocks to render.
    pub blocks: &'static [DocBlock],
}

/// Function-pointer wrapper for resolving [`DocBlock::Slot`] directives into live Dioxus elements.
#[derive(Clone, Copy)]
pub struct SlotRenderer(pub fn(&'static str) -> Element);

impl PartialEq for SlotRenderer {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.0, other.0)
    }
}

#[component]
fn HighlightedCodeCard(data: CodeBlockData) -> Element {
    let mut copied = use_signal(|| false);
    let is_copied = *copied.read();
    let header_label = data.title.or(data.lang).unwrap_or("code");

    if let Some(html) = data.highlighted_html {
        let pre_cls = if data.show_line_numbers {
            "kit-code-block kit-code-block--numbered"
        } else {
            "kit-code-block"
        };
        rsx! {
            div { class: "kit-code-card",
                div { class: "kit-code-card-head",
                    span { "{header_label}" }
                    button {
                        r#type: "button",
                        class: if is_copied { "kit-copy-btn kit-copy-btn--copied" } else { "kit-copy-btn" },
                        title: "Copy code",
                        "data-copied": if is_copied { "true" } else { "false" },
                        onclick: move |_| {
                            browser::copy_text(data.raw);
                            copied.set(true);
                            spawn(async move {
                                browser::sleep_ms(1800).await;
                                copied.set(false);
                            });
                        },
                        if is_copied { "Copied ✓" } else { "Copy" }
                    }
                }
                pre { class: "{pre_cls}", tabindex: "0",
                    code { dangerous_inner_html: "{html}" }
                }
            }
        }
    } else {
        rsx! { CodeBlock { title: header_label, code: data.raw } }
    }
}

/// Renders a compiled [`MarkdownDoc`] using `dx-docs-kit`'s design system and `.kit-prose`.
#[component]
pub fn MarkdownPage(
    /// Compiled document metadata and block list.
    doc: MarkdownDoc,
    /// Optional resolver for [`DocBlock::Slot`] interactive Dioxus components.
    #[props(default)]
    render_slot: Option<SlotRenderer>,
) -> Element {
    rsx! {
        article { class: "kit-md-page",
            DocHeader {
                eyebrow: doc.eyebrow,
                badge: doc.badge,
                title: doc.title,
                description: doc.description,
                markdown: if doc.raw_markdown.is_empty() { None } else { Some(doc.raw_markdown) },
            }

            div { class: "kit-md-body",
                for (idx, block) in doc.blocks.iter().enumerate() {
                    match *block {
                        DocBlock::Heading { level, id, text } => rsx! {
                            div { key: "blk-{idx}", class: "kit-md-heading-wrap",
                                if level <= 2 {
                                    h2 { id: "{id}", class: "kit-md-heading kit-md-h2",
                                        span { "{text}" }
                                        a {
                                            class: "kit-heading-anchor",
                                            href: "#{id}",
                                            "aria-label": "Link to {text}",
                                            "#"
                                        }
                                    }
                                } else if level == 3 {
                                    h3 { id: "{id}", class: "kit-md-heading kit-md-h3",
                                        span { "{text}" }
                                        a {
                                            class: "kit-heading-anchor",
                                            href: "#{id}",
                                            "aria-label": "Link to {text}",
                                            "#"
                                        }
                                    }
                                } else {
                                    h4 { id: "{id}", class: "kit-md-heading kit-md-h4",
                                        span { "{text}" }
                                        a {
                                            class: "kit-heading-anchor",
                                            href: "#{id}",
                                            "aria-label": "Link to {text}",
                                            "#"
                                        }
                                    }
                                }
                            }
                        },
                        DocBlock::ProseHtml(html) => rsx! {
                            div {
                                key: "blk-{idx}",
                                class: "kit-prose",
                                dangerous_inner_html: "{html}",
                            }
                        },
                        DocBlock::Callout { kind, title, body_html } => rsx! {
                            div { key: "blk-{idx}",
                                Callout { kind, title,
                                    div { class: "kit-prose kit-prose--compact", dangerous_inner_html: "{body_html}" }
                                }
                            }
                        },
                        DocBlock::Code(data) => rsx! {
                            div { key: "blk-{idx}", class: "kit-md-block",
                                HighlightedCodeCard { data }
                            }
                        },
                        DocBlock::CodeGroup(tabs) => rsx! {
                            div { key: "blk-{idx}", class: "kit-md-block",
                                CodeTabs { tabs }
                            }
                        },
                        DocBlock::Steps(items) => rsx! {
                            div { key: "blk-{idx}", class: "kit-md-block",
                                Steps {
                                    for step in items.iter() {
                                        Step { key: "{step.number}-{step.title}", number: step.number, title: step.title,
                                            div { class: "kit-prose kit-prose--compact", dangerous_inner_html: "{step.body_html}" }
                                        }
                                    }
                                }
                            }
                        },
                        DocBlock::Slot(name) => rsx! {
                            div { key: "blk-{idx}", class: "kit-md-slot",
                                if let Some(renderer) = render_slot {
                                    {(renderer.0)(name)}
                                }
                            }
                        },
                    }
                }
            }
        }
    }
}
