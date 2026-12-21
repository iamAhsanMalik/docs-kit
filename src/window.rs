//! GPUI-style preview window chrome (`DEMO` / `CODE` tabs, `Reset`, `Expand` / `Escape`).

use dioxus::prelude::*;

/// Interactive GPUI-style window frame with `DEMO` / `CODE` tabs, optional `Reset`,
/// and `Expand` / `Escape` fullscreen preview.
#[component]
pub fn PreviewWindow(
    /// Title centered in the top window chrome bar.
    title: &'static str,
    /// Copy-ready Rust/RSX code displayed in the `CODE` tab.
    code: &'static str,
    /// Optional reset handler rendered as a `Reset` button in the chrome bar.
    #[props(default)]
    on_reset: Option<EventHandler<()>>,
    /// Live preview content rendered in the `DEMO` tab.
    children: Element,
) -> Element {
    let mut tab = use_signal(|| "demo");
    let mut fullscreen = use_signal(|| false);

    let is_code = *tab.read() == "code";
    let is_fs = *fullscreen.read();

    rsx! {
        div {
            class: if is_fs { "kit-window-frame kit-window-frame--fullscreen" } else { "kit-window-frame" },
            tabindex: if is_fs { "0" } else { "-1" },
            onkeydown: move |evt| {
                if is_fs && evt.key() == Key::Named(NamedKey::Escape) {
                    fullscreen.set(false);
                }
            },
            div { class: "kit-window-chrome",
                div { class: "kit-window-left",
                    div { class: "kit-window-dots", "aria-hidden": "true",
                        span { class: "kit-dot kit-dot--red" }
                        span { class: "kit-dot kit-dot--yellow" }
                        span { class: "kit-dot kit-dot--green" }
                    }
                    div {
                        class: "kit-window-tabs",
                        role: "tablist",
                        "aria-label": "Demo or Code",
                        button {
                            r#type: "button",
                            role: "tab",
                            class: "kit-window-tab",
                            "aria-selected": if !is_code { "true" } else { "false" },
                            onclick: move |_| tab.set("demo"),
                            "DEMO"
                        }
                        button {
                            r#type: "button",
                            role: "tab",
                            class: "kit-window-tab",
                            "aria-selected": if is_code { "true" } else { "false" },
                            onclick: move |_| tab.set("code"),
                            "CODE"
                        }
                    }
                }
                span { class: "kit-window-title", "{title}" }
                div { class: "kit-window-actions",
                    if let Some(reset_cb) = on_reset {
                        button {
                            r#type: "button",
                            class: "kit-pill-btn",
                            title: "Reset demo state",
                            onclick: move |_| reset_cb.call(()),
                            "Reset"
                        }
                    }
                    button {
                        r#type: "button",
                        class: "kit-pill-btn",
                        title: if is_fs { "Exit fullscreen (Esc)" } else { "Fullscreen preview" },
                        "aria-pressed": if is_fs { "true" } else { "false" },
                        onclick: move |_| {
                            let next = !*fullscreen.read();
                            fullscreen.set(next);
                        },
                        if is_fs { "Exit" } else { "Expand" }
                    }
                }
            }
            div {
                class: if is_code { "kit-preview-body kit-preview-body--code" } else { "kit-preview-body" },
                if is_code {
                    pre { class: "kit-code-block",
                        code { "{code}" }
                    }
                } else {
                    {children}
                }
            }
        }
    }
}
