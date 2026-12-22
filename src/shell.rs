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
//! - Strictly zero `document::eval`.

use std::collections::HashSet;

use dioxus::prelude::*;

use crate::browser;
use crate::theme::{AccentTheme, ColorTheme};

const KIT_BRIDGE_CSS: Asset = asset!("/assets/kit-bridge.css");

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

#[derive(Clone, Copy, PartialEq, Eq)]
enum MobileSheet {
    None,
    Browse,
    Theme,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SettingsView {
    Main,
    Versions,
    Locales,
}

/// Layout mode for [`DocsShell`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ShellMode {
    /// Standard 3-column documentation layout (sidebar + content + right rail).
    #[default]
    Docs,
    /// Full-width centered landing/marketing canvas without sidebar or right rail.
    Landing,
}

/// Custom top-bar navigation entry for [`DocsShell`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TopNavItem {
    /// Target page ID passed to `on_select` when `href` is `None`.
    pub id: &'static str,
    /// Visible link label in the top navigation bar.
    pub label: &'static str,
    /// Optional external URL (renders an `<a>` instead of a `<button>`).
    pub href: Option<&'static str>,
    /// Optional list of page IDs that mark this top-bar tab as active.
    /// When empty, active state matches `active_id == id`.
    pub active_ids: &'static [&'static str],
}

/// Tasteful sponsor, newsletter, or marketing promo card rendered in the right sidebar.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct RailPromo {
    /// Small uppercase category label (e.g. `"SPONSOR"` or `"ECOSYSTEM"`).
    pub eyebrow: &'static str,
    /// Card headline.
    pub title: &'static str,
    /// Concise 1–2 line description.
    pub description: &'static str,
    /// CTA label (e.g. `"Explore →"`).
    pub cta_label: &'static str,
    /// Destination URL (opens in a new tab).
    pub href: &'static str,
}

/// Slim dismissible announcement bar rendered above the sticky top navbar.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Announcement {
    /// Optional short pill badge (e.g. `"v0.2"` or `"New"`).
    pub badge: Option<&'static str>,
    /// Main announcement text.
    pub text: &'static str,
    /// Optional link label (e.g. `"See what's new →"`).
    pub link_label: Option<&'static str>,
    /// Optional external URL; if `None`, clicking invokes `on_select` with `page_id`.
    pub href: Option<&'static str>,
    /// Optional internal page ID navigated to when clicked.
    pub page_id: Option<&'static str>,
}

/// Sidebar navigation entry.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct NavEntry {
    /// Unique string identifier passed back to `on_select`.
    pub id: &'static str,
    /// Display label in the sidebar and `⌘K` palette.
    pub label: &'static str,
    /// Group heading this item belongs to.
    pub group: &'static str,
    /// Optional pill badge (e.g. `"15"`, `"3D"`, `"AA"`).
    pub badge: Option<&'static str>,
}

/// Right-rail `ON THIS PAGE` anchor item.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TocEntry {
    /// HTML element `id` without leading `#`.
    pub id: &'static str,
    /// Visible link label.
    pub label: &'static str,
}

/// Right-rail `LIBRARY SNAPSHOT` metric row.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SnapshotStat {
    /// Metric label (e.g. `"ChartKinds"`).
    pub label: &'static str,
    /// Metric value (e.g. `"15"`).
    pub value: &'static str,
}

/// Selectable documentation version entry for the navbar version switcher.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct VersionOption {
    /// Unique version identifier passed to `on_version_change` (e.g. `"v0.2"`).
    pub id: &'static str,
    /// Display label shown in the trigger and dropdown menu.
    pub label: &'static str,
    /// Optional tag pill (e.g. `"Latest"`, `"LTS"`, `"Legacy"`).
    pub badge: Option<&'static str>,
}

/// Selectable language / locale entry for the navbar i18n switcher.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LocaleOption {
    /// BCP-47 language code (e.g. `"en"`, `"ur"`, `"es"`, `"zh"`).
    pub code: &'static str,
    /// Short display code shown on the navbar button (e.g. `"EN"`, `"UR"`).
    pub label: &'static str,
    /// Native language name shown inside the dropdown menu (e.g. `"English"`, `"اردو"`).
    pub native_label: &'static str,
    /// Whether this locale uses right-to-left (`dir="rtl"`) layout.
    pub rtl: bool,
}

/// Localizable chrome strings for [`DocsShell`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ShellLabels {
    /// Topbar first nav item (default `"Showcase"`).
    pub nav_showcase: &'static str,
    /// Topbar second nav item (default `"Docs"`).
    pub nav_docs: &'static str,
    /// Topbar third nav item (default `"API"`).
    pub nav_api: &'static str,
    /// Search trigger button text (default `"Search docs..."`).
    pub search_trigger: &'static str,
    /// Sidebar filter placeholder (default `"Filter..."`).
    pub sidebar_filter: &'static str,
    /// Command palette input placeholder.
    pub palette_placeholder: &'static str,
    /// Command palette empty-state message.
    pub palette_empty: &'static str,
    /// Right-rail TOC heading (default `"ON THIS PAGE"`).
    pub on_this_page: &'static str,
    /// Right-rail quick install heading (default `"QUICK INSTALL"`).
    pub quick_install: &'static str,
    /// Right-rail library snapshot heading (default `"LIBRARY SNAPSHOT"`).
    pub library_snapshot: &'static str,
    /// Right-rail AI resources heading (default `"AI & LLM READY"`).
    pub ai_resources: &'static str,
    /// Footer pager previous label (default `"Previous"`).
    pub previous: &'static str,
    /// Footer pager next label (default `"Next"`).
    pub next: &'static str,
    /// Mobile bottom-nav Overview label.
    pub mobile_overview: &'static str,
    /// Mobile bottom-nav Browse label.
    pub mobile_browse: &'static str,
    /// Mobile bottom-nav Search label.
    pub mobile_search: &'static str,
    /// Mobile bottom-nav Theme label.
    pub mobile_theme: &'static str,
}

impl Default for ShellLabels {
    fn default() -> Self {
        Self {
            nav_showcase: "Showcase",
            nav_docs: "Docs",
            nav_api: "API",
            search_trigger: "Search docs...",
            sidebar_filter: "Filter...",
            palette_placeholder: "Jump to guide, component, or API...",
            palette_empty: "No matching documentation pages.",
            on_this_page: "ON THIS PAGE",
            quick_install: "QUICK INSTALL",
            library_snapshot: "LIBRARY SNAPSHOT",
            ai_resources: "AI & LLM READY",
            previous: "Previous",
            next: "Next",
            mobile_overview: "Overview",
            mobile_browse: "Browse",
            mobile_search: "Search",
            mobile_theme: "Theme",
        }
    }
}

/// Returns a distinct 14x14 Lucide-style SVG icon matched to the navigation entry `id`.
fn sidebar_item_icon(id: &str) -> Element {
    match id {
        "installation" | "setup" | "getting-started" => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                polyline { points: "4 17 10 11 4 5" }
                line { x1: "12", y1: "19", x2: "20", y2: "19" }
            }
        },
        "theming" | "tokens" | "styling" => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "13.5", cy: "6.5", r: "0.5", fill: "currentColor" }
                circle { cx: "17.5", cy: "10.5", r: "0.5", fill: "currentColor" }
                circle { cx: "8.5", cy: "7.5", r: "0.5", fill: "currentColor" }
                circle { cx: "6.5", cy: "12.5", r: "0.5", fill: "currentColor" }
                path { d: "M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z" }
            }
        },
        s if s.contains("markdown") || s.contains("prose") || s.contains("mdx") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "2", y: "4", width: "20", height: "16", rx: "2" }
                path { d: "M6 15V9l3 3 3-3v6" }
                path { d: "M17 9v6" }
                polyline { points: "15 13 17 15 19 13" }
            }
        },
        s if s.contains("built") || s.contains("portfolio") || s.contains("eco") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M12 2L2 7l10 5 10-5-10-5z" }
                path { d: "M2 17l10 5 10-5" }
                path { d: "M2 12l10 5 10-5" }
            }
        },
        s if s.contains("brand") || s.contains("home") || s.contains("landing") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" }
                polyline { points: "9 22 9 12 15 12 15 22" }
            }
        },
        s if s.contains("isolat") || s.contains("css") || s.contains("layer") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                polygon { points: "12 2 2 7 12 12 22 7 12 2" }
                polyline { points: "2 17 12 22 22 17" }
                polyline { points: "2 12 12 17 22 12" }
            }
        },
        s if s.contains("skill") || s.contains("ai") || s.contains("llm") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M12 3l1.9 5.8L20 11l-6.1 2.2L12 19l-1.9-5.8L4 11l6.1-2.2L12 3z" }
            }
        },
        s if s.contains("i18n") || s.contains("lang") || s.contains("locale") || s.contains("version") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "12", cy: "12", r: "9" }
                line { x1: "3", y1: "12", x2: "21", y2: "12" }
                path { d: "M12 3a14 14 0 0 1 0 18a14 14 0 0 1 0-18" }
            }
        },
        s if s.contains("showcase") || s.contains("catalog") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "7", height: "9", rx: "1" }
                rect { x: "14", y: "3", width: "7", height: "5", rx: "1" }
                rect { x: "14", y: "12", width: "7", height: "9", rx: "1" }
                rect { x: "3", y: "16", width: "7", height: "5", rx: "1" }
            }
        },
        s if s.contains("shell") || s.contains("layout") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                line { x1: "9", y1: "3", x2: "9", y2: "21" }
                line { x1: "16", y1: "3", x2: "16", y2: "21" }
            }
        },
        s if s.contains("window") || s.contains("preview") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "2", y: "4", width: "20", height: "16", rx: "2" }
                line { x1: "2", y1: "9", x2: "22", y2: "9" }
            }
        },
        s if s.contains("doc") || s.contains("guide") || s.contains("callout") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" }
                polyline { points: "14 2 14 8 20 8" }
                line { x1: "8", y1: "13", x2: "16", y2: "13" }
                line { x1: "8", y1: "17", x2: "13", y2: "17" }
            }
        },
        s if s.contains("table") || s.contains("props") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                line { x1: "3", y1: "9", x2: "21", y2: "9" }
                line { x1: "3", y1: "15", x2: "21", y2: "15" }
                line { x1: "9", y1: "9", x2: "9", y2: "21" }
            }
        },
        s if s.contains("area") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M3 3v18h18" }
                path { d: "M7 15l4-5 4 3 5-6v10H7z" }
            }
        },
        s if s.contains("bar") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M3 3v18h18" }
                rect { x: "7", y: "10", width: "3", height: "7", rx: "0.5" }
                rect { x: "12", y: "6", width: "3", height: "11", rx: "0.5" }
                rect { x: "17", y: "12", width: "3", height: "5", rx: "0.5" }
            }
        },
        s if s.contains("radial") || s.contains("pie") || s.contains("donut") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M21.21 15.89A10 10 0 1 1 8 2.83" }
                path { d: "M22 12A10 10 0 0 0 12 2v10z" }
            }
        },
        s if s.contains("line") || s.contains("scatter") || s.contains("spark") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M3 3v18h18" }
                polyline { points: "7 14 11 10 15 13 20 7" }
            }
        },
        s if s.contains("financial") || s.contains("candle") || s.contains("radar") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                line { x1: "9", y1: "4", x2: "9", y2: "8" }
                rect { x: "7", y: "8", width: "4", height: "7", rx: "1" }
                line { x1: "9", y1: "15", x2: "9", y2: "20" }
                line { x1: "17", y1: "3", x2: "17", y2: "6" }
                rect { x: "15", y: "6", width: "4", height: "8", rx: "1" }
                line { x1: "17", y1: "14", x2: "17", y2: "19" }
            }
        },
        s if s.contains("world") || s.contains("map") || s.contains("geo") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "12", cy: "12", r: "9" }
                line { x1: "3", y1: "12", x2: "21", y2: "12" }
                path { d: "M12 3a14 14 0 0 1 0 18a14 14 0 0 1 0-18" }
            }
        },
        s if s.contains("sync") || s.contains("hook") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71" }
                path { d: "M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71" }
            }
        },
        s if s.contains("access") || s.contains("a11y") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" }
                polyline { points: "9 12 11 14 15 10" }
            }
        },
        s if s.contains("api") || s.contains("ref") => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                polyline { points: "16 18 22 12 16 6" }
                polyline { points: "8 6 2 12 8 18" }
            }
        },
        _ => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "7", height: "7", rx: "1" }
                rect { x: "14", y: "3", width: "7", height: "7", rx: "1" }
                rect { x: "14", y: "14", width: "7", height: "7", rx: "1" }
                rect { x: "3", y: "14", width: "7", height: "7", rx: "1" }
            }
        },
    }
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
    /// Optional footer element rendered below the main content in both Landing and Docs modes.
    #[props(default)]
    footer: Option<Element>,
    /// Main documentation or landing page content.
    children: Element,
) -> Element {
    let mut theme = use_signal(browser::load_theme);
    let mut accent = use_signal(browser::load_accent);
    let mut filter_query = use_signal(String::new);
    let mut cmd_open = use_signal(|| false);
    let mut cmd_query = use_signal(String::new);
    let mut cmd_selected_idx = use_signal(|| 0_usize);
    let mut compact_sidebar = use_signal(|| false);
    let mut mobile_sheet = use_signal(|| MobileSheet::None);
    let mut settings_view = use_signal(|| SettingsView::Main);
    let mut settings_filter = use_signal(String::new);
    let mut collapsed_groups = use_signal(HashSet::<&'static str>::new);
    let mut version_menu_open = use_signal(|| false);
    let mut version_query = use_signal(String::new);
    let mut version_focused_idx = use_signal(|| None::<usize>);
    let mut locale_menu_open = use_signal(|| false);
    let mut locale_query = use_signal(String::new);
    let mut locale_focused_idx = use_signal(|| None::<usize>);
    let mut announcement_dismissed = use_signal(|| false);
    let mut copied_install = use_signal(|| false);
    let mut copied_skill = use_signal(|| false);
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
                    cmd_query.set(String::new());
                    cmd_selected_idx.set(0);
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

    // Focus search inputs when palette or desktop comboboxes open.
    use_effect(move || {
        if *cmd_open.read() {
            browser::focus_selector(".kit-cmd-input");
        }
    });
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

    // Persist theme & accent and sync root `<html data-theme>`.
    use_effect(move || {
        browser::save_theme(*theme.read());
    });
    use_effect(move || {
        browser::save_accent(*accent.read());
    });

    // Scroll back to top and reset active topic / scroll-spy on page change.
    if *last_active_id.peek() != active_id {
        last_active_id.set(active_id);
        active_toc_id.set(toc_items.first().map(|t| t.id));
        current_toc.set(toc_items);
        browser::scroll_to_top();
    }

    let l = labels.unwrap_or_default();
    let cur_theme = *theme.read();
    let cur_accent = *accent.read();
    let is_light = cur_theme == ColorTheme::Light;
    let is_compact = *compact_sidebar.read();
    let cur_sheet = *mobile_sheet.read();
    let cur_settings_view = *settings_view.read();
    let is_cmd = *cmd_open.read();
    let is_ver_open = *version_menu_open.read();
    let is_loc_open = *locale_menu_open.read();
    let show_announcement = announcement.is_some() && !*announcement_dismissed.read();
    let install_copied = *copied_install.read();
    let skill_copied = *copied_skill.read();
    let cur_toc_id = *active_toc_id.read();
    let q = filter_query.read().trim().to_lowercase();
    let cq = cmd_query.read().trim().to_lowercase();
    let vq = version_query.read().trim().to_lowercase();
    let lq = locale_query.read().trim().to_lowercase();
    let sq = settings_filter.read().trim().to_lowercase();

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

    // Desktop combobox filtered lists + clean Option<usize> keyboard/hover focus tracking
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

    // Mobile drill-down sub-sheet filtered lists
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

    let cmd_matches: Vec<NavEntry> = nav_items
        .iter()
        .copied()
        .filter(|item| {
            cq.is_empty()
                || item.label.to_lowercase().contains(&cq)
                || item.group.to_lowercase().contains(&cq)
                || item.id.to_lowercase().contains(&cq)
        })
        .collect();
    let cmd_match_count = cmd_matches.len();
    let active_cmd_idx = if cmd_match_count == 0 {
        0
    } else {
        (*cmd_selected_idx.read()).min(cmd_match_count - 1)
    };
    let active_cmd_id = cmd_matches.get(active_cmd_idx).map(|item| item.id);

    let collapsed_snapshot = collapsed_groups.read().clone();
    let any_sidebar_match = nav_items.iter().any(|item| {
        q.is_empty()
            || item.label.to_lowercase().contains(&q)
            || item.group.to_lowercase().contains(&q)
            || item.id.to_lowercase().contains(&q)
    });

    let sheet_title = if cur_sheet == MobileSheet::Browse {
        l.mobile_browse
    } else {
        match cur_settings_view {
            SettingsView::Main => "Appearance & Settings",
            SettingsView::Versions => "Select Version",
            SettingsView::Locales => "Select Language",
        }
    };

    let render_sidebar_nav = |close_mobile: bool| {
        let q = q.clone();
        let has_filter = !q.is_empty();
        let collapsed_snapshot = collapsed_snapshot.clone();
        rsx! {
            div { class: "dx-sidebar-toolbar",
                div { class: "dx-sidebar-filter-wrap",
                    svg {
                        class: "dx-sidebar-filter-icon",
                        width: "13",
                        height: "13",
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
                    input {
                        class: "dx-sidebar-filter",
                        r#type: "search",
                        placeholder: "{l.sidebar_filter}",
                        "aria-label": "Filter documentation navigation",
                        value: "{filter_query}",
                        oninput: move |evt| filter_query.set(evt.value()),
                    }
                    if has_filter {
                        button {
                            r#type: "button",
                            class: "dx-sidebar-filter-clear",
                            title: "Clear filter",
                            "aria-label": "Clear filter",
                            onclick: move |_| filter_query.set(String::new()),
                            svg {
                                width: "12",
                                height: "12",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "currentColor",
                                stroke_width: "2.2",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                "aria-hidden": "true",
                                line { x1: "18", y1: "6", x2: "6", y2: "18" }
                                line { x1: "6", y1: "6", x2: "18", y2: "18" }
                            }
                        }
                    }
                }
                if !close_mobile {
                    button {
                        r#type: "button",
                        class: "dx-sidebar-compact-btn",
                        title: if is_compact { "Expand sidebar" } else { "Collapse sidebar" },
                        "aria-label": if is_compact { "Expand sidebar" } else { "Collapse sidebar" },
                        "aria-pressed": if is_compact { "true" } else { "false" },
                        onclick: move |_| {
                            let next = !*compact_sidebar.read();
                            compact_sidebar.set(next);
                        },
                        svg {
                            width: "15",
                            height: "15",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "1.8",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                            line { x1: "9", y1: "3", x2: "9", y2: "21" }
                        }
                    }
                }
            }
            nav { class: "dx-docs-sidebar-scroll", "aria-label": "Documentation navigation",
                if !any_sidebar_match {
                    div { class: "dx-sidebar-empty",
                        span { "{l.palette_empty}" }
                        button {
                            r#type: "button",
                            class: "kit-pill-btn",
                            onclick: move |_| filter_query.set(String::new()),
                            "Clear filter"
                        }
                    }
                } else {
                    for group in nav_groups.iter() {
                        {
                            let g = *group;
                            let is_collapsed =
                                !is_compact && collapsed_snapshot.contains(g) && q.is_empty();
                            let items: Vec<NavEntry> = nav_items
                                .iter()
                                .copied()
                                .filter(|item| {
                                    item.group == g
                                        && (q.is_empty()
                                            || item.label.to_lowercase().contains(&q)
                                            || item.group.to_lowercase().contains(&q)
                                            || item.id.to_lowercase().contains(&q))
                                })
                                .collect();
                            let count = items.len();
                            let contains_active = items.iter().any(|item| item.id == active_id);
                            rsx! {
                                if !items.is_empty() {
                                    div { key: "{g}", class: "dx-docs-sidebar-section",
                                        button {
                                            r#type: "button",
                                            class: if contains_active && is_collapsed {
                                                "dx-sidebar-cat-btn dx-sidebar-cat-btn--has-active"
                                            } else {
                                                "dx-sidebar-cat-btn"
                                            },
                                            "aria-expanded": if is_collapsed { "false" } else { "true" },
                                            onclick: move |_| {
                                                let mut set = collapsed_groups.write();
                                                if !set.remove(g) {
                                                    set.insert(g);
                                                }
                                            },
                                            span { class: "dx-sidebar-cat-left",
                                                svg {
                                                    class: if is_collapsed {
                                                        "dx-sidebar-chevron"
                                                    } else {
                                                        "dx-sidebar-chevron dx-sidebar-chevron--open"
                                                    },
                                                    width: "12",
                                                    height: "12",
                                                    view_box: "0 0 24 24",
                                                    fill: "none",
                                                    stroke: "currentColor",
                                                    stroke_width: "2.2",
                                                    stroke_linecap: "round",
                                                    stroke_linejoin: "round",
                                                    "aria-hidden": "true",
                                                    polyline { points: "9 18 15 12 9 6" }
                                                }
                                                span { class: "dx-docs-sidebar-heading", "{g}" }
                                            }
                                            span { class: "dx-sidebar-cat-meta",
                                                if contains_active && is_collapsed {
                                                    span { class: "dx-sidebar-active-dot", "aria-hidden": "true" }
                                                }
                                                span { class: "dx-sidebar-group-count", "{count}" }
                                            }
                                        }
                                        if !is_collapsed {
                                            div { class: "dx-sidebar-cat-items",
                                                for item in items.iter() {
                                                    {
                                                        let id = item.id;
                                                        let is_active = active_id == id;
                                                        rsx! {
                                                            button {
                                                                key: "{id}",
                                                                r#type: "button",
                                                                title: "{item.label}",
                                                                class: if is_active {
                                                                    "dx-docs-sidebar-link dx-docs-sidebar-link-active"
                                                                } else {
                                                                    "dx-docs-sidebar-link"
                                                                },
                                                                "aria-current": if is_active { "page" } else { "false" },
                                                                onclick: move |_| {
                                                                    on_select.call(id);
                                                                    if close_mobile {
                                                                        mobile_sheet.set(MobileSheet::None);
                                                                    }
                                                                },
                                                                span { class: "dx-sidebar-item-icon", "aria-hidden": "true",
                                                                    {sidebar_item_icon(id)}
                                                                }
                                                                span { class: "dx-sidebar-item-label", "{item.label}" }
                                                                if let Some(badge) = item.badge {
                                                                    span { class: "dx-sidebar-item-badge", "{badge}" }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };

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

        div {
            class: if is_light { "dx-app-shell light" } else { "dx-app-shell dark" },
            "data-theme": cur_theme.as_str(),
            "data-accent": cur_accent.as_str(),
            "data-layout": if layout_mode == ShellMode::Landing { "landing" } else { "docs" },
            dir: if is_rtl { "rtl" } else { "ltr" },
            lang: "{html_lang}",

            a { class: "kit-skip-link", href: "#dx-main-content", "Skip to content" }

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

            if show_announcement {
                if let Some(ann) = announcement {
                    div { class: "kit-announcement", role: "region", "aria-label": "Announcement",
                        div { class: "kit-announcement-inner",
                            if let Some(b) = ann.badge {
                                span { class: "kit-menu-tag", "{b}" }
                            }
                            span { class: "kit-announcement-text", "{ann.text}" }
                            if let Some(link_lbl) = ann.link_label {
                                if let Some(url) = ann.href {
                                    a {
                                        class: "kit-announcement-link",
                                        href: "{url}",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        "{link_lbl}"
                                    }
                                } else if let Some(pid) = ann.page_id {
                                    button {
                                        r#type: "button",
                                        class: "kit-announcement-link",
                                        onclick: move |_| on_select.call(pid),
                                        "{link_lbl}"
                                    }
                                }
                            }
                        }
                        button {
                            r#type: "button",
                            class: "kit-announcement-close",
                            title: "Dismiss announcement",
                            "aria-label": "Dismiss announcement",
                            onclick: move |_| announcement_dismissed.set(true),
                            svg {
                                width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                                stroke: "currentColor", stroke_width: "2.2", stroke_linecap: "round", stroke_linejoin: "round",
                                "aria-hidden": "true",
                                line { x1: "18", y1: "6", x2: "6", y2: "18" }
                                line { x1: "6", y1: "6", x2: "18", y2: "18" }
                            }
                        }
                    }
                }
            }

            header { class: "dx-preview-navbar",
                div { class: "dx-navbar-inner",
                    div { class: "dx-navbar-primary",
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
                                                    "aria-current": if is_active { "page" } else { "false" },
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
                                    "{l.nav_showcase}"
                                }
                                button {
                                    r#type: "button",
                                    class: if active_id != home_id && active_id != first_api_id { "dx-navbar-link dx-navbar-link-active" } else { "dx-navbar-link" },
                                    onclick: move |_| on_select.call(first_doc_id),
                                    "{l.nav_docs}"
                                }
                                button {
                                    r#type: "button",
                                    class: if active_id == first_api_id { "dx-navbar-link dx-navbar-link-active" } else { "dx-navbar-link" },
                                    onclick: move |_| on_select.call(first_api_id),
                                    "{l.nav_api}"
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
                                cmd_query.set(String::new());
                                cmd_selected_idx.set(0);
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
                                span { "{l.search_trigger}" }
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
                                theme.set(next);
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
                                    line { x1: "19.07", y1: "4.93", x2: "17.66", y2: "6.34" }
                                }
                            }
                        }
                    }
                }
            }

            if is_cmd {
                div {
                    class: "kit-cmd-backdrop",
                    onclick: move |_| cmd_open.set(false),
                    div {
                        class: "kit-cmd-dialog",
                        role: "dialog",
                        "aria-modal": "true",
                        "aria-label": "Search documentation",
                        onclick: move |evt| evt.stop_propagation(),
                        div { class: "kit-cmd-handle", "aria-hidden": "true" }
                        div { class: "kit-cmd-head",
                            svg {
                                width: "15",
                                height: "15",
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
                            input {
                                class: "kit-cmd-input",
                                r#type: "search",
                                autofocus: true,
                                placeholder: "{l.palette_placeholder}",
                                value: "{cmd_query}",
                                oninput: move |evt| {
                                    cmd_query.set(evt.value());
                                    cmd_selected_idx.set(0);
                                },
                                onkeydown: move |evt| {
                                    match evt.key() {
                                        Key::Named(NamedKey::ArrowDown) => {
                                            evt.prevent_default();
                                            if cmd_match_count > 0 {
                                                let next = (active_cmd_idx + 1) % cmd_match_count;
                                                cmd_selected_idx.set(next);
                                            }
                                        }
                                        Key::Named(NamedKey::ArrowUp) => {
                                            evt.prevent_default();
                                            if cmd_match_count > 0 {
                                                let prev = if active_cmd_idx == 0 {
                                                    cmd_match_count - 1
                                                } else {
                                                    active_cmd_idx - 1
                                                };
                                                cmd_selected_idx.set(prev);
                                            }
                                        }
                                        Key::Named(NamedKey::Enter) => {
                                            if let Some(id) = active_cmd_id {
                                                evt.prevent_default();
                                                on_select.call(id);
                                                cmd_open.set(false);
                                            }
                                        }
                                        _ => {}
                                    }
                                },
                            }
                            button {
                                r#type: "button",
                                class: "kit-pill-btn",
                                onclick: move |_| cmd_open.set(false),
                                "Esc"
                            }
                        }
                        div { class: "kit-cmd-list", role: "listbox", "aria-label": "Search results",
                            for (idx, item) in cmd_matches.iter().enumerate() {
                                {
                                    let id = item.id;
                                    let is_selected = idx == active_cmd_idx;
                                    rsx! {
                                        button {
                                            key: "cmd-{id}",
                                            r#type: "button",
                                            role: "option",
                                            "aria-selected": if is_selected { "true" } else { "false" },
                                            class: if is_selected {
                                                "kit-cmd-item kit-cmd-item--active"
                                            } else {
                                                "kit-cmd-item"
                                            },
                                            onmouseenter: move |_| cmd_selected_idx.set(idx),
                                            onclick: move |_| {
                                                on_select.call(id);
                                                cmd_open.set(false);
                                            },
                                            span { class: "kit-cmd-item-main",
                                                span { class: "dx-sidebar-item-icon", "aria-hidden": "true",
                                                    {sidebar_item_icon(id)}
                                                }
                                                span { "{item.label}" }
                                            }
                                            span { class: "kit-cmd-group", "{item.group}" }
                                        }
                                    }
                                }
                            }
                            if cmd_matches.is_empty() {
                                div { class: "kit-cmd-empty", "{l.palette_empty}" }
                            }
                        }
                        div { class: "kit-cmd-footer",
                            span { "{cmd_match_count} results" }
                            span { class: "kit-cmd-kbd-hints", "↑↓ navigate · ↵ open · esc close" }
                        }
                    }
                }
            }

            if cur_sheet != MobileSheet::None {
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
                                {render_sidebar_nav(true)}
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
                                                if evt.key() == Key::Named(NamedKey::Enter) {
                                                    if let Some(vid) = first_mobile_ver_id {
                                                        evt.prevent_default();
                                                        if let Some(cb) = on_version_change {
                                                            cb.call(vid);
                                                        }
                                                        settings_filter.set(String::new());
                                                        settings_view.set(SettingsView::Main);
                                                    }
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
                                                if evt.key() == Key::Named(NamedKey::Enter) {
                                                    if let Some(code) = first_mobile_loc_code {
                                                        evt.prevent_default();
                                                        if let Some(cb) = on_locale_change {
                                                            cb.call(code);
                                                        }
                                                        settings_filter.set(String::new());
                                                        settings_view.set(SettingsView::Main);
                                                    }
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
                                        onclick: move |_| theme.set(ColorTheme::Dark),
                                        "Dark"
                                    }
                                    button {
                                        r#type: "button",
                                        class: if is_light { "dx-sheet-option-btn dx-sheet-option-btn-active" } else { "dx-sheet-option-btn" },
                                        onclick: move |_| theme.set(ColorTheme::Light),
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
                                    div { class: "dx-sheet-section-label", "{l.ai_resources}" }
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

            if layout_mode == ShellMode::Landing {
                main { id: "dx-main-content", class: "kit-landing-main",
                    div { class: "kit-landing-inner",
                        {children}
                    }
                    if let Some(f) = footer {
                        {f}
                    }
                }
            } else {
                div {
                    class: if is_compact { "dx-docs-layout dx-docs-layout-compact" } else { "dx-docs-layout" },
                    aside { class: "dx-docs-sidebar", "aria-label": "Sidebar navigation",
                        {render_sidebar_nav(false)}
                    }
                    main { id: "dx-main-content", class: "kit-main dx-docs-content",
                        div { class: "kit-main-inner",
                            if toc_items.len() > 1 {
                                nav { class: "kit-topic-bar", "aria-label": "Page topics",
                                    span { class: "kit-topic-bar-label", "{l.on_this_page}" }
                                    div { class: "kit-topic-pills",
                                        for item in toc_items.iter() {
                                            {
                                                let tid = item.id;
                                                let is_active = cur_toc_id == Some(tid);
                                                rsx! {
                                                    a {
                                                        key: "topic-{tid}",
                                                        class: if is_active { "kit-topic-pill kit-topic-pill--active" } else { "kit-topic-pill" },
                                                        href: "#{tid}",
                                                        onclick: move |_| active_toc_id.set(Some(tid)),
                                                        "{item.label}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            if !toc_items.is_empty() {
                                details { class: "kit-mobile-toc",
                                    summary { class: "kit-mobile-toc-summary",
                                        span { "{l.on_this_page}" }
                                        svg {
                                            width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                                            stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                            "aria-hidden": "true",
                                            polyline { points: "6 9 12 15 18 9" }
                                        }
                                    }
                                    ul { class: "kit-mobile-toc-list",
                                        for item in toc_items.iter() {
                                            li { key: "mtoc-{item.id}",
                                                a { class: "kit-toc-link", href: "#{item.id}", "{item.label}" }
                                            }
                                        }
                                    }
                                }
                            }

                            {children}

                            if prev_entry.is_some() || next_entry.is_some() {
                                nav { class: "dx-component-pager", "aria-label": "Page navigation",
                                    if let Some(prev) = prev_entry {
                                        button {
                                            r#type: "button",
                                            class: "dx-pager-card",
                                            onclick: move |_| on_select.call(prev.id),
                                            span { class: "dx-pager-dir", "← {l.previous}" }
                                            span { class: "dx-pager-name", "{prev.label}" }
                                        }
                                    } else {
                                        div {}
                                    }
                                    if let Some(next) = next_entry {
                                        button {
                                            r#type: "button",
                                            class: "dx-pager-card dx-pager-next",
                                            onclick: move |_| on_select.call(next.id),
                                            span { class: "dx-pager-dir", "{l.next} →" }
                                            span { class: "dx-pager-name", "{next.label}" }
                                        }
                                    }
                                }
                            }

                            if let Some(f) = footer {
                                {f}
                            }
                        }
                    }
                    aside { class: "dx-right-panel kit-rail", "aria-label": "On this page",
                        div { class: "kit-rail-section",
                            div { class: "kit-rail-title", "{l.on_this_page}" }
                            ul { class: "kit-toc-list",
                                for item in toc_items.iter() {
                                    {
                                        let tid = item.id;
                                        let is_active = cur_toc_id == Some(tid);
                                        rsx! {
                                            li { key: "{tid}",
                                                a {
                                                    class: if is_active { "kit-toc-link kit-toc-link--active" } else { "kit-toc-link" },
                                                    href: "#{tid}",
                                                    onclick: move |_| active_toc_id.set(Some(tid)),
                                                    "{item.label}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            if !toc_items.is_empty() {
                                button {
                                    r#type: "button",
                                    class: "kit-rail-top-btn",
                                    onclick: move |_| browser::scroll_to_top(),
                                    "↑ Back to top"
                                }
                            }
                        }
                        div { class: "kit-rail-section",
                            div { class: "kit-rail-title", "{l.quick_install}" }
                            div { class: "kit-rail-cmd",
                                span { class: "kit-rail-cmd-prompt", "aria-hidden": "true", "$" }
                                code { class: "kit-rail-cmd-text", "{quick_install}" }
                                button {
                                    r#type: "button",
                                    class: if install_copied { "kit-copy-icon-btn kit-copy-btn--copied" } else { "kit-copy-icon-btn" },
                                    title: if install_copied { "Copied!" } else { "Copy install command" },
                                    "aria-label": "Copy install command",
                                    "data-copied": if install_copied { "true" } else { "false" },
                                    onclick: move |_| {
                                        browser::copy_text(quick_install);
                                        copied_install.set(true);
                                        spawn(async move {
                                            browser::sleep_ms(1800).await;
                                            copied_install.set(false);
                                        });
                                    },
                                    if install_copied {
                                        svg {
                                            width: "12", height: "12", view_box: "0 0 24 24", fill: "none",
                                            stroke: "currentColor", stroke_width: "2.2", stroke_linecap: "round", stroke_linejoin: "round",
                                            "aria-hidden": "true",
                                            polyline { points: "20 6 9 17 4 12" }
                                        }
                                    } else {
                                        svg {
                                            width: "12", height: "12", view_box: "0 0 24 24", fill: "none",
                                            stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                            "aria-hidden": "true",
                                            rect { x: "9", y: "9", width: "13", height: "13", rx: "2" }
                                            path { d: "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" }
                                        }
                                    }
                                }
                            }
                        }
                        if !snapshot_stats.is_empty() {
                            div { class: "kit-rail-section",
                                div { class: "kit-rail-title", "{l.library_snapshot}" }
                                div { class: "kit-snapshot-card",
                                    for stat in snapshot_stats.iter() {
                                        div { key: "{stat.label}", class: "kit-snapshot-row",
                                            span { "{stat.label}" }
                                            strong { "{stat.value}" }
                                        }
                                    }
                                }
                            }
                        }
                        if ai_skill_cmd.is_some() || llms_txt_url.is_some() {
                            div { class: "kit-rail-section",
                                div { class: "kit-rail-title", "{l.ai_resources}" }
                                if let Some(cmd) = ai_skill_cmd {
                                    div { class: "kit-rail-ai-box",
                                        span { class: "kit-rail-ai-label", "Add AI Skill" }
                                        button {
                                            r#type: "button",
                                            class: if skill_copied { "kit-copy-btn kit-copy-btn--copied" } else { "kit-copy-btn" },
                                            title: "Copy one-click AI skill install command",
                                            "data-copied": if skill_copied { "true" } else { "false" },
                                            onclick: move |_| {
                                                browser::copy_text(cmd);
                                                copied_skill.set(true);
                                                spawn(async move {
                                                    browser::sleep_ms(1800).await;
                                                    copied_skill.set(false);
                                                });
                                            },
                                            if skill_copied { "Copied ✓" } else { "Copy" }
                                        }
                                    }
                                }
                                if let Some(url) = llms_txt_url {
                                    a {
                                        class: "kit-rail-ai-link",
                                        href: "{url}",
                                        target: "_blank",
                                        rel: "noopener noreferrer",
                                        span { "llms.txt" }
                                        span { "aria-hidden": "true", "↗" }
                                    }
                                }
                            }
                        }
                        if let Some(promo) = rail_promo {
                            div { class: "kit-rail-section",
                                div { class: "kit-rail-title", "{promo.eyebrow}" }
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
                        if let Some(extra) = rail_extra {
                            div { class: "kit-rail-section", {extra} }
                        }
                    }
                }
            }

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
                    span { "{l.mobile_overview}" }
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
                    span { "{l.mobile_browse}" }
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
                        cmd_query.set(String::new());
                        cmd_selected_idx.set(0);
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
                    span { "{l.mobile_search}" }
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
                        settings_filter.set(String::new());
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
                    span { "{l.mobile_theme}" }
                }
            }
        }
    }
}
