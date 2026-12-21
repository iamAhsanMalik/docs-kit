//! Reactive theme & 4-accent palette state (zero `document::eval`).

/// Supported color themes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ColorTheme {
    /// Dark mode (default).
    #[default]
    Dark,
    /// Light mode.
    Light,
}

impl ColorTheme {
    /// Returns the `data-theme` attribute value (`"dark"` or `"light"`).
    pub fn as_str(self) -> &'static str {
        match self {
            ColorTheme::Dark => "dark",
            ColorTheme::Light => "light",
        }
    }

    /// Toggles between Dark and Light modes.
    pub fn toggle(self) -> Self {
        match self {
            ColorTheme::Dark => ColorTheme::Light,
            ColorTheme::Light => ColorTheme::Dark,
        }
    }
}

/// Supported live accent swatches matching `dioxus-ui`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AccentTheme {
    /// Neutral monochrome (`#e4e4e7` / `#18181b`).
    Neutral,
    /// Ocean indigo (`#5e6ad2`).
    #[default]
    Ocean,
    /// Emerald green (`#10b981`).
    Emerald,
    /// Rose crimson (`#f43f5e`).
    Rose,
}

impl AccentTheme {
    /// All supported accent swatches in display order.
    pub const ALL: [AccentTheme; 4] = [
        AccentTheme::Neutral,
        AccentTheme::Ocean,
        AccentTheme::Emerald,
        AccentTheme::Rose,
    ];

    /// Returns the `data-accent` attribute value.
    pub fn as_str(self) -> &'static str {
        match self {
            AccentTheme::Neutral => "neutral",
            AccentTheme::Ocean => "ocean",
            AccentTheme::Emerald => "emerald",
            AccentTheme::Rose => "rose",
        }
    }

    /// Human-readable swatch label.
    pub fn label(self) -> &'static str {
        match self {
            AccentTheme::Neutral => "Neutral",
            AccentTheme::Ocean => "Ocean",
            AccentTheme::Emerald => "Emerald",
            AccentTheme::Rose => "Rose",
        }
    }
}
