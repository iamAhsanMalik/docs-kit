//! Typed Markdown intermediate representation (`DocPage`, `DocBlock`) and
//! zero-overhead Dioxus renderer (`MarkdownPage`) with heading anchors,
//! syntax-highlighted code blocks/groups, callouts, steps, and interactive component slots.

use dioxus::prelude::*;

use crate::browser;
use crate::docs::{Callout, CalloutKind, DocHeader, Step, Steps};
use crate::shell::TocEntry;

/// Heading block with auto-generated anchor `id`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DocHeading {
    /// Heading level (`2` for `<h2>`, `3` for `<h3>`, `4` for `<h4>`).
    pub level: u8,
    /// Anchor slug without leading `#`.
    pub id: &'static str,
    /// Plain heading label.
    pub text: &'static str,
}

/// Single code tab inside a [`DocBlock::CodeGroup`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DocCodeTab {
    /// Tab label (e.g. `"Cargo.toml"`, `"Rust"`, `"CLI"`).
    pub label: &'static str,
    /// Optional language tag (e.g. `"rust"`, `"toml"`, `"bash"`).
    pub language: Option<&'static str>,
    /// Raw source code copied to the clipboard.
    pub code: &'static str,
    /// Optional pre-highlighted HTML (uses `.kit-hl-*` classes for theme-aware colors).
    pub highlighted_html: Option<&'static str>,
}

/// Standalone code block with optional title, language badge, and pre-highlighted HTML.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DocCodeBlock {
    /// Optional filename or caption displayed in the card header.
    pub title: Option<&'static str>,
    /// Optional language label (e.g. `"rust"`, `"bash"`).
    pub language: Option<&'static str>,
    /// Raw source code copied to the clipboard.
    pub code: &'static str,
    /// Optional pre-highlighted HTML rendered inside `<code>`.
    pub highlighted_html: Option<&'static str>,
}

/// Individual step inside a [`DocBlock::Steps`] list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DocStep {
    /// Step number badge (e.g. `"1"`).
    pub number: &'static str,
    /// Step heading.
    pub title: &'static str,
    /// Compiled HTML body rendered inside `.kit-prose`.
    pub body_html: &'static str,
}

/// Typed content block produced by a build-time Markdown compiler or authored statically.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DocBlock {
    /// Standard Markdown/GFM prose HTML (paragraphs, lists, tables, blockquotes, task lists).
    ProseHtml(&'static str),
    /// Section heading with an automatic `#` anchor link.
    Heading(DocHeading),
    /// Semantic admonition rendered with [`Callout`].
    Callout {
        /// Callout visual tone.
        kind: CalloutKind,
        /// Optional custom heading.
        title: Option<&'static str>,
        /// Compiled HTML body.
        body_html: &'static str,
    },
    /// Framed, copyable code block (with optional pre-highlighted token spans).
    CodeBlock(DocCodeBlock),
    /// Multi-tab code group (e.g. `:::code-group`).
    CodeGroup(&'static [DocCodeTab]),
    /// Numbered vertical stepper (`:::steps`).
    Steps(&'static [DocStep]),
    /// Interactive Dioxus component slot (`::component{name="..." arg="..."}`).
    Component {
        /// Registered component identifier.
        name: &'static str,
        /// Optional argument string passed to the slot renderer.
        arg: Option<&'static str>,
    },
}

/// Complete compiled documentation page ready for [`MarkdownPage`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DocPage {
    /// Unique page identifier matching [`crate::shell::NavEntry::id`].
    pub id: &'static str,
    /// Eyebrow/section label shown above the H1.
    pub eyebrow: &'static str,
    /// Page title (`<h1>`).
    pub title: &'static str,
    /// Concise summary lead.
    pub description: &'static str,
    /// Optional badge pill next to the eyebrow.
    pub badge: Option<&'static str>,
    /// Original raw Markdown source wired directly into `Copy Markdown`.
    pub raw_markdown: &'static str,
    /// Automatically extracted `ON THIS PAGE` anchors.
    pub toc: &'static [TocEntry],
    /// Ordered typed content blocks.
    pub blocks: &'static [DocBlock],
}

#[component]
fn MarkdownCodeCard(block: DocCodeBlock) -> Element {
    let mut copied = use_signal(|| false);
    let is_copied = *copied.read();
    let header_label = block.title.or(block.language).unwrap_or("code");

    rsx! {
        div { class: "kit-code-card kit-md-block",
            div { class: "kit-code-card-head",
                div { class: "kit-code-card-meta",
                    span { "{header_label}" }
                    if block.title.is_some() {
                        if let Some(lang) = block.language {
                            span { class: "kit-code-lang-tag", "{lang}" }
                        }
                    }
                }
                button {
                    r#type: "button",
                    class: if is_copied { "kit-copy-btn kit-copy-btn--copied" } else { "kit-copy-btn" },
                    title: "Copy code",
                    "data-copied": if is_copied { "true" } else { "false" },
                    onclick: move |_| {
                        browser::copy_text(block.code);
                        copied.set(true);
                        spawn(async move {
                            browser::sleep_ms(1800).await;
                            copied.set(false);
                        });
                    },
                    if is_copied { "Copied ✓" } else { "Copy" }
                }
            }
            if let Some(html) = block.highlighted_html {
                pre { class: "kit-code-block", tabindex: "0",
                    code { dangerous_inner_html: "{html}" }
                }
            } else {
                pre { class: "kit-code-block", tabindex: "0",
                    code { "{block.code}" }
                }
            }
        }
    }
}

#[component]
fn MarkdownCodeGroup(tabs: &'static [DocCodeTab]) -> Element {
    let mut active = use_signal(|| 0_usize);
    let mut copied_idx = use_signal(|| None::<usize>);

    let idx = (*active.read()).min(tabs.len().saturating_sub(1));
    let current = tabs.get(idx).copied();
    let current_code = current.map(|t| t.code).unwrap_or("");
    let is_copied = *copied_idx.read() == Some(idx);

    rsx! {
        div { class: "kit-code-card kit-md-block",
            div { class: "kit-code-tabs-head",
                div { class: "kit-code-tab-list", role: "tablist", "aria-label": "Code group",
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
            if let Some(html) = current.and_then(|t| t.highlighted_html) {
                pre { class: "kit-code-block", role: "tabpanel", tabindex: "0",
                    code { dangerous_inner_html: "{html}" }
                }
            } else {
                pre { class: "kit-code-block", role: "tabpanel", tabindex: "0",
                    code { "{current_code}" }
                }
            }
        }
    }
}

/// Renders a compiled [`DocPage`] using native `dx-docs-kit` primitives (`DocHeader`,
/// `.kit-prose`, heading `#` anchors, `Callout`, `Steps`, highlighted code blocks/groups,
/// and interactive Dioxus component slots).
#[component]
pub fn MarkdownPage(
    /// Compiled page metadata and typed blocks.
    page: DocPage,
    /// Optional resolver for [`DocBlock::Component`] directives embedded in Markdown.
    #[props(default)]
    render_component: Option<Callback<(&'static str, Option<&'static str>), Element>>,
) -> Element {
    let raw_md = if page.raw_markdown.is_empty() {
        None
    } else {
        Some(page.raw_markdown)
    };

    rsx! {
        article { class: "kit-md-page",
            DocHeader {
                eyebrow: page.eyebrow,
                badge: page.badge,
                title: page.title,
                description: page.description,
                markdown: raw_md,
            }

            for (idx, block) in page.blocks.iter().enumerate() {
                match *block {
                    DocBlock::ProseHtml(html) => rsx! {
                        div {
                            key: "md-prose-{idx}",
                            class: "kit-prose",
                            dangerous_inner_html: "{html}",
                        }
                    },
                    DocBlock::Heading(h) => match h.level {
                        3 => rsx! {
                            h3 { key: "md-h-{idx}", id: "{h.id}", class: "kit-md-heading kit-md-h3",
                                span { "{h.text}" }
                                a {
                                    class: "kit-heading-anchor",
                                    href: "#{h.id}",
                                    "aria-label": "Link to {h.text}",
                                    "#"
                                }
                            }
                        },
                        4 => rsx! {
                            h4 { key: "md-h-{idx}", id: "{h.id}", class: "kit-md-heading kit-md-h4",
                                span { "{h.text}" }
                                a {
                                    class: "kit-heading-anchor",
                                    href: "#{h.id}",
                                    "aria-label": "Link to {h.text}",
                                    "#"
                                }
                            }
                        },
                        _ => rsx! {
                            h2 { key: "md-h-{idx}", id: "{h.id}", class: "kit-md-heading kit-md-h2",
                                span { "{h.text}" }
                                a {
                                    class: "kit-heading-anchor",
                                    href: "#{h.id}",
                                    "aria-label": "Link to {h.text}",
                                    "#"
                                }
                            }
                        },
                    },
                    DocBlock::Callout { kind, title, body_html } => rsx! {
                        div { key: "md-callout-{idx}", class: "kit-md-block",
                            Callout { kind, title,
                                div { class: "kit-prose kit-prose--compact", dangerous_inner_html: "{body_html}" }
                            }
                        }
                    },
                    DocBlock::CodeBlock(cb) => rsx! {
                        MarkdownCodeCard { key: "md-code-{idx}", block: cb }
                    },
                    DocBlock::CodeGroup(tabs) => rsx! {
                        MarkdownCodeGroup { key: "md-group-{idx}", tabs }
                    },
                    DocBlock::Steps(steps) => rsx! {
                        div { key: "md-steps-{idx}", class: "kit-md-block",
                            Steps {
                                for step in steps.iter() {
                                    Step { key: "{step.number}-{step.title}", number: step.number, title: step.title,
                                        div { class: "kit-prose kit-prose--compact", dangerous_inner_html: "{step.body_html}" }
                                    }
                                }
                            }
                        }
                    },
                    DocBlock::Component { name, arg } => rsx! {
                        div { key: "md-comp-{idx}", class: "kit-md-component-slot", "data-component": "{name}",
                            if let Some(cb) = render_component {
                                {cb.call((name, arg))}
                            } else {
                                Callout { kind: CalloutKind::Warning, title: Some("Unregistered Component"),
                                    "No renderer registered for component '{name}'."
                                }
                            }
                        }
                    },
                }
            }
        }
    }
}
