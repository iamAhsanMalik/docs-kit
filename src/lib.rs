//! Shared Dioxus 0.8 documentation design system (`dx-docs-kit`).
//!
//! Bundles verbatim `dioxus-ui` stylesheets (`main.css`, `linear-shell.css`, `hero.css`)
//! with a zero-`document::eval` 3-column [`shell::DocsShell`], [`hero::DocsHero`], GPUI [`window::PreviewWindow`],
//! and API reference table components.

#![warn(missing_docs)]

pub mod hero;
pub mod shell;
pub mod tables;
pub mod theme;
pub mod window;

/// Convenient re-exports for documentation sites.
pub mod prelude {
    pub use crate::hero::DocsHero;
    pub use crate::shell::{DocsShell, NavEntry, SnapshotStat, TocEntry};
    pub use crate::tables::{CodeBlock, PartRow, PartsTable, PropRow, PropsTable};
    pub use crate::theme::{AccentTheme, ColorTheme};
    pub use crate::window::PreviewWindow;
}
