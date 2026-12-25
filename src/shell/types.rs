//! Public configuration structs and internal state enums for [`super::DocsShell`].

use crate::icons::NavIcon;

/// Selectable package / product section for multi-crate documentation hubs (e.g. UI, Charts, Data Grid).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PackageSection {
    /// Unique package identifier passed to `on_package_change` (e.g. `"ui"`, `"charts"`, `"data-grid"`).
    pub id: &'static str,
    /// Display label shown in the sidebar package switcher (e.g. `"UI"`, `"Charts"`).
    pub label: &'static str,
    /// Optional concise description shown as a tooltip on hover.
    pub description: Option<&'static str>,
    /// Optional short status badge (e.g. `"v0.1"`, `"New"`, `"Beta"`).
    pub badge: Option<&'static str>,
    /// Optional icon rendered beside the package label.
    pub icon: Option<NavIcon>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum MobileSheet {
    None,
    Browse,
    Theme,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SettingsView {
    Main,
    Versions,
    Locales,
}

/// Layout mode for [`super::DocsShell`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ShellMode {
    /// Standard 3-column documentation layout (sidebar + content + right rail).
    #[default]
    Docs,
    /// Full-width centered landing/marketing canvas without sidebar or right rail.
    Landing,
}

/// Custom top-bar navigation entry for [`super::DocsShell`].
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

/// Localizable chrome strings for [`super::DocsShell`].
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
