//! 3-column `dioxus-ui` documentation shell powered by conflict-free layered
//! `kit-bridge.css` (`@layer dx-kit.*` + `@scope` demo isolation) with:
//! - Optional `ShellMode::Landing` full-width marketing layout sharing the exact navbar
//! - Custom branding (`logo`, `favicon_href`, dynamic `page_title`, `meta_description`)
//! - Custom top-bar navigation (`TopNavItem`), dismissible top `Announcement` bar,
//!   compact per-page topic jump bar with scroll-spy, right-rail `RailPromo` sponsor/marketing card,
//!   `rail_extra`, and `footer` slots
//! - Searchable Version & Language comboboxes (`↑`/`↓`/`Enter`/`Esc`) on desktop & mobile
//! - `⌘K` Command Palette (global `window` listener + `↑`/`↓`/`Enter` keyboard nav,
//!   auto-adapting into a native bottom sheet on mobile), 4 live accent dots, and
//!   58px collapsible icon-rail sidebar
//! - Optional built-in loading overlay (`loading`, `loading_label`)
//! - Modular reactive subcomponents so sidebar/palette/rail interactions never re-render the shell
//! - Strictly zero `document::eval`.

mod announcement;
mod layout;
mod mobile_sheet;
mod navbar;
mod palette;
mod right_rail;
mod sidebar;
mod types;

use dioxus::prelude::*;

use crate::browser;
pub use crate::icons::{NavIcon, render_nav_icon};
use crate::loader::DocsLoadingOverlay;
use crate::theme::{AccentTheme, ColorTheme};

use self::announcement::AnnouncementBar;
use self::layout::DocsLayout;
use self::mobile_sheet::{MobileBottomNav, MobileSheetOverlay};
use self::navbar::ShellNavbar;
use self::palette::CommandPalette;
use self::types::{MobileSheet, SettingsView};

pub use self::types::{
    Announcement, LocaleOption, NavEntry, PackageSection, RailPromo, ShellLabels, ShellMode,
    SnapshotStat, TocEntry, TopNavItem, VersionOption,
};

const KIT_BRIDGE_CSS: Asset = asset!("/assets/kit-bridge.css");
const KIT_EXTENSIONS_CSS: Asset = asset!("/assets/kit-extensions.css");
const KIT_LOADER_CSS: Asset = asset!("/assets/kit-loader.css");

#[cfg(feature = "dioxus-ui-theme")]
fn optional_theme_stylesheet() -> Element {
    const DX_THEME_CSS: Asset = asset!("/assets/dx-components-theme.css");
    rsx! { document::Stylesheet { href: DX_THEME_CSS } }
}

#[cfg(not(feature = "dioxus-ui-theme"))]
fn optional_theme_stylesheet() -> Element {
    rsx! {}
}

#[cfg(feature = "tailwind")]
fn optional_tailwind_stylesheet() -> Element {
    const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");
    rsx! { document::Stylesheet { href: TAILWIND_CSS } }
}

#[cfg(not(feature = "tailwind"))]
fn optional_tailwind_stylesheet() -> Element {
    rsx! {}
}

#[cfg(feature = "legacy-css")]
fn optional_legacy_stylesheets() -> Element {
    const MAIN_CSS: Asset = asset!("/assets/main.css");
    const LINEAR_SHELL_CSS: Asset = asset!("/assets/linear-shell.css");
    const HERO_CSS: Asset = asset!("/assets/hero.css");
    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        document::Stylesheet { href: LINEAR_SHELL_CSS }
        document::Stylesheet { href: HERO_CSS }
    }
}

#[cfg(not(feature = "legacy-css"))]
fn optional_legacy_stylesheets() -> Element {
    rsx! {}
}

/// Reusable 3-column documentation & landing shell matching `iamahsanmalik.github.io/dioxus-ui/`.
#[component]
pub fn DocsShell(
    /// Brand title shown in the top-left navbar.
    brand_name: &'static str,
    /// Version pill shown next to the brand (e.g. `"v0.8"`).
    version: &'static str,
    /// GitHub repository URL.
    github_url: &'static str,
    /// Quick install command displayed in the right rail.
    quick_install: &'static str,
    /// Ordered sidebar group headings.
    nav_groups: &'static [&'static str],
    /// Sidebar navigation entries.
    nav_items: &'static [NavEntry],
    /// Currently active navigation entry `id`.
    active_id: &'static str,
    /// Callback invoked when the user selects a page from sidebar, navbar, or `⌘K`.
    on_select: EventHandler<&'static str>,
    /// Current page's `ON THIS PAGE` anchor links.
    toc_items: &'static [TocEntry],
    /// Key/value rows shown in the right-rail `LIBRARY SNAPSHOT` card.
    snapshot_stats: &'static [SnapshotStat],
    /// Layout mode: standard 3-column `Docs` (default) or full-width `Landing` canvas.
    #[props(default)]
    layout_mode: ShellMode,
    /// Dynamic browser `<title>` synced on every page switch.
    #[props(default)]
    page_title: Option<&'static str>,
    /// Optional `<meta name="description">` tag for SEO.
    #[props(default)]
    meta_description: Option<&'static str>,
    /// Optional favicon URL (e.g. `"/favicon.svg"` or `asset!("/assets/favicon.svg")`).
    #[props(default)]
    favicon_href: Option<&'static str>,
    /// Optional custom brand logo element (inline SVG or `<img>`); falls back to default mark.
    #[props(default)]
    logo: Option<Element>,
    /// Optional custom top-bar navigation tabs; when empty, defaults to Showcase / Docs / API.
    #[props(default)]
    top_nav: &'static [TopNavItem],
    /// Optional dismissible announcement banner rendered above the navbar.
    #[props(default)]
    announcement: Option<Announcement>,
    /// Optional extra controls rendered in the top-right navbar before the search trigger.
    #[props(default)]
    header_extra: Option<Element>,
    /// Optional list of selectable versions; turns the version chip into a searchable combobox.
    #[props(default)]
    versions: &'static [VersionOption],
    /// Currently selected version `id` (defaults to `version`).
    #[props(default)]
    active_version: Option<&'static str>,
    /// Callback invoked when the user picks a version from the combobox.
    #[props(default)]
    on_version_change: Option<EventHandler<&'static str>>,
    /// Optional list of selectable languages / locales (supports LTR & RTL).
    #[props(default)]
    locales: &'static [LocaleOption],
    /// Currently selected locale `code` (e.g. `"en"`, `"ur"`).
    #[props(default)]
    active_locale: Option<&'static str>,
    /// Callback invoked when the user picks a locale from the combobox.
    #[props(default)]
    on_locale_change: Option<EventHandler<&'static str>>,
    /// Optional localized UI labels for shell chrome (defaults to English).
    #[props(default)]
    labels: Option<ShellLabels>,
    /// Optional one-click AI Skill install command rendered in the right rail.
    #[props(default)]
    ai_skill_cmd: Option<&'static str>,
    /// Optional `llms.txt` URL rendered in the right rail alongside the AI Skill box.
    #[props(default)]
    llms_txt_url: Option<&'static str>,
    /// Optional right-rail sponsor / promo / marketing card.
    #[props(default)]
    rail_promo: Option<RailPromo>,
    /// Optional custom widget slot rendered at the bottom of the right rail.
    #[props(default)]
    rail_extra: Option<Element>,
    /// Optional per-entry sidebar & command-palette icon overrides `(entry_id, NavIcon)`.
    #[props(default)]
    nav_icons: &'static [(&'static str, NavIcon)],
    /// Optional per-group sidebar heading icon overrides `(group_name, NavIcon)`.
    #[props(default)]
    nav_group_icons: &'static [(&'static str, NavIcon)],
    /// Optional multi-package section tabs rendered at the top of the sidebar (e.g. UI, Charts, Data Grid).
    #[props(default)]
    packages: &'static [PackageSection],
    /// Currently active package section `id` when `packages` is non-empty.
    #[props(default)]
    active_package: Option<&'static str>,
    /// Callback invoked when the user switches package sections in the sidebar.
    #[props(default)]
    on_package_change: Option<EventHandler<&'static str>>,
    /// When `true`, renders a themed loading overlay over the main content area.
    #[props(default)]
    loading: bool,
    /// Optional status label displayed inside the loading overlay when `loading` is `true`.
    #[props(default)]
    loading_label: Option<&'static str>,
    /// Optional footer element rendered below the main content in both Landing and Docs modes.
    #[props(default)]
    footer: Option<Element>,
    /// Main documentation or landing page content.
    children: Element,
) -> Element {
    let mut theme = use_signal(|| ColorTheme::Dark);
    let mut accent = use_signal(|| AccentTheme::Ocean);
    let mut hydrated = use_signal(|| false);
    let mut cmd_open = use_signal(|| false);
    let compact_sidebar = use_signal(|| false);
    let mut mobile_sheet = use_signal(|| MobileSheet::None);
    let mut settings_view = use_signal(|| SettingsView::Main);
    let mut version_menu_open = use_signal(|| false);
    let mut locale_menu_open = use_signal(|| false);
    let mut active_toc_id = use_signal(|| toc_items.first().map(|t| t.id));
    let mut current_toc = use_signal(|| toc_items);
    let mut scroll_spy = use_signal(|| None::<browser::ScrollSpyGuard>);
    let mut last_active_id = use_signal(|| active_id);

    // Register global window listener for Cmd+K / Ctrl+K and Escape.
    let _global_keys = use_hook(move || {
        browser::register_global_shortcuts(move |action| match action {
            browser::GlobalShortcut::TogglePalette => {
                let next = !*cmd_open.peek();
                if next {
                    mobile_sheet.set(MobileSheet::None);
                    settings_view.set(SettingsView::Main);
                    version_menu_open.set(false);
                    locale_menu_open.set(false);
                }
                cmd_open.set(next);
            }
            browser::GlobalShortcut::Escape => {
                if *cmd_open.peek() {
                    cmd_open.set(false);
                }
                if *mobile_sheet.peek() != MobileSheet::None {
                    mobile_sheet.set(MobileSheet::None);
                    settings_view.set(SettingsView::Main);
                }
                if *version_menu_open.peek() {
                    version_menu_open.set(false);
                }
                if *locale_menu_open.peek() {
                    locale_menu_open.set(false);
                }
            }
        })
    });

    // Attach scroll-spy for the active page's headings.
    use_effect(move || {
        let entries = *current_toc.read();
        let ids: Vec<&'static str> = entries.iter().map(|t| t.id).collect();
        scroll_spy.set(browser::register_scroll_spy(ids, move |id| {
            if *active_toc_id.peek() != Some(id) {
                active_toc_id.set(Some(id));
            }
        }));
    });

    // Hydrate persisted theme & accent after mount so SSR/initial paint never mismatches,
    // and dismiss #dx-boot-splash only once all same-origin stylesheets finish loading (zero FOUC).
    use_effect(move || {
        if !*hydrated.peek() {
            theme.set(browser::load_theme());
            accent.set(browser::load_accent());
            hydrated.set(true);
            spawn(async move {
                #[cfg(target_arch = "wasm32")]
                {
                    for _ in 0..75 {
                        if browser::all_same_origin_stylesheets_loaded() {
                            break;
                        }
                        gloo_timers::future::TimeoutFuture::new(20).await;
                    }
                }
                browser::set_kit_ready();
            });
        }
    });

    // Persist theme & accent and sync root `<html data-theme>` once hydrated.
    use_effect(move || {
        let cur = *theme.read();
        if *hydrated.read() {
            browser::save_theme(cur);
        }
    });
    use_effect(move || {
        let cur = *accent.read();
        if *hydrated.read() {
            browser::save_accent(cur);
        }
    });

    // Scroll back to top and reset active topic / scroll-spy on page change.
    use_effect(use_reactive!(|(active_id, toc_items)| {
        if *last_active_id.peek() != active_id {
            last_active_id.set(active_id);
            active_toc_id.set(toc_items.first().map(|t| t.id));
            current_toc.set(toc_items);
            browser::scroll_to_top();
        }
    }));

    let l = labels.unwrap_or_default();
    let cur_theme = *theme.read();
    let cur_accent = *accent.read();
    let is_light = cur_theme == ColorTheme::Light;

    let cur_ver_id = active_version.unwrap_or(version);
    let cur_ver_opt = versions.iter().find(|v| v.id == cur_ver_id).copied();
    let cur_ver_label = cur_ver_opt.map(|v| v.label).unwrap_or(cur_ver_id);

    let cur_locale = active_locale
        .and_then(|code| locales.iter().find(|loc| loc.code == code).copied())
        .or_else(|| locales.first().copied());
    let cur_locale_label = cur_locale.map(|loc| loc.label).unwrap_or("EN");
    let cur_locale_native = cur_locale.map(|loc| loc.native_label).unwrap_or("English");
    let is_rtl = cur_locale.map(|loc| loc.rtl).unwrap_or(false);
    let html_lang = cur_locale.map(|loc| loc.code).unwrap_or("en");

    let home_id = top_nav
        .first()
        .map(|t| t.id)
        .or_else(|| nav_items.first().map(|n| n.id))
        .unwrap_or("overview");
    let first_api_id = nav_items
        .iter()
        .find(|n| n.group.to_lowercase().contains("api") || n.id.to_lowercase().contains("api"))
        .map(|n| n.id)
        .unwrap_or(home_id);
    let first_doc_id = nav_items.get(1).map(|n| n.id).unwrap_or(home_id);

    let active_idx = nav_items.iter().position(|n| n.id == active_id);
    let prev_entry = active_idx.and_then(|i| {
        if i > 0 {
            nav_items.get(i - 1).copied()
        } else {
            None
        }
    });
    let next_entry = active_idx.and_then(|i| nav_items.get(i + 1).copied());

    rsx! {
        if let Some(title) = page_title {
            document::Title { "{title}" }
        }
        if let Some(desc) = meta_description {
            document::Meta { name: "description", content: "{desc}" }
        }
        if let Some(fav) = favicon_href {
            document::Link { rel: "icon", href: "{fav}" }
        }
        {optional_theme_stylesheet()}
        {optional_tailwind_stylesheet()}
        {optional_legacy_stylesheets()}
        document::Stylesheet { href: KIT_BRIDGE_CSS }
        document::Stylesheet { href: KIT_EXTENSIONS_CSS }
        document::Stylesheet { href: KIT_LOADER_CSS }

        div {
            class: if is_light { "dx-app-shell light" } else { "dx-app-shell dark" },
            "data-theme": cur_theme.as_str(),
            "data-accent": cur_accent.as_str(),
            "data-layout": if layout_mode == ShellMode::Landing { "landing" } else { "docs" },
            dir: if is_rtl { "rtl" } else { "ltr" },
            lang: "{html_lang}",

            a { class: "kit-skip-link", href: "#dx-main-content", "Skip to content" }

            if let Some(ann) = announcement {
                AnnouncementBar { announcement: ann, on_select }
            }

            ShellNavbar {
                brand_name,
                version,
                github_url,
                active_id,
                home_id,
                first_doc_id,
                first_api_id,
                on_select,
                logo,
                top_nav,
                header_extra,
                versions,
                cur_ver_id,
                cur_ver_label,
                on_version_change,
                locales,
                cur_locale,
                cur_locale_label,
                on_locale_change,
                labels: l,
                theme,
                accent,
                cmd_open,
                mobile_sheet,
                version_menu_open,
                locale_menu_open,
            }

            CommandPalette {
                cmd_open,
                nav_items,
                nav_icons,
                on_select,
                labels: l,
            }

            MobileSheetOverlay {
                mobile_sheet,
                settings_view,
                theme,
                accent,
                compact_sidebar,
                packages,
                active_package,
                on_package_change,
                nav_groups,
                nav_items,
                active_id,
                on_select,
                nav_icons,
                nav_group_icons,
                versions,
                cur_ver_id,
                cur_ver_opt,
                cur_ver_label,
                on_version_change,
                locales,
                cur_locale,
                cur_locale_label,
                cur_locale_native,
                on_locale_change,
                ai_skill_cmd,
                llms_txt_url,
                rail_promo,
                labels: l,
            }

            if layout_mode == ShellMode::Landing {
                main {
                    id: "dx-main-content",
                    class: "kit-landing-main",
                    "aria-busy": if loading { "true" } else { "false" },
                    if loading {
                        DocsLoadingOverlay { label: loading_label }
                    }
                    div { class: "kit-landing-inner",
                        {children}
                    }
                    if let Some(f) = footer {
                        {f}
                    }
                }
            } else {
                DocsLayout {
                    packages,
                    active_package,
                    on_package_change,
                    nav_groups,
                    nav_items,
                    active_id,
                    on_select,
                    toc_items,
                    active_toc_id,
                    quick_install,
                    snapshot_stats,
                    ai_skill_cmd,
                    llms_txt_url,
                    rail_promo,
                    rail_extra,
                    nav_icons,
                    nav_group_icons,
                    prev_entry,
                    next_entry,
                    labels: l,
                    compact_sidebar,
                    mobile_sheet,
                    loading,
                    loading_label,
                    footer,
                    children,
                }
            }

            MobileBottomNav {
                active_id,
                home_id,
                on_select,
                mobile_sheet,
                settings_view,
                cmd_open,
                labels: l,
            }
        }
    }
}
