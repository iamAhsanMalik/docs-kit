//! Linear-style hero banner powered directly by `kit-bridge.css`.

use dioxus::prelude::*;

use crate::browser;

/// Hero header rendered with `.dx-hero-shell` glow, eyebrow badge,
/// display title, summary, one-click copyable `$` CLI install command,
/// and primary/secondary CTAs.
#[component]
pub fn DocsHero(
    /// Small eyebrow/subtitle text above the main title.
    subtitle: &'static str,
    /// Large hero display title.
    title: &'static str,
    /// Concise value-proposition summary paragraph.
    summary: &'static str,
    /// CLI install command displayed with a `$` prompt.
    command: &'static str,
    /// Primary CTA button label (e.g. `"Get Started"`).
    primary_label: &'static str,
    /// Primary CTA click handler.
    on_primary: EventHandler<()>,
    /// Optional secondary CTA button label (e.g. `"API Reference"`).
    #[props(default)]
    secondary_label: Option<&'static str>,
    /// Optional secondary CTA click handler.
    #[props(default)]
    on_secondary: Option<EventHandler<()>>,
) -> Element {
    let mut copied = use_signal(|| false);
    let is_copied = *copied.read();

    rsx! {
        section { id: "overview-hero", class: "dx-hero-shell", "aria-label": "{title}",
            div { class: "dx-hero-heading",
                span { class: "dx-hero-subtitle",
                    span { class: "dx-hero-eyebrow-dot", "aria-hidden": "true" }
                    "{subtitle}"
                }
                h1 { class: "dx-hero-title", "{title}" }
            }
            p { class: "dx-hero-summary", "{summary}" }
            div { class: "dx-hero-command",
                span { class: "dx-hero-prompt", "aria-hidden": "true", "$" }
                code { tabindex: "0", "{command}" }
                button {
                    r#type: "button",
                    class: if is_copied { "kit-copy-icon-btn kit-copy-btn--copied" } else { "kit-copy-icon-btn" },
                    title: if is_copied { "Copied!" } else { "Copy install command" },
                    "aria-label": if is_copied { "Copied install command" } else { "Copy install command" },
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
    }
}
