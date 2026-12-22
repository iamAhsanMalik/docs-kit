//! Shared Dioxus 0.8 documentation design system (`dx-docs-kit`).
//!
//! Bundles conflict-free layered `dioxus-ui` stylesheets with a zero-`document::eval`
//! 3-column [`shell::DocsShell`] (supporting optional landing-page mode, custom branding,
//! top-bar navigation, right-rail sponsor/promo cards, searchable multi-version &
//! multi-language/RTL comboboxes, live TOC scroll-spy, `⌘K` search with mobile
//! bottom-sheet adaptation, and AI skill / `llms.txt` resources), [`markdown`] typed
//! prose/IR renderer, [`landing`] blocks, [`hero::DocsHero`], GPUI [`window::PreviewWindow`],
//! [`showcase::ShowcaseGrid`], and rich documentation primitives in [`docs`] and [`tables`].

#![warn(missing_docs)]

pub mod browser;
pub mod docs;
pub mod hero;
pub mod landing;
pub mod markdown;
pub mod shell;
pub mod showcase;
pub mod tables;
pub mod theme;
pub mod window;

/// Convenient re-exports for documentation sites.
pub mod prelude {
    pub use crate::docs::{
        Callout, CalloutKind, CardGrid, CodeTab, CodeTabs, CopyCommand, DocHeader, FeatureCard,
        Step, Steps,
    };
    pub use crate::hero::DocsHero;
    pub use crate::landing::{
        BuiltWithGrid, BuiltWithItem, DocsFooter, FooterColumn, FooterLink, LandingHero,
        MetricItem, MetricStrip,
    };
    pub use crate::markdown::{
        DocBlock, DocCodeBlock, DocCodeTab, DocHeading, DocPage, DocStep, MarkdownPage,
    };
    pub use crate::shell::{
        Announcement, DocsShell, LocaleOption, NavEntry, RailPromo, ShellLabels, ShellMode,
        SnapshotStat, TocEntry, TopNavItem, VersionOption,
    };
    pub use crate::showcase::{ShowcaseCard, ShowcaseGrid, ShowcaseItem};
    pub use crate::tables::{CodeBlock, PartRow, PartsTable, PropRow, PropsTable};
    pub use crate::theme::{AccentTheme, ColorTheme};
    pub use crate::window::PreviewWindow;
}
