//! GPUI-style preview window chrome (`DEMO` / `CODE` tabs, `Styled` / `Headless` switcher,
//! optional `RSX` / `CSS` sub-tabs, viewport switcher, CSS donut isolation boundary, optional
//! `iframe_src` sandbox, `Copy`, `Reset`, and `Expand` / `Escape`).

mod controls;

use dioxus::prelude::*;

use crate::browser;
use controls::{
    CodeModeSwitcher, FullscreenIcon, ResetIcon, StyledCodeFile, StyledFileSwitcher, ViewportMode,
    ViewportSwitcher,
};

/// Interactive GPUI-style window frame with styled-only `DEMO` preview and `CODE` tab featuring
/// `Styled | Headless` (plus optional `RSX | CSS`) copyable snippets, Desktop/Tablet/Mobile
/// viewport simulation, CSS `@scope` isolation (`data-dx-demo-boundary`), optional `iframe_src`
/// full-document sandboxing, one-click `Copy`, optional `Reset`, and `Expand` / `Escape`.
#[component]
pub fn PreviewWindow(
    /// Title centered in the top window chrome bar.
    title: &'static str,
    /// Source snippet shown in the `CODE` tab (and used as the Styled RSX snippet when
    /// `headless_code` is provided).
    code: &'static str,
    /// Optional headless source snippet displayed in the `CODE` tab and copied when `Headless`
    /// code mode is selected.
    #[props(default)]
    headless_code: Option<&'static str>,
    /// Optional copy-paste CSS snippet shown as a `CSS` sub-tab when `Styled` code mode is active.
    #[props(default)]
    styled_css: Option<&'static str>,
    /// Optional controlled mode state (`true` = `Styled`, `false` = `Headless`).
    /// When `styled` or `on_styled_change` is provided, the `Styled | Headless` switcher stays
    /// visible in both `DEMO` and `CODE` modes; otherwise `DEMO` stays styled-only and the
    /// switcher appears in `CODE` mode when `headless_code` is provided.
    #[props(default)]
    styled: Option<bool>,
    /// Callback invoked when the user switches between `Styled` (`true`) and `Headless` (`false`).
    #[props(default)]
    on_styled_change: Option<EventHandler<bool>>,
    /// Optional reset handler rendered as a `Reset` button in the chrome bar.
    #[props(default)]
    on_reset: Option<EventHandler<()>>,
    /// Show Desktop / Tablet (720px) / Mobile (390px) viewport switcher buttons.
    #[props(default = true)]
    viewport_controls: bool,
    /// Optional URL rendered inside a fully sandboxed `<iframe>` instead of inline `children`.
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
    let mut code_file = use_signal(|| StyledCodeFile::Rsx);
    let mut fullscreen = use_signal(|| false);
    let mut viewport = use_signal(|| ViewportMode::Desktop);
    let mut copied = use_signal(|| false);

    let is_code = *tab.read() == "code";
    let is_fs = *fullscreen.read();
    let cur_vp = *viewport.read();
    let is_copied = *copied.read();
    let is_styled = styled.unwrap_or_else(|| *local_styled.read());
    let cur_file = *code_file.read();
    let has_live_toggle = styled.is_some() || on_styled_change.is_some();
    let show_mode_switcher = has_live_toggle || (is_code && headless_code.is_some());
    let active_code = resolve_active_code(code, headless_code, styled_css, is_styled, cur_file);

    let body_class = if is_code {
        "kit-preview-body kit-preview-body--code"
    } else if iframe_src.is_some() {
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
            PreviewWindowChrome {
                title,
                is_code,
                is_styled,
                cur_file,
                show_code_switcher: show_mode_switcher,
                show_css_subtab: is_code && is_styled && styled_css.is_some(),
                viewport_controls,
                cur_vp,
                is_copied,
                is_fs,
                on_tab: move |next| tab.set(next),
                on_code_mode: move |next| {
                    local_styled.set(next);
                    if !next {
                        code_file.set(StyledCodeFile::Rsx);
                    }
                    if let Some(cb) = on_styled_change {
                        cb.call(next);
                    }
                },
                on_code_file: move |next| code_file.set(next),
                on_viewport: move |next| viewport.set(next),
                on_copy: move |()| {
                    browser::copy_text(active_code);
                    copied.set(true);
                    spawn(async move {
                        browser::sleep_ms(1800).await;
                        copied.set(false);
                    });
                },
                on_reset,
                on_toggle_fs: move |()| {
                    let next = !*fullscreen.read();
                    fullscreen.set(next);
                },
            }
            if !is_code {
                if let Some(tb) = toolbar {
                    div { class: "kit-preview-toolbar", role: "toolbar", "aria-label": "{title} controls",
                        {tb}
                    }
                }
            }
            div { role: "tabpanel", class: "{body_class}",
                if is_code {
                    pre { class: "kit-code-block", tabindex: "0", code { "{active_code}" } }
                } else if let Some(src) = iframe_src {
                    div { class: "{cur_vp.stage_class()}",
                        iframe {
                            class: "kit-preview-iframe", src: "{src}", title: "{title}",
                            style: "height: {iframe_height};", "loading": "lazy",
                        }
                    }
                } else {
                    div { class: "{cur_vp.stage_class()}", "data-dx-demo-boundary": "true",
                        {children}
                    }
                }
            }
        }
    }
}

fn resolve_active_code(
    code: &'static str,
    headless_code: Option<&'static str>,
    styled_css: Option<&'static str>,
    is_styled: bool,
    cur_file: StyledCodeFile,
) -> &'static str {
    if is_styled {
        if cur_file == StyledCodeFile::Css {
            styled_css.unwrap_or(code)
        } else {
            code
        }
    } else {
        headless_code.unwrap_or(code)
    }
}

#[component]
fn PreviewWindowChrome(
    title: &'static str,
    is_code: bool,
    is_styled: bool,
    cur_file: StyledCodeFile,
    show_code_switcher: bool,
    show_css_subtab: bool,
    viewport_controls: bool,
    cur_vp: ViewportMode,
    is_copied: bool,
    is_fs: bool,
    on_tab: EventHandler<&'static str>,
    on_code_mode: EventHandler<bool>,
    on_code_file: EventHandler<StyledCodeFile>,
    on_viewport: EventHandler<ViewportMode>,
    on_copy: EventHandler<()>,
    on_reset: Option<EventHandler<()>>,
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
                div { class: "kit-window-tabs", role: "tablist", "aria-label": "Demo or Code",
                    button {
                        r#type: "button", role: "tab", class: "kit-window-tab",
                        "aria-selected": if is_code { "false" } else { "true" },
                        onclick: move |_| on_tab.call("demo"),
                        "DEMO"
                    }
                    button {
                        r#type: "button", role: "tab", class: "kit-window-tab",
                        "aria-selected": if is_code { "true" } else { "false" },
                        onclick: move |_| on_tab.call("code"),
                        "CODE"
                    }
                }
                if show_code_switcher {
                    CodeModeSwitcher { is_styled, on_select: move |next| on_code_mode.call(next) }
                }
                if show_css_subtab {
                    StyledFileSwitcher { active: cur_file, on_select: move |next| on_code_file.call(next) }
                }
            }
            span { class: "kit-window-title", "{title}" }
            div { class: "kit-window-actions",
                if viewport_controls && !is_code {
                    ViewportSwitcher { current: cur_vp, on_select: move |next| on_viewport.call(next) }
                }
                button {
                    r#type: "button",
                    class: if is_copied { "kit-pill-btn kit-copy-btn--copied" } else { "kit-pill-btn" },
                    title: "Copy snippet",
                    "data-copied": if is_copied { "true" } else { "false" },
                    onclick: move |_| on_copy.call(()),
                    if is_copied { "Copied ✓" } else { "Copy" }
                }
                if let Some(reset_cb) = on_reset {
                    button {
                        r#type: "button", class: "kit-pill-btn", title: "Reset demo state",
                        onclick: move |_| reset_cb.call(()),
                        ResetIcon {}
                        "Reset"
                    }
                }
                button {
                    r#type: "button", class: "kit-pill-btn",
                    title: if is_fs { "Exit fullscreen (Esc)" } else { "Fullscreen preview" },
                    "aria-pressed": if is_fs { "true" } else { "false" },
                    onclick: move |_| on_toggle_fs.call(()),
                    FullscreenIcon { is_fs }
                    if is_fs { "Exit" } else { "Expand" }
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
