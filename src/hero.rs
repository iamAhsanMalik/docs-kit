//! Linear-style hero banner powered directly by `hero.css` and `kit-bridge.css`.

use dioxus::prelude::*;

/// Hero header rendered with `.dx-hero-shell` glow, eyebrow badge,
/// display title, summary, `$` CLI install command, and primary/secondary CTAs.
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
                code { "{command}" }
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
