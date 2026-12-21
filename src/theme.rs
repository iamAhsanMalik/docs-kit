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
    /// Ocean indigo (`#5e6ad2`).
    #[default]
    Ocean,
    /// Neutral monochrome (`#e4e4e7` / `#18181b`).
    Neutral,
    /// Emerald green (`#10b981`).
    Emerald,
    /// Rose crimson (`#f43f5e`).
    Rose,
}

impl AccentTheme {
    /// Returns the `data-accent` attribute value.
    pub fn as_str(self) -> &'static str {
        match self {
            AccentTheme::Ocean => "ocean",
            AccentTheme::Neutral => "neutral",
            AccentTheme::Emerald => "emerald",
            AccentTheme::Rose => "rose",
        }
    }
}
