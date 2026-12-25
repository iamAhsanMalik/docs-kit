//! Theme-aware loading spinners, overlays, and shimmer skeletons for `dx-docs-kit`.
//!
//! All primitives are pure HTML/CSS with zero `document::eval`, respect
//! `prefers-reduced-motion: reduce`, and inherit `--kit-accent`, `--kit-bg`,
//! `--kit-fg`, and `--kit-border` from [`crate::shell::DocsShell`].

use dioxus::prelude::*;

/// Visual diameter preset for [`DocsSpinner`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SpinnerSize {
    /// Compact 16px inline spinner (buttons, badges, toolbar indicators).
    Sm,
    /// Standard 24px spinner (cards, panels, inline loading states).
    #[default]
    Md,
    /// Prominent 36px spinner (full-pane or splash loading overlays).
    Lg,
}

impl SpinnerSize {
    /// Returns the CSS modifier class for this spinner size.
    #[must_use]
    pub const fn as_class(self) -> &'static str {
        match self {
            Self::Sm => "kit-spinner--sm",
            Self::Md => "kit-spinner--md",
            Self::Lg => "kit-spinner--lg",
        }
    }
}

/// Accessible, theme-aware circular loading spinner.
#[component]
pub fn DocsSpinner(
    /// Spinner diameter preset (defaults to [`SpinnerSize::Md`]).
    #[props(default)]
    size: SpinnerSize,
    /// Optional visible status label rendered beside the spinner.
    #[props(default)]
    label: Option<&'static str>,
    /// Optional extra CSS class names appended to the wrapper.
    #[props(default)]
    class: Option<&'static str>,
) -> Element {
    let size_cls = size.as_class();
    let cls = match class {
        Some(extra) if !extra.is_empty() => format!("kit-spinner {size_cls} {extra}"),
        _ => format!("kit-spinner {size_cls}"),
    };
    let aria_label = label.unwrap_or("Loading");

    rsx! {
        span {
            class: "{cls}",
            role: "status",
            "aria-live": "polite",
            "aria-label": "{aria_label}",
            span { class: "kit-spinner-ring", "aria-hidden": "true" }
            if let Some(text) = label {
                span { class: "kit-spinner-label", "{text}" }
            }
        }
    }
}

/// Centered themed loading overlay for initial hydration, route transitions, or heavy panes.
#[component]
pub fn DocsLoadingOverlay(
    /// Primary status message (defaults to `"Loading..."`).
    #[props(default)]
    label: Option<&'static str>,
    /// Optional secondary hint rendered below the status message.
    #[props(default)]
    description: Option<&'static str>,
    /// When `true`, covers the full viewport (`position: fixed`); otherwise covers its
    /// nearest positioned ancestor (`position: absolute`).
    #[props(default)]
    fullscreen: bool,
    /// Optional brand logo rendered above the spinner.
    #[props(default)]
    logo: Option<Element>,
) -> Element {
    let cls = if fullscreen {
        "kit-loading-overlay kit-loading-overlay--fullscreen"
    } else {
        "kit-loading-overlay"
    };
    let heading = label.unwrap_or("Loading...");

    rsx! {
        div {
            class: "{cls}",
            role: "status",
            "aria-live": "polite",
            "aria-busy": "true",
            div { class: "kit-loading-card",
                if let Some(brand) = logo {
                    div { class: "kit-loading-logo", "aria-hidden": "true", {brand} }
                }
                DocsSpinner { size: SpinnerSize::Lg }
                span { class: "kit-loading-title", "{heading}" }
                if let Some(desc) = description {
                    span { class: "kit-loading-desc", "{desc}" }
                }
            }
        }
    }
}

/// Animated shimmer skeleton block for deferred charts, cards, or tables.
#[component]
pub fn DocsSkeleton(
    /// Optional CSS width (e.g. `"100%"`, `"240px"`).
    #[props(default)]
    width: Option<&'static str>,
    /// Optional CSS height per line/block (e.g. `"16px"`, `"220px"`).
    #[props(default)]
    height: Option<&'static str>,
    /// Number of stacked shimmer lines to render (defaults to `1`, clamped to `>= 1`).
    #[props(default = 1)]
    lines: usize,
    /// Optional extra CSS class names.
    #[props(default)]
    class: Option<&'static str>,
) -> Element {
    let count = lines.max(1);
    let cls = match class {
        Some(extra) if !extra.is_empty() => format!("kit-skeleton {extra}"),
        _ => "kit-skeleton".to_string(),
    };
    let base_w = width.unwrap_or("100%");
    let base_h = height.unwrap_or("14px");

    rsx! {
        div {
            class: "{cls}",
            role: "status",
            "aria-label": "Loading content",
            "aria-busy": "true",
            for idx in 0..count {
                {
                    let line_w = if count > 1 && idx + 1 == count {
                        "72%"
                    } else {
                        base_w
                    };
                    let style = format!("width: {line_w}; height: {base_h};");
                    rsx! {
                        div {
                            key: "sk-{idx}",
                            class: "kit-skeleton-line",
                            style: "{style}",
                            "aria-hidden": "true",
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SpinnerSize;

    #[test]
    fn spinner_size_classes_and_default() {
        assert_eq!(SpinnerSize::default(), SpinnerSize::Md);
        assert_eq!(SpinnerSize::Sm.as_class(), "kit-spinner--sm");
        assert_eq!(SpinnerSize::Md.as_class(), "kit-spinner--md");
        assert_eq!(SpinnerSize::Lg.as_class(), "kit-spinner--lg");
    }
}
