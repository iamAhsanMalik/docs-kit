//! Auxiliary chrome controls for [`super::PreviewWindow`].

use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ViewportMode {
    Desktop,
    Tablet,
    Mobile,
}

impl ViewportMode {
    pub(super) const fn stage_class(self) -> &'static str {
        match self {
            Self::Desktop => "kit-preview-stage kit-preview-stage--desktop",
            Self::Tablet => "kit-preview-stage kit-preview-stage--tablet",
            Self::Mobile => "kit-preview-stage kit-preview-stage--mobile",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum StyledCodeFile {
    Rsx,
    Css,
}

#[component]
pub(super) fn CodeModeSwitcher(is_styled: bool, on_select: EventHandler<bool>) -> Element {
    rsx! {
        div { class: "kit-window-tabs", role: "group", "aria-label": "Code style mode",
            button {
                r#type: "button",
                class: if is_styled { "kit-window-tab kit-window-tab-active" } else { "kit-window-tab" },
                "aria-pressed": if is_styled { "true" } else { "false" },
                onclick: move |_| on_select.call(true),
                "Styled"
            }
            button {
                r#type: "button",
                class: if is_styled { "kit-window-tab" } else { "kit-window-tab kit-window-tab-active" },
                "aria-pressed": if is_styled { "false" } else { "true" },
                onclick: move |_| on_select.call(false),
                "Headless"
            }
        }
    }
}

#[component]
pub(super) fn StyledFileSwitcher(
    active: StyledCodeFile,
    on_select: EventHandler<StyledCodeFile>,
) -> Element {
    rsx! {
        div { class: "kit-window-tabs", role: "group", "aria-label": "Styled code file",
            button {
                r#type: "button",
                class: if active == StyledCodeFile::Rsx { "kit-window-tab kit-window-tab-active" } else { "kit-window-tab" },
                "aria-pressed": if active == StyledCodeFile::Rsx { "true" } else { "false" },
                onclick: move |_| on_select.call(StyledCodeFile::Rsx),
                "RSX"
            }
            button {
                r#type: "button",
                class: if active == StyledCodeFile::Css { "kit-window-tab kit-window-tab-active" } else { "kit-window-tab" },
                "aria-pressed": if active == StyledCodeFile::Css { "true" } else { "false" },
                onclick: move |_| on_select.call(StyledCodeFile::Css),
                "CSS"
            }
        }
    }
}

#[component]
pub(super) fn ViewportSwitcher(
    current: ViewportMode,
    on_select: EventHandler<ViewportMode>,
) -> Element {
    rsx! {
        div { class: "kit-viewport-group", role: "group", "aria-label": "Preview viewport size",
            button {
                r#type: "button",
                class: if current == ViewportMode::Desktop { "kit-viewport-btn kit-viewport-btn--active" } else { "kit-viewport-btn" },
                title: "Desktop width (100%)",
                "aria-label": "Desktop preview width",
                "aria-pressed": if current == ViewportMode::Desktop { "true" } else { "false" },
                onclick: move |_| on_select.call(ViewportMode::Desktop),
                svg {
                    width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                    stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                    "aria-hidden": "true",
                    rect { x: "2", y: "3", width: "20", height: "14", rx: "2" }
                    line { x1: "8", y1: "21", x2: "16", y2: "21" }
                    line { x1: "12", y1: "17", x2: "12", y2: "21" }
                }
            }
            button {
                r#type: "button",
                class: if current == ViewportMode::Tablet { "kit-viewport-btn kit-viewport-btn--active" } else { "kit-viewport-btn" },
                title: "Tablet width (720px)",
                "aria-label": "Tablet preview width",
                "aria-pressed": if current == ViewportMode::Tablet { "true" } else { "false" },
                onclick: move |_| on_select.call(ViewportMode::Tablet),
                svg {
                    width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                    stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                    "aria-hidden": "true",
                    rect { x: "4", y: "2", width: "16", height: "20", rx: "2" }
                    line { x1: "12", y1: "18", x2: "12.01", y2: "18" }
                }
            }
            button {
                r#type: "button",
                class: if current == ViewportMode::Mobile { "kit-viewport-btn kit-viewport-btn--active" } else { "kit-viewport-btn" },
                title: "Mobile width (390px)",
                "aria-label": "Mobile preview width",
                "aria-pressed": if current == ViewportMode::Mobile { "true" } else { "false" },
                onclick: move |_| on_select.call(ViewportMode::Mobile),
                svg {
                    width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                    stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                    "aria-hidden": "true",
                    rect { x: "6", y: "2", width: "12", height: "20", rx: "2" }
                    line { x1: "12", y1: "18", x2: "12.01", y2: "18" }
                }
            }
        }
    }
}

#[component]
pub(super) fn ResetIcon() -> Element {
    rsx! {
        svg {
            width: "12", height: "12", view_box: "0 0 24 24", fill: "none",
            stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
            "aria-hidden": "true",
            polyline { points: "1 4 1 10 7 10" }
            path { d: "M3.51 15a9 9 0 1 0 2.13-9.36L1 10" }
        }
    }
}

#[component]
pub(super) fn FullscreenIcon(is_fs: bool) -> Element {
    if is_fs {
        rsx! {
            svg {
                width: "12", height: "12", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                "aria-hidden": "true",
                polyline { points: "4 14 10 14 10 20" }
                polyline { points: "20 10 14 10 14 4" }
                line { x1: "14", y1: "10", x2: "21", y2: "3" }
                line { x1: "3", y1: "21", x2: "10", y2: "14" }
            }
        }
    } else {
        rsx! {
            svg {
                width: "12", height: "12", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                "aria-hidden": "true",
                polyline { points: "15 3 21 3 21 9" }
                polyline { points: "9 21 3 21 3 15" }
                line { x1: "21", y1: "3", x2: "14", y2: "10" }
                line { x1: "3", y1: "21", x2: "10", y2: "14" }
            }
        }
    }
}
