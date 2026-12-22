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
                            svg {
                                width: "12",
                                height: "12",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                "aria-hidden": "true",
                                polyline { points: "1 4 1 10 7 10" }
                                path { d: "M3.51 15a9 9 0 1 0 2.13-9.36L1 10" }
                            }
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
                        if is_fs {
                            svg {
                                width: "12",
                                height: "12",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                "aria-hidden": "true",
                                polyline { points: "4 14 10 14 10 20" }
                                polyline { points: "20 10 14 10 14 4" }
                                line { x1: "14", y1: "10", x2: "21", y2: "3" }
                                line { x1: "3", y1: "21", x2: "10", y2: "14" }
                            }
                            "Exit"
                        } else {
                            svg {
                                width: "12",
                                height: "12",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                "aria-hidden": "true",
                                polyline { points: "15 3 21 3 21 9" }
                                polyline { points: "9 21 3 21 3 15" }
                                line { x1: "21", y1: "3", x2: "14", y2: "10" }
                                line { x1: "3", y1: "21", x2: "10", y2: "14" }
                            }
                            "Expand"
                        }
                    }
                }
            }
            div {
                role: "tabpanel",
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
