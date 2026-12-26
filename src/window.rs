//! GPUI-style preview window chrome (`DEMO` / `CODE` tabs, optional `Styled` / `Headless` mode
//! toggle, viewport switcher, CSS donut isolation boundary, optional `iframe_src` sandbox, `Copy`,
//! `Reset`, and `Expand` / `Escape`).

use dioxus::prelude::*;

use crate::browser;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ViewportMode {
    Desktop,
    Tablet,
    Mobile,
}

impl ViewportMode {
    const fn stage_class(self) -> &'static str {
        match self {
            Self::Desktop => "kit-preview-stage kit-preview-stage--desktop",
            Self::Tablet => "kit-preview-stage kit-preview-stage--tablet",
            Self::Mobile => "kit-preview-stage kit-preview-stage--mobile",
        }
    }
}

/// Interactive GPUI-style window frame with `DEMO` / `CODE` tabs, optional built-in
/// `Styled` / `Headless` presentation switcher, Desktop/Tablet/Mobile viewport simulation,
/// CSS `@scope` isolation (`data-dx-demo-boundary`), optional `iframe_src` full-document
/// sandboxing, one-click `Copy`, optional `Reset`, and `Expand` / `Escape` fullscreen.
#[component]
pub fn PreviewWindow(
    /// Title centered in the top window chrome bar.
    title: &'static str,
    /// Source snippet shown in the `CODE` tab (and used as the Styled snippet when `headless_code`
    /// is provided).
    code: &'static str,
    /// Optional headless source snippet displayed in the `CODE` tab and copied when `Headless`
    /// mode is selected.
    #[props(default)]
    headless_code: Option<&'static str>,
    /// Optional controlled presentation state (`true` = `Styled`, `false` = `Headless`).
    /// Setting `styled`, `on_styled_change`, or `headless_code` enables the built-in
    /// `Styled | Headless` segmented toggle in the main window chrome beside `DEMO | CODE`.
    #[props(default)]
    styled: Option<bool>,
    /// Callback invoked when the user switches between `Styled` (`true`) and `Headless` (`false`).
    #[props(default)]
    on_styled_change: Option<EventHandler<bool>>,
    /// Optional reset handler rendered as a `Reset` button in the chrome bar.
    #[props(default)]
    on_reset: Option<EventHandler<()>>,
    /// Show Desktop / Tablet / Mobile viewport width switcher in the `DEMO` tab.
    #[props(default = true)]
    viewport_controls: bool,
    /// Optional URL rendered inside an isolated `<iframe>` instead of inline `children`.
    #[props(default)]
    iframe_src: Option<&'static str>,
    /// CSS height of the sandboxed `<iframe>` when `iframe_src` is set.
    #[props(default = "360px")]
    iframe_height: &'static str,
    /// Optional interactive demo control bar rendered between the window chrome and stage in
    /// `DEMO` mode.
    #[props(default)]
    toolbar: Option<Element>,
    /// Live preview content rendered inside the isolated `DEMO` tab.
    #[props(default)]
    children: Element,
) -> Element {
    let mut tab = use_signal(|| "demo");
    let mut local_styled = use_signal(|| true);
    let mut fullscreen = use_signal(|| false);
    let mut viewport = use_signal(|| ViewportMode::Desktop);

    let is_code = *tab.read() == "code";
    let is_fs = *fullscreen.read();
    let cur_vp = *viewport.read();
    let is_styled = styled.unwrap_or_else(|| *local_styled.read());
    let show_mode_toggle =
        styled.is_some() || on_styled_change.is_some() || headless_code.is_some();
    let active_code = if is_styled { code } else { headless_code.unwrap_or(code) };
    let has_iframe = iframe_src.is_some();

    let body_class = if is_code {
        "kit-preview-body kit-preview-body--code"
    } else if has_iframe {
        "kit-preview-body kit-preview-body--iframe"
    } else {
        "kit-preview-body"
    };

    rsx! {
        div {
            class: if is_fs { "kit-window-frame kit-window-frame--fullscreen" } else { "kit-window-frame" },
            tabindex: if is_fs { "0" } else { "-1" },
            onkeydown: move |evt| {
                if evt.key() == Key::Named(NamedKey::Escape) && *fullscreen.read() {
                    fullscreen.set(false);
                }
            },
            WindowChrome {
                title,
                is_code,
                on_tab_change: move |next| tab.set(next),
                show_mode_toggle,
                is_styled,
                on_mode_change: move |next| {
                    local_styled.set(next);
                    if let Some(cb) = on_styled_change {
                        cb.call(next);
                    }
                },
                viewport_controls,
                cur_vp,
                on_viewport_change: move |vp| viewport.set(vp),
                active_code,
                on_reset,
                is_fs,
                on_toggle_fs: move |()| {
                    let next = !*fullscreen.read();
                    fullscreen.set(next);
                },
            }
            if !is_code {
                if let Some(tb) = toolbar {
                    div {
                        class: "kit-preview-toolbar",
                        role: "toolbar",
                        "aria-label": "{title} controls",
                        {tb}
                    }
                }
            }
            div {
                role: "tabpanel",
                class: "{body_class}",
                if is_code {
                    pre { class: "kit-code-block",
                        code { "{active_code}" }
                    }
                } else if let Some(src) = iframe_src {
                    div { class: "{cur_vp.stage_class()}",
                        iframe {
                            class: "kit-preview-iframe",
                            src: "{src}",
                            title: "{title}",
                            style: "height: {iframe_height};",
                            loading: "lazy",
                        }
                    }
                } else {
                    div {
                        class: "{cur_vp.stage_class()}",
                        "data-dx-demo-boundary": "true",
                        {children}
                    }
                }
            }
        }
    }
}

#[component]
#[allow(clippy::too_many_arguments)]
fn WindowChrome(
    title: &'static str,
    is_code: bool,
    on_tab_change: EventHandler<&'static str>,
    show_mode_toggle: bool,
    is_styled: bool,
    on_mode_change: EventHandler<bool>,
    viewport_controls: bool,
    cur_vp: ViewportMode,
    on_viewport_change: EventHandler<ViewportMode>,
    active_code: &'static str,
    on_reset: Option<EventHandler<()>>,
    is_fs: bool,
    on_toggle_fs: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "kit-window-chrome",
            div { class: "kit-window-left",
                div { class: "kit-window-dots", "aria-hidden": "true",
                    span { class: "kit-dot kit-dot--red" }
                    span { class: "kit-dot kit-dot--yellow" }
                    span { class: "kit-dot kit-dot--green" }
                }
                div { class: "kit-window-tabs", role: "tablist", "aria-label": "Preview view",
                    button {
                        r#type: "button",
                        role: "tab",
                        class: if is_code { "kit-window-tab" } else { "kit-window-tab kit-window-tab-active" },
                        "aria-selected": if is_code { "false" } else { "true" },
                        onclick: move |_| on_tab_change.call("demo"),
                        "DEMO"
                    }
                    button {
                        r#type: "button",
                        role: "tab",
                        class: if is_code { "kit-window-tab kit-window-tab-active" } else { "kit-window-tab" },
                        "aria-selected": if is_code { "true" } else { "false" },
                        onclick: move |_| on_tab_change.call("code"),
                        "CODE"
                    }
                }
                if show_mode_toggle {
                    div {
                        class: "kit-window-tabs",
                        role: "group",
                        "aria-label": "Presentation mode",
                        button {
                            r#type: "button",
                            class: if is_styled { "kit-window-tab kit-window-tab-active" } else { "kit-window-tab" },
                            "aria-pressed": if is_styled { "true" } else { "false" },
                            onclick: move |_| on_mode_change.call(true),
                            "Styled"
                        }
                        button {
                            r#type: "button",
                            class: if is_styled { "kit-window-tab" } else { "kit-window-tab kit-window-tab-active" },
                            "aria-pressed": if is_styled { "false" } else { "true" },
                            onclick: move |_| on_mode_change.call(false),
                            "Headless"
                        }
                    }
                }
            }
            span { class: "kit-window-title", "{title}" }
            WindowActions {
                is_code,
                viewport_controls,
                cur_vp,
                on_viewport_change,
                active_code,
                on_reset,
                is_fs,
                on_toggle_fs,
            }
        }
    }
}

#[component]
fn WindowActions(
    is_code: bool,
    viewport_controls: bool,
    cur_vp: ViewportMode,
    on_viewport_change: EventHandler<ViewportMode>,
    active_code: &'static str,
    on_reset: Option<EventHandler<()>>,
    is_fs: bool,
    on_toggle_fs: EventHandler<()>,
) -> Element {
    let mut copied = use_signal(|| false);
    let is_copied = *copied.read();

    rsx! {
        div { class: "kit-window-actions",
            if viewport_controls && !is_code {
                div { class: "kit-viewport-group", role: "group", "aria-label": "Preview viewport size",
                    button {
                        r#type: "button",
                        class: if cur_vp == ViewportMode::Desktop { "kit-viewport-btn kit-viewport-btn--active" } else { "kit-viewport-btn" },
                        title: "Desktop width (100%)",
                        "aria-label": "Desktop preview width",
                        "aria-pressed": if cur_vp == ViewportMode::Desktop { "true" } else { "false" },
                        onclick: move |_| on_viewport_change.call(ViewportMode::Desktop),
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
                        class: if cur_vp == ViewportMode::Tablet { "kit-viewport-btn kit-viewport-btn--active" } else { "kit-viewport-btn" },
                        title: "Tablet width (720px)",
                        "aria-label": "Tablet preview width",
                        "aria-pressed": if cur_vp == ViewportMode::Tablet { "true" } else { "false" },
                        onclick: move |_| on_viewport_change.call(ViewportMode::Tablet),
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
                        class: if cur_vp == ViewportMode::Mobile { "kit-viewport-btn kit-viewport-btn--active" } else { "kit-viewport-btn" },
                        title: "Mobile width (390px)",
                        "aria-label": "Mobile preview width",
                        "aria-pressed": if cur_vp == ViewportMode::Mobile { "true" } else { "false" },
                        onclick: move |_| on_viewport_change.call(ViewportMode::Mobile),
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
            button {
                r#type: "button",
                class: if is_copied { "kit-pill-btn kit-copy-btn--copied" } else { "kit-pill-btn" },
                title: "Copy snippet",
                "data-copied": if is_copied { "true" } else { "false" },
                onclick: move |_| {
                    browser::copy_text(active_code);
                    copied.set(true);
                    spawn(async move {
                        browser::sleep_ms(1800).await;
                        copied.set(false);
                    });
                },
                if is_copied { "Copied ✓" } else { "Copy" }
            }
            if let Some(reset_cb) = on_reset {
                button {
                    r#type: "button",
                    class: "kit-pill-btn",
                    title: "Reset demo state",
                    onclick: move |_| reset_cb.call(()),
                    svg {
                        width: "12", height: "12", view_box: "0 0 24 24", fill: "none",
                        stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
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
                title: if is_fs { "Exit fullscreen (Escape)" } else { "Expand preview" },
                onclick: move |_| on_toggle_fs.call(()),
                if is_fs {
                    svg {
                        width: "12", height: "12", view_box: "0 0 24 24", fill: "none",
                        stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                        "aria-hidden": "true",
                        polyline { points: "4 14 10 14 10 20" }
                        polyline { points: "20 10 14 10 14 4" }
                        line { x1: "14", y1: "10", x2: "21", y2: "3" }
                        line { x1: "3", y1: "21", x2: "10", y2: "14" }
                    }
                    "Exit"
                } else {
                    svg {
                        width: "12", height: "12", view_box: "0 0 24 24", fill: "none",
                        stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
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
}

/// Compact labeled control group for use inside [`PreviewWindow`]'s `toolbar` slot.
#[component]
pub fn DemoControlGroup(
    /// Optional short uppercase label displayed before the pill controls.
    #[props(default)]
    label: Option<&'static str>,
    /// Control buttons (e.g. [`DemoControlButton`]) grouped inside this segment.
    children: Element,
) -> Element {
    rsx! {
        div { class: "kit-demo-ctrl-group", role: "group",
            if let Some(lbl) = label {
                span { class: "kit-demo-ctrl-label", "{lbl}" }
            }
            div { class: "kit-demo-ctrl-pills", {children} }
        }
    }
}

/// Interactive pill button for [`DemoControlGroup`] inside [`PreviewWindow`]'s `toolbar` slot.
#[component]
pub fn DemoControlButton(
    /// Visible button label.
    label: &'static str,
    /// Whether this option is currently active/selected.
    #[props(default = false)]
    active: bool,
    /// Optional short badge rendered beside the label (e.g. `"2D"`, `"3D"`, `"Auto"`).
    #[props(default)]
    badge: Option<&'static str>,
    /// Click handler invoked when the user activates this control.
    on_click: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: if active {
                "kit-demo-ctrl-btn kit-demo-ctrl-btn--active"
            } else {
                "kit-demo-ctrl-btn"
            },
            "aria-pressed": if active { "true" } else { "false" },
            onclick: move |_| on_click.call(()),
            span { "{label}" }
            if let Some(b) = badge {
                span { class: "kit-demo-ctrl-badge", "{b}" }
            }
        }
    }
}
