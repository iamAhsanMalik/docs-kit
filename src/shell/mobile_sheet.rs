//! Mobile bottom sheet (Browse, Appearance, Versions, Locales) and bottom navigation bar.

use dioxus::prelude::*;

use crate::browser;
use crate::icons::NavIcon;
use crate::theme::{AccentTheme, ColorTheme};

use super::sidebar::SidebarNav;
use super::types::{
    LocaleOption, MobileSheet, NavEntry, PackageSection, RailPromo, SettingsView, ShellLabels,
    VersionOption,
};

#[component]
pub(super) fn MobileSheetOverlay(
    mut mobile_sheet: Signal<MobileSheet>,
    mut settings_view: Signal<SettingsView>,
    mut theme: Signal<ColorTheme>,
    mut accent: Signal<AccentTheme>,
    compact_sidebar: Signal<bool>,
    packages: &'static [PackageSection],
    active_package: Option<&'static str>,
    on_package_change: Option<EventHandler<&'static str>>,
    nav_groups: &'static [&'static str],
    nav_items: &'static [NavEntry],
    active_id: &'static str,
    on_select: EventHandler<&'static str>,
    nav_icons: &'static [(&'static str, NavIcon)],
    nav_group_icons: &'static [(&'static str, NavIcon)],
    versions: &'static [VersionOption],
    cur_ver_id: &'static str,
    cur_ver_opt: Option<VersionOption>,
    cur_ver_label: &'static str,
    on_version_change: Option<EventHandler<&'static str>>,
    locales: &'static [LocaleOption],
    cur_locale: Option<LocaleOption>,
    cur_locale_label: &'static str,
    cur_locale_native: &'static str,
    on_locale_change: Option<EventHandler<&'static str>>,
    ai_skill_cmd: Option<&'static str>,
    llms_txt_url: Option<&'static str>,
    rail_promo: Option<RailPromo>,
    labels: ShellLabels,
) -> Element {
    let mut settings_filter = use_signal(String::new);
    let mut copied_skill = use_signal(|| false);

    let cur_sheet = *mobile_sheet.read();
    if cur_sheet == MobileSheet::None {
        return rsx! {};
    }

    let cur_settings_view = *settings_view.read();
    let is_light = *theme.read() == ColorTheme::Light;
    let cur_accent = *accent.read();
    let skill_copied = *copied_skill.read();
    let sq = settings_filter.read().trim().to_lowercase();

    let filtered_versions: Vec<VersionOption> = versions
        .iter()
        .copied()
        .filter(|v| {
            sq.is_empty()
                || v.label.to_lowercase().contains(&sq)
                || v.id.to_lowercase().contains(&sq)
                || v.badge.is_some_and(|b| b.to_lowercase().contains(&sq))
        })
        .collect();
    let first_mobile_ver_id = filtered_versions.first().map(|v| v.id);

    let filtered_locales: Vec<LocaleOption> = locales
        .iter()
        .copied()
        .filter(|loc| {
            sq.is_empty()
                || loc.native_label.to_lowercase().contains(&sq)
                || loc.label.to_lowercase().contains(&sq)
                || loc.code.to_lowercase().contains(&sq)
        })
        .collect();
    let first_mobile_loc_code = filtered_locales.first().map(|loc| loc.code);

    let sheet_title = if cur_sheet == MobileSheet::Browse {
        labels.mobile_browse
    } else {
        match cur_settings_view {
            SettingsView::Main => "Appearance & Settings",
            SettingsView::Versions => "Select Version",
            SettingsView::Locales => "Select Language",
        }
    };

    rsx! {
        div {
            class: "dx-sheet-backdrop",
            onclick: move |_| {
                mobile_sheet.set(MobileSheet::None);
                settings_view.set(SettingsView::Main);
            },
            div {
                class: "dx-bottom-sheet",
                role: "dialog",
                "aria-modal": "true",
                "aria-label": "{sheet_title}",
                onclick: move |evt| evt.stop_propagation(),
                div { class: "dx-sheet-handle", "aria-hidden": "true" }
                div { class: "dx-sheet-header",
                    div { class: "dx-sheet-header-left",
                        if cur_sheet == MobileSheet::Theme && cur_settings_view != SettingsView::Main {
                            button {
                                r#type: "button",
                                class: "dx-sheet-back-btn",
                                "aria-label": "Back to settings",
                                onclick: move |_| {
                                    settings_filter.set(String::new());
                                    settings_view.set(SettingsView::Main);
                                },
                                svg {
                                    width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                                    stroke: "currentColor", stroke_width: "2.2", stroke_linecap: "round", stroke_linejoin: "round",
                                    "aria-hidden": "true",
                                    polyline { points: "15 18 9 12 15 6" }
                                }
                                span { "Back" }
                            }
                        }
                        span { class: "dx-sheet-title", "{sheet_title}" }
                    }
                    button {
                        r#type: "button",
                        class: "dx-sheet-done",
                        onclick: move |_| {
                            mobile_sheet.set(MobileSheet::None);
                            settings_view.set(SettingsView::Main);
                        },
                        "Done"
                    }
                }
                div { class: "dx-sheet-body",
                    if cur_sheet == MobileSheet::Browse {
                        SidebarNav {
                            packages,
                            active_package,
                            on_package_change,
                            nav_groups,
                            nav_items,
                            active_id,
                            on_select,
                            nav_icons,
                            nav_group_icons,
                            labels,
                            compact_sidebar,
                            mobile_sheet,
                            close_mobile: true,
                        }
                    } else if cur_settings_view == SettingsView::Versions {
                        div { class: "dx-sheet-subview",
                            div { class: "dx-sidebar-filter-wrap",
                                svg {
                                    class: "dx-sidebar-filter-icon",
                                    width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                                    stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                    "aria-hidden": "true",
                                    circle { cx: "11", cy: "11", r: "8" }
                                    line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
                                }
                                input {
                                    class: "dx-sidebar-filter",
                                    r#type: "search",
                                    role: "combobox",
                                    "aria-expanded": "true",
                                    "aria-controls": "dx-mobile-version-listbox",
                                    placeholder: "Search versions...",
                                    "aria-label": "Search versions",
                                    value: "{settings_filter}",
                                    oninput: move |evt| settings_filter.set(evt.value()),
                                    onkeydown: move |evt| {
                                        if evt.key() == Key::Named(NamedKey::Enter)
                                            && let Some(vid) = first_mobile_ver_id
                                        {
                                            evt.prevent_default();
                                            if let Some(cb) = on_version_change {
                                                cb.call(vid);
                                            }
                                            settings_filter.set(String::new());
                                            settings_view.set(SettingsView::Main);
                                        }
                                    },
                                }
                                if !sq.is_empty() {
                                    button {
                                        r#type: "button",
                                        class: "dx-sidebar-filter-clear",
                                        title: "Clear search",
                                        "aria-label": "Clear search",
                                        onclick: move |_| settings_filter.set(String::new()),
                                        svg {
                                            width: "12", height: "12", view_box: "0 0 24 24", fill: "none",
                                            stroke: "currentColor", stroke_width: "2.2", stroke_linecap: "round", stroke_linejoin: "round",
                                            "aria-hidden": "true",
                                            line { x1: "18", y1: "6", x2: "6", y2: "18" }
                                            line { x1: "6", y1: "6", x2: "18", y2: "18" }
                                        }
                                    }
                                }
                            }
                            div {
                                id: "dx-mobile-version-listbox",
                                class: "dx-sheet-list",
                                role: "listbox",
                                "aria-label": "Documentation versions",
                                for ver in filtered_versions.iter() {
                                    {
                                        let vid = ver.id;
                                        let is_sel = vid == cur_ver_id;
                                        rsx! {
                                            button {
                                                key: "sheet-ver-{vid}",
                                                r#type: "button",
                                                role: "option",
                                                class: if is_sel { "dx-sheet-list-row dx-sheet-list-row--active" } else { "dx-sheet-list-row" },
                                                "aria-selected": if is_sel { "true" } else { "false" },
                                                onclick: move |_| {
                                                    if let Some(cb) = on_version_change {
                                                        cb.call(vid);
                                                    }
                                                    settings_filter.set(String::new());
                                                    settings_view.set(SettingsView::Main);
                                                },
                                                span { class: "dx-sheet-list-main",
                                                    span { class: "dx-sheet-list-title", "{ver.label}" }
                                                    if let Some(tag) = ver.badge {
                                                        span { class: "kit-menu-tag", "{tag}" }
                                                    }
                                                }
                                                if is_sel {
                                                    svg {
                                                        class: "dx-sheet-check",
                                                        width: "15", height: "15", view_box: "0 0 24 24", fill: "none",
                                                        stroke: "currentColor", stroke_width: "2.4", stroke_linecap: "round", stroke_linejoin: "round",
                                                        "aria-hidden": "true",
                                                        polyline { points: "20 6 9 17 4 12" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if filtered_versions.is_empty() {
                                    div { class: "kit-cmd-empty", "No matching versions." }
                                }
                            }
                        }
                    } else if cur_settings_view == SettingsView::Locales {
                        div { class: "dx-sheet-subview",
                            div { class: "dx-sidebar-filter-wrap",
                                svg {
                                    class: "dx-sidebar-filter-icon",
                                    width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                                    stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                    "aria-hidden": "true",
                                    circle { cx: "11", cy: "11", r: "8" }
                                    line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
                                }
                                input {
                                    class: "dx-sidebar-filter",
                                    r#type: "search",
                                    role: "combobox",
                                    "aria-expanded": "true",
                                    "aria-controls": "dx-mobile-locale-listbox",
                                    placeholder: "Search languages...",
                                    "aria-label": "Search languages",
                                    value: "{settings_filter}",
                                    oninput: move |evt| settings_filter.set(evt.value()),
                                    onkeydown: move |evt| {
                                        if evt.key() == Key::Named(NamedKey::Enter)
                                            && let Some(code) = first_mobile_loc_code
                                        {
                                            evt.prevent_default();
                                            if let Some(cb) = on_locale_change {
                                                cb.call(code);
                                            }
                                            settings_filter.set(String::new());
                                            settings_view.set(SettingsView::Main);
                                        }
                                    },
                                }
                                if !sq.is_empty() {
                                    button {
                                        r#type: "button",
                                        class: "dx-sidebar-filter-clear",
                                        title: "Clear search",
                                        "aria-label": "Clear search",
                                        onclick: move |_| settings_filter.set(String::new()),
                                        svg {
                                            width: "12", height: "12", view_box: "0 0 24 24", fill: "none",
                                            stroke: "currentColor", stroke_width: "2.2", stroke_linecap: "round", stroke_linejoin: "round",
                                            "aria-hidden": "true",
                                            line { x1: "18", y1: "6", x2: "6", y2: "18" }
                                            line { x1: "6", y1: "6", x2: "18", y2: "18" }
                                        }
                                    }
                                }
                            }
                            div {
                                id: "dx-mobile-locale-listbox",
                                class: "dx-sheet-list",
                                role: "listbox",
                                "aria-label": "Languages",
                                for loc in filtered_locales.iter() {
                                    {
                                        let code = loc.code;
                                        let is_sel = cur_locale.is_some_and(|c| c.code == code);
                                        rsx! {
                                            button {
                                                key: "sheet-loc-{code}",
                                                r#type: "button",
                                                role: "option",
                                                class: if is_sel { "dx-sheet-list-row dx-sheet-list-row--active" } else { "dx-sheet-list-row" },
                                                "aria-selected": if is_sel { "true" } else { "false" },
                                                onclick: move |_| {
                                                    if let Some(cb) = on_locale_change {
                                                        cb.call(code);
                                                    }
                                                    settings_filter.set(String::new());
                                                    settings_view.set(SettingsView::Main);
                                                },
                                                span { class: "dx-sheet-list-main",
                                                    span { class: "dx-sheet-list-title", "{loc.native_label}" }
                                                    span { class: "dx-sidebar-item-badge", "{loc.label}" }
                                                    if loc.rtl {
                                                        span { class: "kit-menu-tag", "RTL" }
                                                    }
                                                }
                                                if is_sel {
                                                    svg {
                                                        class: "dx-sheet-check",
                                                        width: "15", height: "15", view_box: "0 0 24 24", fill: "none",
                                                        stroke: "currentColor", stroke_width: "2.4", stroke_linecap: "round", stroke_linejoin: "round",
                                                        "aria-hidden": "true",
                                                        polyline { points: "20 6 9 17 4 12" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if filtered_locales.is_empty() {
                                    div { class: "kit-cmd-empty", "No matching languages." }
                                }
                            }
                        }
                    } else {
                        div { class: "dx-sheet-section-label", "Color mode" }
                        div { class: "dx-sheet-option-grid",
                            button {
                                r#type: "button",
                                class: if !is_light { "dx-sheet-option-btn dx-sheet-option-btn-active" } else { "dx-sheet-option-btn" },
                                onclick: move |_| {
                                    crate::browser::begin_theme_switch(ColorTheme::Dark);
                                    theme.set(ColorTheme::Dark);
                                    spawn(async move {
                                        #[cfg(target_arch = "wasm32")]
                                        gloo_timers::future::TimeoutFuture::new(32).await;
                                        crate::browser::end_theme_switch();
                                    });
                                },
                                "Dark"
                            }
                            button {
                                r#type: "button",
                                class: if is_light { "dx-sheet-option-btn dx-sheet-option-btn-active" } else { "dx-sheet-option-btn" },
                                onclick: move |_| {
                                    crate::browser::begin_theme_switch(ColorTheme::Light);
                                    theme.set(ColorTheme::Light);
                                    spawn(async move {
                                        #[cfg(target_arch = "wasm32")]
                                        gloo_timers::future::TimeoutFuture::new(32).await;
                                        crate::browser::end_theme_switch();
                                    });
                                },
                                "Light"
                            }
                        }
                        div { class: "dx-sheet-section-label", "Accent" }
                        div { class: "dx-sheet-option-grid",
                            for opt in AccentTheme::ALL {
                                {
                                    let is_sel = cur_accent == opt;
                                    let dot_cls = match opt {
                                        AccentTheme::Neutral => "dx-accent-dot dx-accent-dot-neutral",
                                        AccentTheme::Ocean => "dx-accent-dot dx-accent-dot-ocean",
                                        AccentTheme::Emerald => "dx-accent-dot dx-accent-dot-emerald",
                                        AccentTheme::Rose => "dx-accent-dot dx-accent-dot-rose",
                                    };
                                    rsx! {
                                        button {
                                            key: "sheet-accent-{opt.as_str()}",
                                            r#type: "button",
                                            class: if is_sel { "dx-sheet-option-btn dx-sheet-option-btn-active" } else { "dx-sheet-option-btn" },
                                            onclick: move |_| accent.set(opt),
                                            span { class: "{dot_cls}", "aria-hidden": "true" }
                                            span { "{opt.label()}" }
                                        }
                                    }
                                }
                            }
                        }
                        if !versions.is_empty() || !locales.is_empty() {
                            div { class: "dx-sheet-section-label", "Documentation" }
                            div { class: "dx-sheet-nav-group",
                                if !versions.is_empty() {
                                    button {
                                        r#type: "button",
                                        class: "dx-sheet-nav-row",
                                        "data-testid": "mobile-version-row",
                                        onclick: move |_| {
                                            settings_filter.set(String::new());
                                            settings_view.set(SettingsView::Versions);
                                        },
                                        span { class: "dx-sheet-nav-label", "Version" }
                                        span { class: "dx-sheet-nav-value",
                                            span { "{cur_ver_label}" }
                                            if let Some(tag) = cur_ver_opt.and_then(|v| v.badge) {
                                                span { class: "kit-menu-tag", "{tag}" }
                                            }
                                            svg {
                                                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                                                stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                                "aria-hidden": "true",
                                                polyline { points: "9 18 15 12 9 6" }
                                            }
                                        }
                                    }
                                }
                                if !locales.is_empty() {
                                    button {
                                        r#type: "button",
                                        class: "dx-sheet-nav-row",
                                        "data-testid": "mobile-locale-row",
                                        onclick: move |_| {
                                            settings_filter.set(String::new());
                                            settings_view.set(SettingsView::Locales);
                                        },
                                        span { class: "dx-sheet-nav-label", "Language" }
                                        span { class: "dx-sheet-nav-value",
                                            span { "{cur_locale_native}" }
                                            span { class: "dx-sidebar-item-badge", "{cur_locale_label}" }
                                            svg {
                                                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                                                stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                                "aria-hidden": "true",
                                                polyline { points: "9 18 15 12 9 6" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if ai_skill_cmd.is_some() || llms_txt_url.is_some() {
                            div { class: "dx-sheet-section-label", "{labels.ai_resources}" }
                            div { class: "dx-sheet-option-grid",
                                if let Some(cmd) = ai_skill_cmd {
                                    button {
                                        r#type: "button",
                                        class: if skill_copied { "dx-sheet-option-btn kit-copy-btn--copied" } else { "dx-sheet-option-btn" },
                                        onclick: move |_| {
                                            browser::copy_text(cmd);
                                            copied_skill.set(true);
                                            spawn(async move {
                                                browser::sleep_ms(1800).await;
                                                copied_skill.set(false);
                                            });
                                        },
                                        if skill_copied { "Skill Copied ✓" } else { "Copy AI Skill" }
                                    }
                                }
                                if let Some(url) = llms_txt_url {
                                    a {
                                        class: "dx-sheet-option-btn",
                                        href: "{url}",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "llms.txt ↗"
                                    }
                                }
                            }
                        }
                        if let Some(promo) = rail_promo {
                            div { class: "dx-sheet-section-label", "{promo.eyebrow}" }
                            a {
                                class: "kit-rail-promo",
                                href: "{promo.href}",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                span { class: "kit-rail-promo-title", "{promo.title}" }
                                span { class: "kit-rail-promo-desc", "{promo.description}" }
                                span { class: "kit-rail-promo-cta", "{promo.cta_label}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(super) fn MobileBottomNav(
    active_id: &'static str,
    home_id: &'static str,
    on_select: EventHandler<&'static str>,
    mut mobile_sheet: Signal<MobileSheet>,
    mut settings_view: Signal<SettingsView>,
    mut cmd_open: Signal<bool>,
    labels: ShellLabels,
) -> Element {
    let cur_sheet = *mobile_sheet.read();
    let is_cmd = *cmd_open.read();

    rsx! {
        nav { class: "dx-mobile-bottom-nav", "aria-label": "Mobile navigation",
            button {
                r#type: "button",
                class: if active_id == home_id && cur_sheet == MobileSheet::None && !is_cmd {
                    "dx-mobile-nav-item dx-mobile-nav-item-active"
                } else {
                    "dx-mobile-nav-item"
                },
                onclick: move |_| {
                    mobile_sheet.set(MobileSheet::None);
                    settings_view.set(SettingsView::Main);
                    cmd_open.set(false);
                    on_select.call(home_id);
                },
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
                    rect { x: "3", y: "3", width: "7", height: "7", rx: "1" }
                    rect { x: "14", y: "3", width: "7", height: "7", rx: "1" }
                    rect { x: "14", y: "14", width: "7", height: "7", rx: "1" }
                    rect { x: "3", y: "14", width: "7", height: "7", rx: "1" }
                }
                span { "{labels.mobile_overview}" }
            }
            button {
                r#type: "button",
                class: if cur_sheet == MobileSheet::Browse {
                    "dx-mobile-nav-item dx-mobile-nav-item-active"
                } else {
                    "dx-mobile-nav-item"
                },
                "aria-expanded": if cur_sheet == MobileSheet::Browse { "true" } else { "false" },
                onclick: move |_| {
                    cmd_open.set(false);
                    settings_view.set(SettingsView::Main);
                    let next = if cur_sheet == MobileSheet::Browse {
                        MobileSheet::None
                    } else {
                        MobileSheet::Browse
                    };
                    mobile_sheet.set(next);
                },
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
                    line { x1: "4", y1: "6", x2: "20", y2: "6" }
                    line { x1: "4", y1: "12", x2: "20", y2: "12" }
                    line { x1: "4", y1: "18", x2: "20", y2: "18" }
                }
                span { "{labels.mobile_browse}" }
            }
            button {
                r#type: "button",
                class: if is_cmd {
                    "dx-mobile-nav-item dx-mobile-nav-item-active"
                } else {
                    "dx-mobile-nav-item"
                },
                "aria-expanded": if is_cmd { "true" } else { "false" },
                onclick: move |_| {
                    mobile_sheet.set(MobileSheet::None);
                    settings_view.set(SettingsView::Main);
                    cmd_open.set(!is_cmd);
                },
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
                    circle { cx: "11", cy: "11", r: "8" }
                    line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
                }
                span { "{labels.mobile_search}" }
            }
            button {
                r#type: "button",
                class: if cur_sheet == MobileSheet::Theme {
                    "dx-mobile-nav-item dx-mobile-nav-item-active"
                } else {
                    "dx-mobile-nav-item"
                },
                "aria-expanded": if cur_sheet == MobileSheet::Theme { "true" } else { "false" },
                onclick: move |_| {
                    cmd_open.set(false);
                    settings_view.set(SettingsView::Main);
                    let next = if cur_sheet == MobileSheet::Theme {
                        MobileSheet::None
                    } else {
                        MobileSheet::Theme
                    };
                    mobile_sheet.set(next);
                },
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
                    line { x1: "21", y1: "4", x2: "14", y2: "4" }
                    line { x1: "10", y1: "4", x2: "3", y2: "4" }
                    line { x1: "21", y1: "12", x2: "12", y2: "12" }
                    line { x1: "8", y1: "12", x2: "3", y2: "12" }
                    line { x1: "21", y1: "20", x2: "16", y2: "20" }
                    line { x1: "12", y1: "20", x2: "3", y2: "20" }
                    line { x1: "14", y1: "2", x2: "14", y2: "6" }
                    line { x1: "8", y1: "10", x2: "8", y2: "14" }
                    line { x1: "16", y1: "18", x2: "16", y2: "22" }
                }
                span { "{labels.mobile_theme}" }
            }
        }
    }
}
