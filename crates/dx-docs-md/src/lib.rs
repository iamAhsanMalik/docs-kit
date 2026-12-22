//! Build-time Markdown / GFM compiler for `dx-docs-kit`.
//!
//! Runs on the host (e.g. inside `build.rs` or a static CLI) so zero parser or
//! syntax-highlighting code ever ships in the browser WASM bundle.
//!
//! Supported features:
//! - YAML-style `---` frontmatter (`id`, `title`, `eyebrow`, `description`, `badge`, `group`, `order`, `draft`)
//! - Full GFM prose (tables, strikethrough, task lists, footnotes, inline code, links)
//! - GFM callout alerts (`> [!NOTE]`, `> [!TIP]`, `> [!WARNING]`, `> [!CAUTION]`, `> [!IMPORTANT]`)
//! - Fenced code blocks with optional `title="..."` metadata and CSS-class syntax highlighting
//! - Auto-slugified headings (`h2`..`h4`) with deduplication and automatic TOC extraction
//! - Embedded interactive component slots via `::component{name="..."}`
//! - Rust codegen (`emit_rust_module`) + automatic `llms.txt` generation (`emit_llms_txt`)

use std::collections::HashMap;
use std::fmt::Write as _;

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// Parsed YAML-style frontmatter metadata from a Markdown file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frontmatter {
    pub id: Option<String>,
    pub title: Option<String>,
    pub eyebrow: Option<String>,
    pub description: Option<String>,
    pub badge: Option<String>,
    pub group: Option<String>,
    pub order: i32,
    pub draft: bool,
}

/// Callout tone matching `dx_docs_kit::docs::CalloutKind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertKind {
    Info,
    Tip,
    Warning,
    Danger,
}

impl AlertKind {
    fn rust_variant(self) -> &'static str {
        match self {
            AlertKind::Info => "dx_docs_kit::docs::CalloutKind::Info",
            AlertKind::Tip => "dx_docs_kit::docs::CalloutKind::Tip",
            AlertKind::Warning => "dx_docs_kit::docs::CalloutKind::Warning",
            AlertKind::Danger => "dx_docs_kit::docs::CalloutKind::Danger",
        }
    }
}

/// Single compiled documentation block emitted by [`compile_markdown`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompiledBlock {
    Heading {
        level: u8,
        id: String,
        text: String,
    },
    ProseHtml(String),
    Callout {
        kind: AlertKind,
        title: Option<String>,
        body_html: String,
    },
    CodeBlock {
        title: String,
        lang: String,
        code: String,
        highlighted_html: String,
    },
    ComponentSlot {
        name: String,
    },
}

/// Extracted TOC anchor `(id, label)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompiledToc {
    pub id: String,
    pub label: String,
}

/// Fully compiled Markdown page ready for Rust codegen or static rendering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompiledPage {
    pub id: String,
    pub group: String,
    pub order: i32,
    pub draft: bool,
    pub eyebrow: String,
    pub title: String,
    pub description: String,
    pub badge: Option<String>,
    pub raw_markdown: String,
    pub toc: Vec<CompiledToc>,
    pub blocks: Vec<CompiledBlock>,
}

/// Splits optional `---` frontmatter from Markdown body.
pub fn split_frontmatter(source: &str) -> (Frontmatter, &str) {
    let trimmed = source.strip_prefix("\u{feff}").unwrap_or(source);
    let Some(rest) = trimmed
        .strip_prefix("---\n")
        .or_else(|| trimmed.strip_prefix("---\r\n"))
    else {
        return (Frontmatter::default(), source);
    };

    let mut fm = Frontmatter::default();
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        let clean = line.trim();
        offset += line.len();
        if clean == "---" {
            return (fm, &rest[offset..]);
        }
        if clean.is_empty() || clean.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = clean.split_once(':') {
            let key = k.trim();
            let val = v.trim().trim_matches('"').trim_matches('\'');
            match key {
                "id" => fm.id = Some(val.to_string()),
                "title" => fm.title = Some(val.to_string()),
                "eyebrow" => fm.eyebrow = Some(val.to_string()),
                "description" => fm.description = Some(val.to_string()),
                "badge" => fm.badge = Some(val.to_string()),
                "group" => fm.group = Some(val.to_string()),
                "order" => fm.order = val.parse().unwrap_or(0),
                "draft" => fm.draft = val.eq_ignore_ascii_case("true"),
                _ => {}
            }
        }
    }

    (Frontmatter::default(), source)
}

/// Converts a heading string into a URL-safe lowercase slug.
pub fn slugify(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last_dash = true;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            out.push('-');
            last_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "section".to_string()
    } else {
        out
    }
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Lightweight build-time syntax tokenizer emitting `<span class="kit-syn-*">` spans.
/// Works across Dark and Light themes via CSS custom properties with 0KB WASM cost.
pub fn highlight_code(lang: &str, code: &str) -> String {
    let normalized = lang.trim().to_ascii_lowercase();
    let is_rust = matches!(normalized.as_str(), "rs" | "rust");
    let is_toml_yaml = matches!(normalized.as_str(), "toml" | "yaml" | "yml");
    let is_shell = matches!(normalized.as_str(), "sh" | "bash" | "shell" | "zsh");

    if !is_rust && !is_toml_yaml && !is_shell {
        return escape_html(code);
    }

    const RUST_KW: &[&str] = &[
        "as", "async", "await", "break", "const", "continue", "crate", "else", "enum", "extern",
        "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut",
        "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true",
        "type", "unsafe", "use", "where", "while",
    ];

    let mut out = String::with_capacity(code.len() + 64);

    for (line_idx, line) in code.split('\n').enumerate() {
        if line_idx > 0 {
            out.push('\n');
        }

        if is_shell || is_toml_yaml {
            if let Some(hash_pos) = line.find('#') {
                let (before, comment) = line.split_at(hash_pos);
                out.push_str(&highlight_simple_line(before, is_toml_yaml));
                let _ = write!(out, "<span class=\"kit-syn-com\">{}</span>", escape_html(comment));
                continue;
            }
            out.push_str(&highlight_simple_line(line, is_toml_yaml));
            continue;
        }

        // Rust line highlighting
        let bytes = line.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            // Line comment
            if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'/' {
                let _ = write!(
                    out,
                    "<span class=\"kit-syn-com\">{}</span>",
                    escape_html(&line[i..])
                );
                break;
            }
            // String literal
            if bytes[i] == b'"' {
                let start = i;
                i += 1;
                while i < bytes.len() {
                    if bytes[i] == b'\\' && i + 1 < bytes.len() {
                        i += 2;
                        continue;
                    }
                    if bytes[i] == b'"' {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                let _ = write!(
                    out,
                    "<span class=\"kit-syn-str\">{}</span>",
                    escape_html(&line[start..i])
                );
                continue;
            }
            // Numbers
            if bytes[i].is_ascii_digit() {
                let start = i;
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.')
                {
                    i += 1;
                }
                let _ = write!(
                    out,
                    "<span class=\"kit-syn-num\">{}</span>",
                    escape_html(&line[start..i])
                );
                continue;
            }
            // Identifiers / keywords / types / macros
            if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
                let start = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let ident = &line[start..i];
                let is_macro = i < bytes.len() && bytes[i] == b'!';
                if is_macro {
                    i += 1;
                    let _ = write!(
                        out,
                        "<span class=\"kit-syn-fn\">{}</span>",
                        escape_html(&line[start..i])
                    );
                } else if RUST_KW.contains(&ident) {
                    let _ = write!(
                        out,
                        "<span class=\"kit-syn-kw\">{}</span>",
                        escape_html(ident)
                    );
                } else if ident.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                    let _ = write!(
                        out,
                        "<span class=\"kit-syn-ty\">{}</span>",
                        escape_html(ident)
                    );
                } else if i < bytes.len() && bytes[i] == b'(' {
                    let _ = write!(
                        out,
                        "<span class=\"kit-syn-fn\">{}</span>",
                        escape_html(ident)
                    );
                } else {
                    out.push_str(&escape_html(ident));
                }
                continue;
            }

            // Single character fallback (UTF-8 safe)
            let ch = line[i..].chars().next().unwrap();
            out.push_str(&escape_html(&ch.to_string()));
            i += ch.len_utf8();
        }
    }

    out
}

fn highlight_simple_line(line: &str, is_toml_yaml: bool) -> String {
    let trimmed = line.trim();
    if is_toml_yaml && trimmed.starts_with('[') && trimmed.ends_with(']') {
        return format!("<span class=\"kit-syn-ty\">{}</span>", escape_html(line));
    }
    if is_toml_yaml {
        if let Some((k, rest)) = line.split_once('=').or_else(|| line.split_once(':')) {
            let sep = if line.contains('=') { '=' } else { ':' };
            let val_trimmed = rest.trim();
            let val_html = if val_trimmed.starts_with('"') || val_trimmed.starts_with('\'') {
                format!("<span class=\"kit-syn-str\">{}</span>", escape_html(rest))
            } else {
                escape_html(rest)
            };
            return format!(
                "<span class=\"kit-syn-kw\">{}</span>{}{}",
                escape_html(k),
                sep,
                val_html
            );
        }
    }
    escape_html(line)
}

fn parse_fence_info(info: &str) -> (String, String) {
    let mut lang = String::new();
    let mut title = String::new();

    for part in info.split_whitespace() {
        if let Some(rest) = part.strip_prefix("title=") {
            title = rest.trim_matches('"').trim_matches('\'').to_string();
        } else if lang.is_empty() {
            lang = part.to_string();
        }
    }

    if title.is_empty() {
        title = if lang.is_empty() {
            "code".to_string()
        } else {
            lang.clone()
        };
    }

    (lang, title)
}

fn parse_component_directive(text: &str) -> Option<String> {
    let trimmed = text.trim();
    let inner = trimmed
        .strip_prefix("::component{")
        .and_then(|s| s.strip_suffix('}'))?;
    for pair in inner.split_whitespace() {
        if let Some(val) = pair.strip_prefix("name=") {
            let clean = val.trim_matches('"').trim_matches('\'');
            if !clean.is_empty() {
                return Some(clean.to_string());
            }
        }
    }
    None
}

fn detect_alert_marker(text: &str) -> Option<(AlertKind, &'static str, &str)> {
    let trimmed = text.trim_start();
    for (marker, kind, default_title) in [
        ("[!NOTE]", AlertKind::Info, "Note"),
        ("[!IMPORTANT]", AlertKind::Info, "Important"),
        ("[!TIP]", AlertKind::Tip, "Tip"),
        ("[!WARNING]", AlertKind::Warning, "Warning"),
        ("[!CAUTION]", AlertKind::Danger, "Caution"),
    ] {
        if let Some(rest) = trimmed.strip_prefix(marker) {
            return Some((kind, default_title, rest.trim_start()));
        }
    }
    None
}

fn flush_prose(prose_events: &mut Vec<Event<'_>>, blocks: &mut Vec<CompiledBlock>) {
    if prose_events.is_empty() {
        return;
    }
    let mut html = String::new();
    pulldown_cmark::html::push_html(&mut html, prose_events.drain(..));
    if !html.trim().is_empty() {
        blocks.push(CompiledBlock::ProseHtml(html));
    }
}

/// Compiles a Markdown/GFM string (with optional frontmatter) into a [`CompiledPage`].
pub fn compile_markdown(default_id: &str, source: &str) -> CompiledPage {
    let (fm, body) = split_frontmatter(source);

    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_HEADING_ATTRIBUTES;

    let events: Vec<Event<'_>> = Parser::new_ext(body, options).collect();
    let mut blocks = Vec::new();
    let mut toc = Vec::new();
    let mut slug_counts: HashMap<String, usize> = HashMap::new();
    let mut prose_buf: Vec<Event<'_>> = Vec::new();
    let mut first_h1: Option<String> = None;

    let mut i = 0;
    while i < events.len() {
        match &events[i] {
            Event::Start(Tag::Heading { level, .. }) => {
                let lvl = match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                };
                let mut text = String::new();
                i += 1;
                while i < events.len() {
                    match &events[i] {
                        Event::End(TagEnd::Heading(_)) => {
                            i += 1;
                            break;
                        }
                        Event::Text(t) | Event::Code(t) => {
                            text.push_str(t);
                            i += 1;
                        }
                        _ => i += 1,
                    }
                }
                if lvl == 1 && first_h1.is_none() {
                    first_h1 = Some(text);
                } else {
                    flush_prose(&mut prose_buf, &mut blocks);
                    let base_slug = slugify(&text);
                    let count = slug_counts.entry(base_slug.clone()).or_insert(0);
                    *count += 1;
                    let slug = if *count == 1 {
                        base_slug
                    } else {
                        format!("{base_slug}-{count}")
                    };
                    if lvl == 2 || lvl == 3 {
                        toc.push(CompiledToc {
                            id: slug.clone(),
                            label: text.clone(),
                        });
                    }
                    blocks.push(CompiledBlock::Heading {
                        level: lvl,
                        id: slug,
                        text,
                    });
                }
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                flush_prose(&mut prose_buf, &mut blocks);
                let info = match kind {
                    CodeBlockKind::Fenced(f) => f.as_ref(),
                    CodeBlockKind::Indented => "",
                };
                let (lang, title) = parse_fence_info(info);
                let mut code = String::new();
                i += 1;
                while i < events.len() {
                    match &events[i] {
                        Event::End(TagEnd::CodeBlock) => {
                            i += 1;
                            break;
                        }
                        Event::Text(t) => {
                            code.push_str(t);
                            i += 1;
                        }
                        _ => i += 1,
                    }
                }
                let trimmed_code = code.trim_end_matches('\n').to_string();
                let highlighted_html = highlight_code(&lang, &trimmed_code);
                blocks.push(CompiledBlock::CodeBlock {
                    title,
                    lang,
                    code: trimmed_code,
                    highlighted_html,
                });
            }
            Event::Start(Tag::Paragraph) => {
                // Check for standalone `::component{name="..."}` directive paragraph.
                let mut text_only = String::new();
                let mut is_pure_text = true;
                let mut j = i + 1;
                while j < events.len() {
                    match &events[j] {
                        Event::End(TagEnd::Paragraph) => {
                            j += 1;
                            break;
                        }
                        Event::Text(t) => {
                            text_only.push_str(t);
                            j += 1;
                        }
                        _ => {
                            is_pure_text = false;
                            j += 1;
                        }
                    }
                }
                if is_pure_text {
                    if let Some(slot_name) = parse_component_directive(&text_only) {
                        flush_prose(&mut prose_buf, &mut blocks);
                        blocks.push(CompiledBlock::ComponentSlot { name: slot_name });
                        i = j;
                        continue;
                    }
                }
                prose_buf.push(events[i].clone());
                i += 1;
            }
            Event::Start(Tag::BlockQuote(..)) => {
                // Collect events inside this blockquote to detect GFM `[!TIP]` / `[!WARNING]` alerts.
                let mut inner = Vec::new();
                let mut depth = 1_usize;
                let start_i = i;
                i += 1;
                while i < events.len() && depth > 0 {
                    match &events[i] {
                        Event::Start(Tag::BlockQuote(..)) => {
                            depth += 1;
                            inner.push(events[i].clone());
                        }
                        Event::End(TagEnd::BlockQuote(..)) => {
                            depth -= 1;
                            if depth > 0 {
                                inner.push(events[i].clone());
                            }
                        }
                        _ => inner.push(events[i].clone()),
                    }
                    i += 1;
                }

                let mut alert: Option<(AlertKind, String)> = None;
                for ev in &mut inner {
                    if let Event::Text(t) = ev {
                        if let Some((kind, default_title, rest)) = detect_alert_marker(t) {
                            alert = Some((kind, default_title.to_string()));
                            *ev = Event::Text(rest.to_string().into());
                        }
                        break;
                    }
                }

                if let Some((kind, title)) = alert {
                    flush_prose(&mut prose_buf, &mut blocks);
                    let mut body_html = String::new();
                    pulldown_cmark::html::push_html(&mut body_html, inner.into_iter());
                    blocks.push(CompiledBlock::Callout {
                        kind,
                        title: Some(title),
                        body_html,
                    });
                } else {
                    prose_buf.extend_from_slice(&events[start_i..i]);
                }
            }
            _ => {
                prose_buf.push(events[i].clone());
                i += 1;
            }
        }
    }

    flush_prose(&mut prose_buf, &mut blocks);

    let id = fm.id.unwrap_or_else(|| default_id.to_string());
    let title = fm
        .title
        .or(first_h1)
        .unwrap_or_else(|| default_id.to_string());

    CompiledPage {
        id,
        group: fm.group.unwrap_or_else(|| "Guide".to_string()),
        order: fm.order,
        draft: fm.draft,
        eyebrow: fm.eyebrow.unwrap_or_else(|| "Documentation".to_string()),
        title,
        description: fm.description.unwrap_or_default(),
        badge: fm.badge,
        raw_markdown: source.to_string(),
        toc,
        blocks,
    }
}

/// Emits a Rust source file defining `pub const PAGES: &[dx_docs_kit::markdown::DocPage]`
/// and `pub const NAV_ITEMS: &[dx_docs_kit::shell::NavEntry]` for `build.rs` inclusion.
pub fn emit_rust_module(pages: &[CompiledPage]) -> String {
    let mut out = String::from("// Auto-generated by dx-docs-md. Do not edit by hand.\n\n");

    out.push_str("pub const NAV_ITEMS: &[dx_docs_kit::shell::NavEntry] = &[\n");
    for page in pages.iter().filter(|p| !p.draft) {
        let badge = match &page.badge {
            Some(b) => format!("Some({b:?})"),
            None => "None".to_string(),
        };
        let _ = writeln!(
            out,
            "    dx_docs_kit::shell::NavEntry {{ id: {:?}, label: {:?}, group: {:?}, badge: {} }},",
            page.id, page.title, page.group, badge
        );
    }
    out.push_str("];\n\n");

    out.push_str("pub const PAGES: &[dx_docs_kit::markdown::DocPage] = &[\n");
    for page in pages.iter().filter(|p| !p.draft) {
        let badge = match &page.badge {
            Some(b) => format!("Some({b:?})"),
            None => "None".to_string(),
        };
        out.push_str("    dx_docs_kit::markdown::DocPage {\n");
        let _ = writeln!(out, "        id: {:?},", page.id);
        let _ = writeln!(out, "        eyebrow: {:?},", page.eyebrow);
        let _ = writeln!(out, "        title: {:?},", page.title);
        let _ = writeln!(out, "        description: {:?},", page.description);
        let _ = writeln!(out, "        badge: {badge},");
        let _ = writeln!(out, "        raw_markdown: Some({:?}),", page.raw_markdown);

        out.push_str("        toc: &[\n");
        for t in &page.toc {
            let _ = writeln!(
                out,
                "            dx_docs_kit::shell::TocEntry {{ id: {:?}, label: {:?} }},",
                t.id, t.label
            );
        }
        out.push_str("        ],\n");

        out.push_str("        blocks: &[\n");
        for blk in &page.blocks {
            match blk {
                CompiledBlock::Heading { level, id, text } => {
                    let _ = writeln!(
                        out,
                        "            dx_docs_kit::markdown::DocBlock::Heading {{ level: {level}, id: {id:?}, text: {text:?} }},",
                    );
                }
                CompiledBlock::ProseHtml(html) => {
                    let _ = writeln!(
                        out,
                        "            dx_docs_kit::markdown::DocBlock::ProseHtml({html:?}),",
                    );
                }
                CompiledBlock::Callout {
                    kind,
                    title,
                    body_html,
                } => {
                    let t = match title {
                        Some(s) => format!("Some({s:?})"),
                        None => "None".to_string(),
                    };
                    let _ = writeln!(
                        out,
                        "            dx_docs_kit::markdown::DocBlock::Callout {{ kind: {}, title: {t}, body: {body_html:?} }},",
                        kind.rust_variant()
                    );
                }
                CompiledBlock::CodeBlock {
                    title,
                    code,
                    highlighted_html,
                    ..
                } => {
                    let _ = writeln!(
                        out,
                        "            dx_docs_kit::markdown::DocBlock::CodeBlock {{ title: {title:?}, code: {code:?}, highlighted_html: Some({highlighted_html:?}) }},",
                    );
                }
                CompiledBlock::ComponentSlot { name } => {
                    let _ = writeln!(
                        out,
                        "            dx_docs_kit::markdown::DocBlock::ComponentSlot {{ name: {name:?} }},",
                    );
                }
            }
        }
        out.push_str("        ],\n");
        out.push_str("    },\n");
    }
    out.push_str("];\n");
    out
}

/// Generates an LLM-friendly `llms.txt` index directly from compiled pages.
pub fn emit_llms_txt(site_name: &str, base_url: &str, pages: &[CompiledPage]) -> String {
    let base = base_url.trim_end_matches('/');
    let mut out = format!("# {site_name}\n\n## Documentation Pages\n");
    for page in pages.iter().filter(|p| !p.draft) {
        let _ = writeln!(
            out,
            "- [{}]({}/{}): {}",
            page.title, base, page.id, page.description
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_MD: &str = r#"---
id: getting-started
title: Getting Started
eyebrow: Guide
description: Install and configure dx-docs-kit.
badge: New
group: Guide
order: 1
---

## Installation

Add the crate with **zero** conflicts:

- [x] Layered CSS
- [x] Zero eval

> [!TIP]
> Unlayered demo styles always win.

```rust title="main.rs"
fn main() {
    let count = 42;
    println!("hello");
}
```

::component{name="counter-preview"}

## Installation

Duplicate heading gets a deduplicated slug.
"#;

    #[test]
    fn compiles_frontmatter_alerts_code_slots_and_dedup_toc() {
        let page = compile_markdown("fallback", SAMPLE_MD);
        assert_eq!(page.id, "getting-started");
        assert_eq!(page.title, "Getting Started");
        assert_eq!(page.badge.as_deref(), Some("New"));
        assert_eq!(page.toc.len(), 2);
        assert_eq!(page.toc[0].id, "installation");
        assert_eq!(page.toc[1].id, "installation-2");

        assert!(page.blocks.iter().any(|b| matches!(
            b,
            CompiledBlock::Callout {
                kind: AlertKind::Tip,
                ..
            }
        )));

        assert!(page.blocks.iter().any(|b| matches!(
            b,
            CompiledBlock::CodeBlock { title, highlighted_html, .. }
                if title == "main.rs"
                    && highlighted_html.contains("kit-syn-kw")
                    && highlighted_html.contains("kit-syn-str")
        )));

        assert!(page.blocks.iter().any(|b| matches!(
            b,
            CompiledBlock::ComponentSlot { name } if name == "counter-preview"
        )));
    }

    #[test]
    fn emits_valid_rust_and_llms_txt() {
        let page = compile_markdown("guide", SAMPLE_MD);
        let rs = emit_rust_module(&[page.clone()]);
        assert!(rs.contains("pub const PAGES: &[dx_docs_kit::markdown::DocPage]"));
        assert!(rs.contains("DocBlock::ComponentSlot { name: \"counter-preview\" }"));

        let llms = emit_llms_txt("dx-docs-kit", "https://example.com/docs", &[page]);
        assert!(llms.contains("- [Getting Started](https://example.com/docs/getting-started):"));
    }
}
