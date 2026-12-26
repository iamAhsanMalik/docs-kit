//! Sticky top navigation bar with brand, searchable version/locale comboboxes, accent dots, and theme toggle.

use dioxus::prelude::*;

use crate::browser;
use crate::theme::{AccentTheme, ColorTheme};

use super::types::{LocaleOption, MobileSheet, ShellLabels, TopNavItem, VersionOption};

#[component]
pub(super) fn ShellNavbar(
    brand_name: &'static str,
    version: &'static str,
    github_url: &'static str,
    active_id: &'static str,
    home_id: &'static str,
    first_doc_id: &'static str,
    first_api_id: &'static str,
    on_select: EventHandler<&'static str>,
    logo: Option<Element>,
    top_nav: &'static [TopNavItem],
    header_extra: Option<Element>,
    versions: &'static [VersionOption],
    cur_ver_id: &'static str,
    cur_ver_label: &'static str,
    on_version_change: Option<EventHandler<&'static str>>,
    locales: &'static [LocaleOption],
    cur_locale: Option<LocaleOption>,
    cur_locale_label: &'static str,
    on_locale_change: Option<EventHandler<&'static str>>,
    labels: ShellLabels,
    mut theme: Signal<ColorTheme>,
    mut accent: Signal<AccentTheme>,
    mut cmd_open: Signal<bool>,
    mut mobile_sheet: Signal<MobileSheet>,
    mut version_menu_open: Signal<bool>,
    mut locale_menu_open: Signal<bool>,
) -> Element {
    let mut version_query = use_signal(String::new);
    let mut version_focused_idx = use_signal(|| None::<usize>);
    let mut locale_query = use_signal(String::new);
    let mut locale_focused_idx = use_signal(|| None::<usize>);

    use_effect(move || {
        if *version_menu_open.read() {
            browser::focus_selector(".dx-version-combobox-input");
        }
    });
    use_effect(move || {
        if *locale_menu_open.read() {
            browser::focus_selector(".dx-locale-combobox-input");
        }
    });

    let cur_theme = *theme.read();
    let cur_accent = *accent.read();
    let is_light = cur_theme == ColorTheme::Light;
    let is_ver_open = *version_menu_open.read();
    let is_loc_open = *locale_menu_open.read();
    let vq = version_query.read().trim().to_lowercase();
    let lq = locale_query.read().trim().to_lowercase();

    let desktop_versions: Vec<VersionOption> = versions
        .iter()
        .copied()
        .filter(|v| {
            vq.is_empty()
                || v.label.to_lowercase().contains(&vq)
                || v.id.to_lowercase().contains(&vq)
                || v.badge.is_some_and(|b| b.to_lowercase().contains(&vq))
        })
        .collect();
    let desktop_ver_count = desktop_versions.len();
    let active_ver_focus = (*version_focused_idx.read())
        .filter(|_| desktop_ver_count > 0)
        .map(|i| i.min(desktop_ver_count - 1));
    let active_desktop_ver_id = desktop_versions
        .get(active_ver_focus.unwrap_or(0))
        .map(|v| v.id);

    let desktop_locales: Vec<LocaleOption> = locales
        .iter()
        .copied()
        .filter(|loc| {
            lq.is_empty()
                || loc.native_label.to_lowercase().contains(&lq)
                || loc.label.to_lowercase().contains(&lq)
                || loc.code.to_lowercase().contains(&lq)
        })
        .collect();
    let desktop_loc_count = desktop_locales.len();
    let active_loc_focus = (*locale_focused_idx.read())
        .filter(|_| desktop_loc_count > 0)
        .map(|i| i.min(desktop_loc_count - 1));
    let active_desktop_loc_code = desktop_locales
        .get(active_loc_focus.unwrap_or(0))
        .map(|loc| loc.code);

    rsx! {
        if is_ver_open || is_loc_open {
            div {
                class: "kit-dropdown-backdrop",
                "aria-hidden": "true",
                onclick: move |_| {
                    version_menu_open.set(false);
                    locale_menu_open.set(false);
                },
            }
        }

        header { class: "dx-preview-navbar",
            div { class: "dx-navbar-inner",
                div { class: "dx-navbar-primary",
                    div { class: "dx-navbar-brand-zone",
                        button {
                            r#type: "button",
                            class: "dx-navbar-brand",
                            onclick: move |_| {
                                on_select.call(home_id);
                                mobile_sheet.set(MobileSheet::None);
                            },
                            if let Some(custom_logo) = logo {
                                span { class: "dx-navbar-logo-slot", {custom_logo} }
                            } else {
                                svg {
                                    width: "20",
                                    height: "20",
                                    view_box: "0 0 32 32",
                                    fill: "none",
                                    "aria-hidden": "true",
                                    rect { width: "32", height: "32", rx: "8", fill: "currentColor", fill_opacity: "0.10" }
                                    rect { x: "6", y: "17", width: "5", height: "9", rx: "1.5", fill: "#5e6ad2" }
                                    rect { x: "13.5", y: "11", width: "5", height: "15", rx: "1.5", fill: "#38bdf8" }
                                    rect { x: "21", y: "6", width: "5", height: "20", rx: "1.5", fill: "#10b981" }
                                }
                            }
                            span { "{brand_name}" }
                        }

                        if !versions.is_empty() {
                            div { class: "dx-version-wrap",
                                button {
                                    r#type: "button",
                                    class: "dx-version-trigger",
                                    "data-testid": "desktop-version-trigger",
                                    "aria-haspopup": "listbox",
                                    "aria-expanded": if is_ver_open { "true" } else { "false" },
                                    title: "Switch documentation version",
                                    onclick: move |_| {
                                        locale_menu_open.set(false);
                                        let next = !*version_menu_open.read();
                                        if next {
                                            version_query.set(String::new());
                                            version_focused_idx.set(None);
                                        }
                                        version_menu_open.set(next);
                                    },
                                    span { "{cur_ver_label}" }
                                    svg {
                                        width: "12", height: "12", view_box: "0 0 24 24", fill: "none",
                                        stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                        "aria-hidden": "true",
                                        polyline { points: "6 9 12 15 18 9" }
                                    }
                                }
                                if is_ver_open {
                                    div { class: "dx-version-menu dx-combobox-menu",
                                        div { class: "dx-combobox-search-wrap",
                                            svg {
                                                class: "dx-combobox-search-icon",
                                                width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                                                stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                                "aria-hidden": "true",
                                                circle { cx: "11", cy: "11", r: "8" }
                                                line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
                                            }
                                            input {
                                                class: "dx-combobox-input dx-version-combobox-input",
                                                r#type: "search",
                                                role: "combobox",
                                                "aria-expanded": "true",
                                                "aria-controls": "dx-version-listbox",
                                                "aria-label": "Search versions",
                                                placeholder: "Search versions...",
                                                autofocus: true,
                                                value: "{version_query}",
                                                oninput: move |evt| {
                                                    let val = evt.value();
                                                    let has_q = !val.trim().is_empty();
                                                    version_query.set(val);
                                                    version_focused_idx.set(if has_q { Some(0) } else { None });
                                                },
                                                onkeydown: move |evt| {
                                                    match evt.key() {
                                                        Key::Named(NamedKey::ArrowDown) => {
                                                            evt.prevent_default();
                                                            if desktop_ver_count > 0 {
                                                                let next = match active_ver_focus {
                                                                    Some(i) => (i + 1) % desktop_ver_count,
                                                                    None => 0,
                                                                };
                                                                version_focused_idx.set(Some(next));
                                                            }
                                                        }
                                                        Key::Named(NamedKey::ArrowUp) => {
                                                            evt.prevent_default();
                                                            if desktop_ver_count > 0 {
                                                                let prev = match active_ver_focus {
                                                                    Some(0) | None => desktop_ver_count - 1,
                                                                    Some(i) => i - 1,
                                                                };
                                                                version_focused_idx.set(Some(prev));
                                                            }
                                                        }
                                                        Key::Named(NamedKey::Enter) => {
                                                            if let Some(vid) = active_desktop_ver_id {
                                                                evt.prevent_default();
                                                                if let Some(cb) = on_version_change {
                                                                    cb.call(vid);
                                                                }
                                                                version_focused_idx.set(None);
                                                                version_menu_open.set(false);
                                                            }
                                                        }
                                                        _ => {}
                                                    }
                                                },
                                            }
                                        }
                                        div {
                                            id: "dx-version-listbox",
                                            class: "dx-combobox-list",
                                            role: "listbox",
                                            "aria-label": "Documentation versions",
                                            onmouseleave: move |_| version_focused_idx.set(None),
                                            for (idx, ver) in desktop_versions.iter().enumerate() {
                                                {
                                                    let vid = ver.id;
                                                    let is_cur = vid == cur_ver_id;
                                                    let is_foc = active_ver_focus == Some(idx);
                                                    let opt_cls = match (is_cur, is_foc) {
                                                        (true, true) => "dx-version-option dx-version-option-selected dx-version-option-focused",
                                                        (true, false) => "dx-version-option dx-version-option-selected",
                                                        (false, true) => "dx-version-option dx-version-option-focused",
                                                        (false, false) => "dx-version-option",
                                                    };
                                                    rsx! {
                                                        button {
                                                            key: "{vid}",
                                                            r#type: "button",
                                                            role: "option",
                                                            "aria-selected": if is_cur { "true" } else { "false" },
                                                            class: "{opt_cls}",
                                                            onmouseenter: move |_| version_focused_idx.set(Some(idx)),
                                                            onclick: move |_| {
                                                                if let Some(cb) = on_version_change {
                                                                    cb.call(vid);
                                                                }
                                                                version_focused_idx.set(None);
                                                                version_menu_open.set(false);
                                                            },
                                                            span { class: "dx-combobox-opt-main",
                                                                span { "{ver.label}" }
                                                                if let Some(tag) = ver.badge {
                                                                    span { class: "kit-menu-tag", "{tag}" }
                                                                }
                                                            }
                                                            if is_cur {
                                                                svg {
                                                                    class: "dx-sheet-check",
                                                                    width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                                                                    stroke: "currentColor", stroke_width: "2.4", stroke_linecap: "round", stroke_linejoin: "round",
                                                                    "aria-hidden": "true",
                                                                    polyline { points: "20 6 9 17 4 12" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            if desktop_versions.is_empty() {
                                                div { class: "dx-combobox-empty", "No matching versions." }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            span { class: "dx-version-badge", "{version}" }
                        }
                    }

                    nav { class: "dx-navbar-nav", "aria-label": "Primary navigation",
                        if !top_nav.is_empty() {
                            for item in top_nav.iter() {
                                {
                                    let id = item.id;
                                    let is_active = if item.active_ids.is_empty() {
                                        active_id == id
                                    } else {
                                        item.active_ids.contains(&active_id)
                                    };
                                    rsx! {
                                        if let Some(url) = item.href {
                                            a {
                                                key: "top-{id}",
                                                class: "dx-navbar-link",
                                                href: "{url}",
                                                target: "_blank",
                                                rel: "noopener noreferrer",
                                                "{item.label}"
                                            }
                                        } else {
                                            button {
                                                key: "top-{id}",
                                                r#type: "button",
                                                class: if is_active { "dx-navbar-link dx-navbar-link-active" } else { "dx-navbar-link" },
                                                "aria-current": is_active.then_some("page"),
                                                onclick: move |_| on_select.call(id),
                                                "{item.label}"
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            button {
                                r#type: "button",
                                class: if active_id == home_id { "dx-navbar-link dx-navbar-link-active" } else { "dx-navbar-link" },
                                onclick: move |_| on_select.call(home_id),
                                "{labels.nav_showcase}"
                            }
                            button {
                                r#type: "button",
                                class: if active_id != home_id && active_id != first_api_id { "dx-navbar-link dx-navbar-link-active" } else { "dx-navbar-link" },
                                onclick: move |_| on_select.call(first_doc_id),
                                "{labels.nav_docs}"
                            }
                            button {
                                r#type: "button",
                                class: if active_id == first_api_id { "dx-navbar-link dx-navbar-link-active" } else { "dx-navbar-link" },
                                onclick: move |_| on_select.call(first_api_id),
                                "{labels.nav_api}"
                            }
                        }
                    }
                }

                div { class: "dx-navbar-utilities",
                    if let Some(extra) = header_extra {
                        div { class: "kit-header-extra", {extra} }
                    }

                    button {
                        r#type: "button",
                        class: "dx-search-trigger",
                        title: "Search docs (Command K)",
                        onclick: move |_| {
                            version_menu_open.set(false);
                            locale_menu_open.set(false);
                            cmd_open.set(true);
                        },
                        span { class: "dx-search-trigger-left",
                            svg {
                                width: "14",
                                height: "14",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                "aria-hidden": "true",
                                circle { cx: "11", cy: "11", r: "8" }
                                line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
                            }
                            span { "{labels.search_trigger}" }
                        }
                        kbd { class: "dx-kbd", "⌘K" }
                    }

                    if !locales.is_empty() {
                        div { class: "dx-version-wrap kit-locale-wrap",
                            button {
                                r#type: "button",
                                class: "kit-locale-trigger",
                                "data-testid": "desktop-locale-trigger",
                                "aria-haspopup": "listbox",
                                "aria-expanded": if is_loc_open { "true" } else { "false" },
                                title: "Switch language",
                                onclick: move |_| {
                                    version_menu_open.set(false);
                                    let next = !*locale_menu_open.read();
                                    if next {
                                        locale_query.set(String::new());
                                        locale_focused_idx.set(None);
                                    }
                                    locale_menu_open.set(next);
                                },
                                svg {
                                    width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                                    stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                    "aria-hidden": "true",
                                    circle { cx: "12", cy: "12", r: "9" }
                                    line { x1: "3", y1: "12", x2: "21", y2: "12" }
                                    path { d: "M12 3a14 14 0 0 1 0 18a14 14 0 0 1 0-18" }
                                }
                                span { "{cur_locale_label}" }
                            }
                            if is_loc_open {
                                div { class: "dx-version-menu kit-locale-menu dx-combobox-menu",
                                    div { class: "dx-combobox-search-wrap",
                                        svg {
                                            class: "dx-combobox-search-icon",
                                            width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                                            stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                            "aria-hidden": "true",
                                            circle { cx: "11", cy: "11", r: "8" }
                                            line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
                                        }
                                        input {
                                            class: "dx-combobox-input dx-locale-combobox-input",
                                            r#type: "search",
                                            role: "combobox",
                                            "aria-expanded": "true",
                                            "aria-controls": "dx-locale-listbox",
                                            "aria-label": "Search languages",
                                            placeholder: "Search languages...",
                                            autofocus: true,
                                            value: "{locale_query}",
                                            oninput: move |evt| {
                                                let val = evt.value();
                                                let has_q = !val.trim().is_empty();
                                                locale_query.set(val);
                                                locale_focused_idx.set(if has_q { Some(0) } else { None });
                                            },
                                            onkeydown: move |evt| {
                                                match evt.key() {
                                                    Key::Named(NamedKey::ArrowDown) => {
                                                        evt.prevent_default();
                                                        if desktop_loc_count > 0 {
                                                            let next = match active_loc_focus {
                                                                Some(i) => (i + 1) % desktop_loc_count,
                                                                None => 0,
                                                            };
                                                            locale_focused_idx.set(Some(next));
                                                        }
                                                    }
                                                    Key::Named(NamedKey::ArrowUp) => {
                                                        evt.prevent_default();
                                                        if desktop_loc_count > 0 {
                                                            let prev = match active_loc_focus {
                                                                Some(0) | None => desktop_loc_count - 1,
                                                                Some(i) => i - 1,
                                                            };
                                                            locale_focused_idx.set(Some(prev));
                                                        }
                                                    }
                                                    Key::Named(NamedKey::Enter) => {
                                                        if let Some(code) = active_desktop_loc_code {
                                                            evt.prevent_default();
                                                            if let Some(cb) = on_locale_change {
                                                                cb.call(code);
                                                            }
                                                            locale_focused_idx.set(None);
                                                            locale_menu_open.set(false);
                                                        }
                                                    }
                                                    _ => {}
                                                }
                                            },
                                        }
                                    }
                                    div {
                                        id: "dx-locale-listbox",
                                        class: "dx-combobox-list",
                                        role: "listbox",
                                        "aria-label": "Languages",
                                        onmouseleave: move |_| locale_focused_idx.set(None),
                                        for (idx, loc) in desktop_locales.iter().enumerate() {
                                            {
                                                let code = loc.code;
                                                let is_cur = cur_locale.is_some_and(|c| c.code == code);
                                                let is_foc = active_loc_focus == Some(idx);
                                                let opt_cls = match (is_cur, is_foc) {
                                                    (true, true) => "dx-version-option dx-version-option-selected dx-version-option-focused",
                                                    (true, false) => "dx-version-option dx-version-option-selected",
                                                    (false, true) => "dx-version-option dx-version-option-focused",
                                                    (false, false) => "dx-version-option",
                                                };
                                                rsx! {
                                                    button {
                                                        key: "{code}",
                                                        r#type: "button",
                                                        role: "option",
                                                        "aria-selected": if is_cur { "true" } else { "false" },
                                                        class: "{opt_cls}",
                                                        onmouseenter: move |_| locale_focused_idx.set(Some(idx)),
                                                        onclick: move |_| {
                                                            if let Some(cb) = on_locale_change {
                                                                cb.call(code);
                                                            }
                                                            locale_focused_idx.set(None);
                                                            locale_menu_open.set(false);
                                                        },
                                                        span { class: "dx-combobox-opt-main",
                                                            span { "{loc.native_label}" }
                                                            span { class: "kit-menu-tag", "{loc.label}" }
                                                        }
                                                        if is_cur {
                                                            svg {
                                                                class: "dx-sheet-check",
                                                                width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                                                                stroke: "currentColor", stroke_width: "2.4", stroke_linecap: "round", stroke_linejoin: "round",
                                                                "aria-hidden": "true",
                                                                polyline { points: "20 6 9 17 4 12" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if desktop_locales.is_empty() {
                                            div { class: "dx-combobox-empty", "No matching languages." }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "dx-accent-group", role: "group", "aria-label": "Accent color",
                        for opt in AccentTheme::ALL {
                            {
                                let is_sel = cur_accent == opt;
                                let dot_cls = match opt {
                                    AccentTheme::Neutral => "dx-accent-dot dx-accent-dot-neutral",
                                    AccentTheme::Ocean => "dx-accent-dot dx-accent-dot-ocean",
                                    AccentTheme::Emerald => "dx-accent-dot dx-accent-dot-emerald",
                                    AccentTheme::Rose => "dx-accent-dot dx-accent-dot-rose",
                                };
                                let full_cls = if is_sel {
                                    format!("{dot_cls} dx-accent-dot-active")
                                } else {
                                    dot_cls.to_string()
                                };
                                rsx! {
                                    button {
                                        key: "{opt.as_str()}",
                                        r#type: "button",
                                        class: "{full_cls}",
                                        title: "{opt.label()} accent",
                                        "aria-label": "{opt.label()} accent",
                                        "aria-pressed": if is_sel { "true" } else { "false" },
                                        onclick: move |_| accent.set(opt),
                                    }
                                }
                            }
                        }
                    }

                    a {
                        class: "dx-icon-btn",
                        href: "{github_url}",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        title: "GitHub repository",
                        "aria-label": "GitHub repository",
                        svg {
                            width: "16",
                            height: "16",
                            view_box: "0 0 24 24",
                            fill: "currentColor",
                            "aria-hidden": "true",
                            path { d: "M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0112 6.844c.85.004 1.705.115 2.504.337 1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.019 10.019 0 0022 12.017C22 6.484 17.522 2 12 2z" }
                        }
                    }

                    button {
                        r#type: "button",
                        class: "dx-dark-mode-toggle",
                        "data-testid": "toggle-theme",
                        "aria-pressed": if is_light { "true" } else { "false" },
                        "aria-label": if is_light { "Switch to dark theme" } else { "Switch to light theme" },
                        title: if is_light { "Switch to dark theme" } else { "Switch to light theme" },
                        onclick: move |_| {
                            let next = theme.read().toggle();
                            crate::browser::begin_theme_switch(next);
                            theme.set(next);
                            spawn(async move {
                                #[cfg(target_arch = "wasm32")]
                                gloo_timers::future::TimeoutFuture::new(32).await;
                                crate::browser::end_theme_switch();
                            });
                        },
                        if is_light {
                            svg {
                                width: "16",
                                height: "16",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                "aria-hidden": "true",
                                path { d: "M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" }
                            }
                        } else {
                            svg {
                                width: "16",
                                height: "16",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                "aria-hidden": "true",
                                circle { cx: "12", cy: "12", r: "4" }
                                line { x1: "12", y1: "2", x2: "12", y2: "4" }
                                line { x1: "12", y1: "20", x2: "12", y2: "22" }
                                line { x1: "4.93", y1: "4.93", x2: "6.34", y2: "6.34" }
                                line { x1: "17.66", y1: "17.66", x2: "19.07", y2: "19.07" }
                                line { x1: "2", y1: "12", x2: "4", y2: "12" }
                                line { x1: "20", y1: "12", x2: "22", y2: "12" }
                                line { x1: "6.34", y1: "17.66", x2: "4.93", y2: "19.07" }
                                line { x1: "19.07", y1: "4.93", x2: "17.66", y2: "17.66" }
                            }
                        }
                    }
                }
            }
        }
    }
}
