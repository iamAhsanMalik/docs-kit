//! Shared Dioxus 0.8 documentation design system (`dx-docs-kit`).
//!
//! Bundles conflict-free layered `dioxus-ui` stylesheets with a zero-`document::eval`
//! 3-column [`shell::DocsShell`] (supporting multi-version switching, multi-language / RTL
//! localization, `⌘K` search with mobile bottom-sheet adaptation, and AI skill / `llms.txt`
//! resources), [`hero::DocsHero`], GPUI [`window::PreviewWindow`] with responsive viewport
//! simulation, [`showcase::ShowcaseGrid`], and rich documentation primitives in [`docs`] and [`tables`].

#![warn(missing_docs)]

pub mod browser;
pub mod docs;
pub mod hero;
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
    pub use crate::shell::{
        DocsShell, LocaleOption, NavEntry, ShellLabels, SnapshotStat, TocEntry, VersionOption,
    };
    pub use crate::showcase::{ShowcaseCard, ShowcaseGrid, ShowcaseItem};
    pub use crate::tables::{CodeBlock, PartRow, PartsTable, PropRow, PropsTable};
    pub use crate::theme::{AccentTheme, ColorTheme};
    pub use crate::window::PreviewWindow;
}
