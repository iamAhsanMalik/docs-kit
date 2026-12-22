use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const PREVIEW_CSS: Asset = asset!("/assets/preview.css");

const INIT_CMD: &str =
    "curl -fsSL https://iamahsanmalik.github.io/docs-kit/init.sh | sh -s -- my-crate";
const AI_SKILL_CMD: &str =
    "curl -fsSL https://iamahsanmalik.github.io/docs-kit/SKILL.md -o SKILL.md";
const LLMS_TXT_URL: &str = "https://iamahsanmalik.github.io/docs-kit/llms.txt";

const INSTALL_CARGO: &str = r#"[dependencies]
dx-docs-kit = { git = "https://github.com/iamAhsanMalik/docs-kit" }"#;

const REUSABLE_CI_YML: &str = r#"name: Pages

on:
  push:
    branches: [main]
  workflow_dispatch:

permissions:
  contents: write

jobs:
  pages:
    uses: iamAhsanMalik/docs-kit/.github/workflows/reusable-pages.yml@main
    with:
      preview_dir: "preview""#;

const BRANDING_SNIPPET: &str = r#"DocsShell {
    brand_name: "my-crate",
    layout_mode: if is_home { ShellMode::Landing } else { ShellMode::Docs },
    page_title: Some("Overview — my-crate"),
    meta_description: Some("Fast Rust & Dioxus documentation."),
    favicon_href: Some("./favicon.svg"),
    logo: Some(rsx! { MyBrandLogo {} }),
    top_nav: TOP_NAV,
    announcement: Some(ANNOUNCEMENT),
    rail_promo: Some(RAIL_PROMO),
    footer: Some(rsx! { DocsFooter { .. } }),
    ..
}"#;

const PRELUDE_SNIPPET: &str = r#"use dx_docs_kit::prelude::{
    // Shell, branding & marketing
    DocsShell, ShellMode, TopNavItem, Announcement, RailPromo,
    NavEntry, TocEntry, SnapshotStat, VersionOption, LocaleOption, ShellLabels,
    // Landing, portfolio & footer
    LandingHero, MetricStrip, MetricItem, BuiltWithGrid, BuiltWithItem,
    DocsFooter, FooterColumn, FooterLink,
    // Hero, showcase & GPUI preview
    DocsHero, PreviewWindow, ShowcaseGrid, ShowcaseCard, ShowcaseItem,
    // Editorial docs & API tables
    DocHeader, Callout, CalloutKind, Steps, Step, CodeTabs, CodeTab,
    CopyCommand, CardGrid, FeatureCard, PropsTable, PropRow, PartsTable, PartRow, CodeBlock,
    // Theme
    ColorTheme, AccentTheme,
};"#;

const TOP_NAV: &[TopNavItem] = &[
    TopNavItem {
        id: "home",
        label: "Home",
        href: None,
        active_ids: &["home"],
    },
    TopNavItem {
        id: "overview",
        label: "Docs",
        href: None,
        active_ids: &[
            "overview",
            "installation",
            "branding",
            "css-isolation",
            "i18n-versions",
            "theming",
            "docs-shell",
            "preview-window",
            "doc-primitives",
            "api-tables",
        ],
    },
    TopNavItem {
        id: "showcase",
        label: "Showcase",
        href: None,
        active_ids: &["showcase"],
    },
    TopNavItem {
        id: "built-with",
        label: "Built With",
        href: None,
        active_ids: &["built-with"],
    },
    TopNavItem {
        id: "reference",
        label: "Reference",
        href: None,
        active_ids: &["reference", "accessibility"],
    },
];

const ANNOUNCEMENT: Announcement = Announcement {
    badge: Some("v0.2"),
    text: "Landing mode, custom branding, Built With portfolio, and 10-line reusable GitHub Pages CI are live.",
    link_label: Some("One-Click Setup →"),
    href: None,
    page_id: Some("installation"),
};

const RAIL_PROMO: RailPromo = RailPromo {
    eyebrow: "ECOSYSTEM",
    title: "Built on dioxus-ui",
    description: "80+ accessible, zero-eval Dioxus 0.8 primitives & styled components.",
    cta_label: "Explore dioxus-ui →",
    href: "https://iamahsanmalik.github.io/dioxus-ui/",
};

const LANDING_METRICS: &[MetricItem] = &[
    MetricItem {
        value: "0",
        label: "document::eval",
        detail: Some("Pure typed Rust & web-sys"),
    },
    MetricItem {
        value: "@layer",
        label: "Zero CSS Conflicts",
        detail: Some("+ @scope demo boundary"),
    },
    MetricItem {
        value: "WCAG AA",
        label: "Accessible by Default",
        detail: Some("Axe-core verified in CI"),
    },
    MetricItem {
        value: "1 Line",
        label: "Instant Adoption",
        detail: Some("init.sh + reusable Pages CI"),
    },
];

const BUILT_WITH_CATS: &[&str] = &["UI Library", "Data Viz", "Data Grid", "Tools"];

const BUILT_WITH_ITEMS: &[BuiltWithItem] = &[
    BuiltWithItem {
        name: "dioxus-ui",
        category: "UI Library",
        description: "80+ accessible compound UI primitives and Linear-styled components for Dioxus 0.8.",
        href: "https://iamahsanmalik.github.io/dioxus-ui/",
        repo_url: Some("https://github.com/iamAhsanMalik/dioxus-ui"),
        badge: Some("Foundation"),
    },
    BuiltWithItem {
        name: "dioxus-charts",
        category: "Data Viz",
        description: "15+ headless SVG & interactive chart primitives with synchronized crosshairs and maps.",
        href: "https://iamahsanmalik.github.io/dioxus-charts/",
        repo_url: Some("https://github.com/iamAhsanMalik/dioxus-charts"),
        badge: Some("Official"),
    },
    BuiltWithItem {
        name: "dioxus-grid",
        category: "Data Grid",
        description: "Headless, framework-agnostic data grid engine for Rust with a Dioxus renderer.",
        href: "https://iamahsanmalik.github.io/dioxus-grid/",
        repo_url: Some("https://github.com/iamAhsanMalik/dioxus-grid"),
        badge: Some("OSS"),
    },
    BuiltWithItem {
        name: "dx-docs-kit",
        category: "Tools",
        description: "Self-hosted documentation, landing page, and AI skill distribution powered by itself.",
        href: "https://iamahsanmalik.github.io/docs-kit/",
        repo_url: Some("https://github.com/iamAhsanMalik/docs-kit"),
        badge: Some("Meta"),
    },
];

const FOOTER_COLUMNS: &[FooterColumn] = &[
    FooterColumn {
        title: "Documentation",
        links: &[
            FooterLink { label: "Overview", href: None, page_id: Some("overview") },
            FooterLink { label: "One-Click Setup", href: None, page_id: Some("installation") },
            FooterLink { label: "Branding & Landing", href: None, page_id: Some("branding") },
            FooterLink { label: "Full API Reference", href: None, page_id: Some("reference") },
        ],
    },
    FooterColumn {
        title: "Components",
        links: &[
            FooterLink { label: "DocsShell", href: None, page_id: Some("docs-shell") },
            FooterLink { label: "PreviewWindow", href: None, page_id: Some("preview-window") },
            FooterLink { label: "Showcase Catalog", href: None, page_id: Some("showcase") },
            FooterLink { label: "Built With", href: None, page_id: Some("built-with") },
        ],
    },
    FooterColumn {
        title: "Ecosystem",
        links: &[
            FooterLink { label: "GitHub Repository ↗", href: Some("https://github.com/iamAhsanMalik/docs-kit"), page_id: None },
            FooterLink { label: "AI Skill (SKILL.md) ↗", href: Some("https://iamahsanmalik.github.io/docs-kit/SKILL.md"), page_id: None },
            FooterLink { label: "llms.txt ↗", href: Some("https://iamahsanmalik.github.io/docs-kit/llms.txt"), page_id: None },
            FooterLink { label: "dioxus-ui ↗", href: Some("https://iamahsanmalik.github.io/dioxus-ui/"), page_id: None },
        ],
    },
];

const VERSIONS: &[VersionOption] = &[
    VersionOption { id: "v0.2", label: "v0.2.0", badge: Some("Latest") },
    VersionOption { id: "v0.1", label: "v0.1.0", badge: Some("Stable") },
];

const LOCALES: &[LocaleOption] = &[
    LocaleOption { code: "en", label: "EN", native_label: "English", rtl: false },
    LocaleOption { code: "ur", label: "UR", native_label: "اردو", rtl: true },
    LocaleOption { code: "ar", label: "AR", native_label: "العربية", rtl: true },
    LocaleOption { code: "es", label: "ES", native_label: "Español", rtl: false },
    LocaleOption { code: "fr", label: "FR", native_label: "Français", rtl: false },
    LocaleOption { code: "de", label: "DE", native_label: "Deutsch", rtl: false },
];

const NAV_GROUPS: &[&str] = &["Getting Started", "Capabilities", "Components", "Reference"];

const NAV_ITEMS: &[NavEntry] = &[
    NavEntry { id: "overview", label: "Overview", group: "Getting Started", badge: None },
    NavEntry { id: "installation", label: "One-Click Setup", group: "Getting Started", badge: Some("init.sh") },
    NavEntry { id: "branding", label: "Branding & Landing", group: "Getting Started", badge: Some("New") },
    NavEntry { id: "css-isolation", label: "CSS Isolation", group: "Capabilities", badge: Some("0-Conflict") },
    NavEntry { id: "showcase", label: "Showcase Catalog", group: "Capabilities", badge: Some("6") },
    NavEntry { id: "built-with", label: "Built With", group: "Capabilities", badge: Some("4") },
    NavEntry { id: "i18n-versions", label: "Versions & i18n", group: "Capabilities", badge: Some("RTL") },
    NavEntry { id: "theming", label: "Theming & Tokens", group: "Capabilities", badge: Some("4") },
    NavEntry { id: "docs-shell", label: "DocsShell", group: "Components", badge: Some("3-Col") },
    NavEntry { id: "preview-window", label: "PreviewWindow", group: "Components", badge: Some("GPUI") },
    NavEntry { id: "doc-primitives", label: "Docs Primitives", group: "Components", badge: Some("New") },
    NavEntry { id: "api-tables", label: "Tables & Code", group: "Components", badge: None },
    NavEntry { id: "reference", label: "API Reference", group: "Reference", badge: Some("Full") },
    NavEntry { id: "accessibility", label: "Accessibility", group: "Reference", badge: Some("AA") },
];

const SHOWCASE_CATEGORIES: &[&str] = &["Layout", "Preview", "Docs", "Global"];

const SHOWCASE_ITEMS: &[ShowcaseItem] = &[
    ShowcaseItem {
        id: "branding",
        title: "Landing & Branding",
        category: "Layout",
        description: "Optional full-width LandingHero, custom SVG logo, favicon, dynamic titles, and DocsFooter.",
        badge: Some("New"),
    },
    ShowcaseItem {
        id: "docs-shell",
        title: "DocsShell",
        category: "Layout",
        description: "3-column Linear shell with custom top nav, right-rail promo card, ⌘K palette, and mobile sheets.",
        badge: Some("3-Col"),
    },
    ShowcaseItem {
        id: "preview-window",
        title: "PreviewWindow",
        category: "Preview",
        description: "GPUI frame with DEMO/CODE tabs, Desktop/Tablet/Mobile viewports, Copy & iframe sandbox.",
        badge: Some("GPUI"),
    },
    ShowcaseItem {
        id: "css-isolation",
        title: "Zero-Conflict CSS",
        category: "Preview",
        description: "@layer dx-kit.*, @scope donut boundary, opt-in Cargo features, and iframe mode.",
        badge: Some("@scope"),
    },
    ShowcaseItem {
        id: "doc-primitives",
        title: "Callout & Steps",
        category: "Docs",
        description: "Semantic callouts, vertical steppers, CodeTabs, and Copy-Markdown DocHeader.",
        badge: Some("LLM"),
    },
    ShowcaseItem {
        id: "i18n-versions",
        title: "Versions & RTL i18n",
        category: "Global",
        description: "Searchable Version & Language comboboxes on desktop and mobile with automatic dir=rtl.",
        badge: Some("RTL"),
    },
];

const SNAPSHOT_STATS: &[SnapshotStat] = &[
    SnapshotStat { label: "Dioxus", value: "0.8" },
    SnapshotStat { label: "CSS Layers", value: "@layer + @scope" },
    SnapshotStat { label: "document::eval", value: "0" },
    SnapshotStat { label: "WCAG", value: "2.1 AA" },
];

const CRATE_MODULES: &[PartRow] = &[
    PartRow { name: "dx_docs_kit::shell", role: "Layout & Chrome", desc: "DocsShell, ShellMode, TopNavItem, Announcement, RailPromo, NavEntry, TocEntry, SnapshotStat, VersionOption, LocaleOption, ShellLabels." },
    PartRow { name: "dx_docs_kit::landing", role: "Marketing & Portfolio", desc: "LandingHero, MetricStrip, MetricItem, BuiltWithGrid, BuiltWithItem, DocsFooter, FooterColumn, FooterLink." },
    PartRow { name: "dx_docs_kit::markdown", role: "Markdown IR", desc: "DocPage, DocBlock, MarkdownPage with .kit-prose typography and live component slots." },
    PartRow { name: "dx_docs_kit::hero", role: "Docs Banner", desc: "DocsHero editorial hero with eyebrow dot, CLI copy bar, and primary/secondary CTAs." },
    PartRow { name: "dx_docs_kit::window", role: "Live Preview", desc: "PreviewWindow with DEMO/CODE tabs, Desktop/Tablet/Mobile presets, @scope isolation, iframe_src, Copy, Reset, and edge-to-edge Fullscreen." },
    PartRow { name: "dx_docs_kit::showcase", role: "Catalog", desc: "ShowcaseGrid, ShowcaseCard, ShowcaseItem for category-filtered, searchable visual galleries." },
    PartRow { name: "dx_docs_kit::docs", role: "Editorial Primitives", desc: "DocHeader (Copy Markdown), Callout, CalloutKind, Steps, Step, CodeTabs, CodeTab, CopyCommand, CardGrid, FeatureCard." },
    PartRow { name: "dx_docs_kit::tables", role: "API Reference", desc: "PropsTable, PropRow, PartsTable, PartRow, and copyable CodeBlock." },
    PartRow { name: "dx_docs_kit::theme", role: "Theming", desc: "ColorTheme (Dark, Light) and AccentTheme (Ocean, Neutral, Emerald, Rose)." },
    PartRow { name: "dx_docs_kit::browser", role: "Typed WASM Helpers", desc: "Zero-eval web_sys utilities: copy_text, register_global_shortcuts, focus_selector, scroll_to_top, load/save_theme, load/save_accent." },
];

const CARGO_FEATURES: &[PropRow] = &[
    PropRow { name: "dioxus-ui-theme", ty: "default", default: "ON", desc: "Bundles dioxus-ui's dx-components-theme.css variables alongside layered kit-bridge.css." },
    PropRow { name: "default-features = false", ty: "minimal", default: "—", desc: "Loads only conflict-free layered kit-bridge.css (@layer dx-kit.*) for custom design systems." },
    PropRow { name: "tailwind", ty: "opt-in", default: "OFF", desc: "Optional Tailwind v4 utility sheet (kept off by default so consumer Tailwind builds never collide)." },
    PropRow { name: "legacy-css", ty: "opt-in", default: "OFF", desc: "Optional legacy main.css / linear-shell.css / hero.css stylesheets." },
];

const BROWSER_FNS: &[PartRow] = &[
    PartRow { name: "browser::copy_text(&str) -> bool", role: "Clipboard", desc: "Writes via navigator.clipboard.writeText with hidden <textarea> + execCommand fallback." },
    PartRow { name: "browser::register_global_shortcuts", role: "Keyboard", desc: "Attaches a global window keydown listener for Cmd/Ctrl+K and Escape with RAII cleanup." },
    PartRow { name: "browser::focus_selector(&str)", role: "Focus", desc: "Focuses the first DOM element matching a CSS selector when modals or comboboxes open." },
    PartRow { name: "browser::scroll_to_top()", role: "Navigation", desc: "Resets viewport scroll to (0, 0) on route change." },
    PartRow { name: "browser::load_theme / save_theme", role: "Persistence", desc: "Persists Dark/Light mode in localStorage and syncs html/body background & color-scheme." },
    PartRow { name: "browser::load_accent / save_accent", role: "Persistence", desc: "Persists AccentTheme in localStorage and syncs <html data-accent>." },
];

const SHELL_PROPS: &[PropRow] = &[
    PropRow { name: "layout_mode", ty: "ShellMode", default: "Docs", desc: "Switch between 3-column Docs and full-width Landing canvas." },
    PropRow { name: "brand_name", ty: "&'static str", default: "—", desc: "Product title shown in the top-left navbar." },
    PropRow { name: "logo", ty: "Option<Element>", default: "None", desc: "Custom inline SVG or <img> brand logo." },
    PropRow { name: "page_title", ty: "Option<&'static str>", default: "None", desc: "Dynamic browser <title> updated per route." },
    PropRow { name: "favicon_href", ty: "Option<&'static str>", default: "None", desc: "Custom favicon URL emitted via document::Link." },
    PropRow { name: "top_nav", ty: "&'static [TopNavItem]", default: "&[]", desc: "Custom top-bar pages (internal routes or external links)." },
    PropRow { name: "announcement", ty: "Option<Announcement>", default: "None", desc: "Dismissible top announcement bar above the sticky navbar." },
    PropRow { name: "rail_promo", ty: "Option<RailPromo>", default: "None", desc: "Tasteful right-rail sponsor / marketing card (also in mobile sheet)." },
    PropRow { name: "footer", ty: "Option<Element>", default: "None", desc: "Footer slot rendered in both Landing and Docs modes." },
    PropRow { name: "versions", ty: "&'static [VersionOption]", default: "&[]", desc: "Searchable Version combobox on desktop & mobile." },
    PropRow { name: "locales", ty: "&'static [LocaleOption]", default: "&[]", desc: "Searchable Language combobox with automatic LTR / RTL." },
];

const WINDOW_PROPS: &[PropRow] = &[
    PropRow { name: "title", ty: "&'static str", default: "—", desc: "Centered label in the GPUI window chrome bar." },
    PropRow { name: "code", ty: "&'static str", default: "—", desc: "Monospace Rust/RSX snippet shown in CODE tab and copied via Copy." },
    PropRow { name: "viewport_controls", ty: "bool", default: "true", desc: "Toggle Desktop (100%), Tablet (720px), and Mobile (390px) stage presets." },
    PropRow { name: "iframe_src", ty: "Option<&'static str>", default: "None", desc: "Render an external or routed demo inside a fully isolated <iframe>." },
    PropRow { name: "on_reset", ty: "Option<EventHandler<()>>", default: "None", desc: "Optional callback rendered as a Reset button in the chrome." },
];

const ISOLATION_LAYERS: &[PartRow] = &[
    PartRow { name: "@layer dx-kit.*", role: "Cascade Layer", desc: "All kit styles live inside dx-kit.reset / tokens / shell so unlayered demo CSS always wins." },
    PartRow { name: "@scope ... to ([data-dx-demo-boundary])", role: "Donut Scope", desc: "Element resets (button, ul, ol, a) stop hard at PreviewWindow's demo boundary." },
    PartRow { name: "default-features = false", role: "Cargo Features", desc: "Opt out of dioxus-ui-theme or opt into tailwind / legacy-css with zero stylesheet collisions." },
    PartRow { name: "iframe_src", role: "Hard Sandbox", desc: "Optional iframe mode in PreviewWindow for full-page demos with custom global CSS." },
];

const THEME_PARTS: &[PartRow] = &[
    PartRow { name: "--kit-radius-xs / sm / md / lg / xl", role: "Radius Scale", desc: "Unified 5px / 6px / 8px / 12px / 16px radii applied consistently across all surfaces & controls." },
    PartRow { name: "--kit-bg / --kit-surface-1..4", role: "Surfaces", desc: "Page canvas (#09090b dark / #ffffff light) and stepped card/panel surfaces." },
    PartRow { name: "--kit-border / --kit-border-strong", role: "Hairlines", desc: "1px structural hairlines for sidebar, rail, cards, and inputs." },
    PartRow { name: "--kit-accent / --kit-focus-ring", role: "Accent & Focus", desc: "Live accent (Ocean, Neutral, Emerald, Rose) and consistent rounded focus ring." },
    PartRow { name: "--kit-font-sans / --kit-font-mono", role: "Typography", desc: "Geist UI font and Geist Mono stack for CLI commands, badges, and API signatures." },
];

const TABLE_PARTS: &[PartRow] = &[
    PartRow { name: "PropsTable", role: "4-Column Grid", desc: "Scrollable Prop / Type / Default / Description API table." },
    PartRow { name: "PartsTable", role: "3-Column Grid", desc: "Anatomy, tokens, or enum variant reference table." },
    PartRow { name: "CodeBlock", role: "Code Card", desc: "Framed monospace snippet with filename header and Copy button." },
];

const SETUP_TABS: &[CodeTab] = &[
    CodeTab { label: "1-Line Scaffold", code: INIT_CMD },
    CodeTab { label: "AI Skill", code: AI_SKILL_CMD },
    CodeTab { label: "Cargo.toml", code: INSTALL_CARGO },
    CodeTab { label: "Reusable Pages CI", code: REUSABLE_CI_YML },
];

const WINDOW_DEMO_CODE: &str = r#"let mut count = use_signal(|| 3_i32);

PreviewWindow {
    title: "counter-preview.rs",
    code: WINDOW_DEMO_CODE,
    viewport_controls: true,
    on_reset: move |_| count.set(3),
    div { class: "preview-demo-box",
        span { "{count}" }
        button { onclick: move |_| count += 1, "+ Increment" }
    }
}"#;

const ISOLATION_DEMO_CODE: &str = r#"PreviewWindow {
    title: "unlayered-demo.rs",
    code: ISOLATION_DEMO_CODE,
    div { class: "hostile-demo-card",
        h4 { "Unlayered Consumer Demo" }
        ul {
            li { "Native disc bullets stay intact (donut @scope)" }
            li { "Custom button styles beat @layer dx-kit.*" }
        }
        button { class: "hostile-btn", "Demo Button" }
    }
}"#;

const DOC_PRIMITIVES_MD: &str = r#"# dx-docs-kit Setup

Run `curl -fsSL https://iamahsanmalik.github.io/docs-kit/init.sh | sh -s -- my-crate` to scaffold a complete landing + 3-column docs site with reusable GitHub Pages CI.
"#;

const REFERENCE_MD: &str = r#"# dx-docs-kit API Reference

- Modules: `shell`, `landing`, `markdown`, `hero`, `window`, `showcase`, `docs`, `tables`, `theme`, `browser`
- Features: `dioxus-ui-theme` (default), `tailwind` (opt-in), `legacy-css` (opt-in)
- CSS Tokens: `--kit-radius-xs..xl`, `--kit-bg`, `--kit-surface-1..4`, `--kit-border`, `--kit-accent`, `--kit-focus-ring`, `--kit-font-sans`, `--kit-font-mono`
"#;

fn labels_for(locale: &str) -> ShellLabels {
    match locale {
        "ur" => ShellLabels {
            nav_showcase: "شوکیس",
            nav_docs: "دستاویزات",
            nav_api: "حوالہ",
            search_trigger: "تلاش کریں...",
            sidebar_filter: "فلٹر...",
            palette_placeholder: "صفحہ، کمپوننٹ یا API تلاش کریں...",
            palette_empty: "کوئی صفحہ نہیں ملا۔",
            on_this_page: "اس صفحے پر",
            quick_install: "فوری انسٹال",
            library_snapshot: "لائبریری خلاصہ",
            ai_resources: "AI اور LLM",
            previous: "پچھلا",
            next: "اگلا",
            mobile_overview: "ہوم",
            mobile_browse: "براؤز",
            mobile_search: "تلاش",
            mobile_theme: "تھیم",
        },
        "ar" => ShellLabels {
            nav_showcase: "العرض",
            nav_docs: "التوثيق",
            nav_api: "المرجع",
            search_trigger: "ابحث في التوثيق...",
            sidebar_filter: "تصفية...",
            palette_placeholder: "انتقل إلى دليل أو مكون أو API...",
            palette_empty: "لا توجد نتائج مطابقة.",
            on_this_page: "في هذه الصفحة",
            quick_install: "تثبيت سريع",
            library_snapshot: "ملخص المكتبة",
            ai_resources: "الذكاء الاصطناعي",
            previous: "السابق",
            next: "التالي",
            mobile_overview: "الرئيسية",
            mobile_browse: "تصفح",
            mobile_search: "بحث",
            mobile_theme: "المظهر",
        },
        "es" => ShellLabels {
            nav_showcase: "Vitrina",
            nav_docs: "Guías",
            nav_api: "Referencia",
            search_trigger: "Buscar docs...",
            sidebar_filter: "Filtrar...",
            palette_placeholder: "Ir a guía, componente o API...",
            palette_empty: "Sin resultados.",
            on_this_page: "EN ESTA PÁGINA",
            quick_install: "INSTALACIÓN",
            library_snapshot: "RESUMEN",
            ai_resources: "AI Y LLM",
            previous: "Anterior",
            next: "Siguiente",
            mobile_overview: "Inicio",
            mobile_browse: "Explorar",
            mobile_search: "Buscar",
            mobile_theme: "Tema",
        },
        "fr" => ShellLabels {
            nav_showcase: "Vitrine",
            nav_docs: "Guides",
            nav_api: "Référence",
            search_trigger: "Rechercher...",
            sidebar_filter: "Filtrer...",
            palette_placeholder: "Aller au guide, composant ou API...",
            palette_empty: "Aucun résultat.",
            on_this_page: "SUR CETTE PAGE",
            quick_install: "INSTALLATION",
            library_snapshot: "APERÇU",
            ai_resources: "IA & LLM",
            previous: "Précédent",
            next: "Suivant",
            mobile_overview: "Accueil",
            mobile_browse: "Parcourir",
            mobile_search: "Chercher",
            mobile_theme: "Thème",
        },
        "de" => ShellLabels {
            nav_showcase: "Showcase",
            nav_docs: "Doku",
            nav_api: "Referenz",
            search_trigger: "Doku suchen...",
            sidebar_filter: "Filtern...",
            palette_placeholder: "Zu Guide, Komponente oder API...",
            palette_empty: "Keine Treffer.",
            on_this_page: "AUF DIESER SEITE",
            quick_install: "SCHNELLSTART",
            library_snapshot: "ÜBERSICHT",
            ai_resources: "KI & LLM",
            previous: "Zurück",
            next: "Weiter",
            mobile_overview: "Start",
            mobile_browse: "Menü",
            mobile_search: "Suche",
            mobile_theme: "Design",
        },
        _ => ShellLabels {
            mobile_overview: "Home",
            ..ShellLabels::default()
        },
    }
}

fn landing_copy_for(locale: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    match locale {
        "ur" => (
            "Dioxus 0.8 · لینڈنگ + دستاویزات + زیرو CSS ٹکراؤ",
            "رسٹ اور Dioxus کے لیے مکمل ڈاکس انجن۔",
            "اپنی لائبریری، پروگرامنگ لینگویج، یا پورٹ فولیو کے لیے لینڈنگ پیج، تھری کالم ڈاکس، ملٹی ورژن، اردو RTL، اور 10-لائن GitHub Pages CI۔",
            "دستاویزات پڑھیں ←",
        ),
        "ar" => (
            "Dioxus 0.8 · صفحة هبوط + توثيق + عزل CSS",
            "محرك توثيق متكامل لمشاريع Rust و Dioxus.",
            "صفحة هبوط اختيارية، توثيق بثلاثة أعمدة، مبدّل إصدارات ولغات قابل للبحث، ودعم RTL كامل.",
            "اقرأ التوثيق ←",
        ),
        "es" => (
            "Dioxus 0.8 · Landing + Docs + CSS Aislado",
            "Documentación de primer nivel para Rust y Dioxus.",
            "Página de inicio opcional, docs en 3 columnas, branding completo, multi-versión, i18n/RTL y CI reutilizable.",
            "Leer Documentación →",
        ),
        _ => (
            "Dioxus 0.8 · Landing + Docs + Zero-Conflict CSS",
            "Ship top-notch docs & landing pages in Rust.",
            "One drop-in Dioxus crate for libraries, languages, and frameworks: optional marketing hero, 3-column Linear docs, custom branding, Built With portfolio, searchable version/RTL comboboxes, and 10-line GitHub Pages CI.",
            "Read the Docs →",
        ),
    }
}

fn page_title_for(page: &str) -> &'static str {
    match page {
        "home" => "dx-docs-kit — Documentation & Landing Engine for Dioxus 0.8",
        "overview" => "Overview — dx-docs-kit",
        "installation" => "One-Click Setup — dx-docs-kit",
        "branding" => "Branding & Landing — dx-docs-kit",
        "css-isolation" => "CSS Isolation — dx-docs-kit",
        "showcase" => "Showcase Catalog — dx-docs-kit",
        "built-with" => "Built With — dx-docs-kit",
        "i18n-versions" => "Versions & i18n — dx-docs-kit",
        "theming" => "Theming & Tokens — dx-docs-kit",
        "docs-shell" => "DocsShell — dx-docs-kit",
        "preview-window" => "PreviewWindow — dx-docs-kit",
        "doc-primitives" => "Docs Primitives — dx-docs-kit",
        "api-tables" => "Tables & Code — dx-docs-kit",
        "reference" => "API Reference — dx-docs-kit",
        _ => "Accessibility — dx-docs-kit",
    }
}

fn toc_for(page: &str) -> &'static [TocEntry] {
    match page {
        "overview" => &[
            TocEntry { id: "overview-hero", label: "Overview" },
            TocEntry { id: "architecture", label: "Capabilities" },
            TocEntry { id: "live-preview", label: "Live Preview" },
        ],
        "installation" => &[
            TocEntry { id: "one-click-setup", label: "One-Click Setup" },
            TocEntry { id: "step-by-step", label: "3-Step Adoption" },
            TocEntry { id: "reusable-ci", label: "10-Line Pages CI" },
        ],
        "branding" => &[
            TocEntry { id: "branding-overview", label: "Full Branding Control" },
            TocEntry { id: "branding-code", label: "Configuration" },
        ],
        "css-isolation" => &[
            TocEntry { id: "isolation-overview", label: "Isolation Architecture" },
            TocEntry { id: "isolation-proof", label: "Live Hostile Demo" },
            TocEntry { id: "isolation-layers", label: "Guarantees & Features" },
        ],
        "showcase" => &[TocEntry { id: "showcase-catalog", label: "Interactive Catalog" }],
        "built-with" => &[TocEntry { id: "built-with-grid", label: "Built With Ecosystem" }],
        "i18n-versions" => &[
            TocEntry { id: "versions-i18n", label: "Live Controls" },
            TocEntry { id: "rtl-guide", label: "RTL & Localization" },
        ],
        "theming" => &[
            TocEntry { id: "accents", label: "Accent Presets" },
            TocEntry { id: "tokens", label: "CSS Tokens" },
        ],
        "docs-shell" => &[
            TocEntry { id: "shell-overview", label: "3-Column Shell" },
            TocEntry { id: "shell-props", label: "Props Reference" },
        ],
        "preview-window" => &[
            TocEntry { id: "window-demo", label: "Viewport Preview" },
            TocEntry { id: "window-props", label: "Props Reference" },
        ],
        "doc-primitives" => &[
            TocEntry { id: "primitives-header", label: "DocHeader & Callouts" },
            TocEntry { id: "primitives-tabs", label: "CodeTabs & Steps" },
        ],
        "api-tables" => &[
            TocEntry { id: "table-components", label: "Components" },
            TocEntry { id: "code-card-demo", label: "CodeBlock" },
        ],
        "reference" => &[
            TocEntry { id: "ref-modules", label: "Modules & Exports" },
            TocEntry { id: "ref-features", label: "Cargo Features" },
            TocEntry { id: "ref-tokens", label: "Design Tokens" },
            TocEntry { id: "ref-browser", label: "Browser Utilities" },
            TocEntry { id: "ref-prelude", label: "Prelude Import" },
        ],
        _ => &[
            TocEntry { id: "a11y-standards", label: "WCAG 2.1 AA" },
            TocEntry { id: "keyboard-nav", label: "Keyboard UX" },
        ],
    }
}

#[component]
fn BrandLogo() -> Element {
    rsx! {
        svg {
            width: "21",
            height: "21",
            view_box: "0 0 32 32",
            fill: "none",
            "aria-hidden": "true",
            rect { width: "32", height: "32", rx: "8", fill: "currentColor", fill_opacity: "0.10" }
            rect { x: "6", y: "17", width: "5", height: "9", rx: "1.5", fill: "#5e6ad2" }
            rect { x: "13.5", y: "11", width: "5", height: "15", rx: "1.5", fill: "#38bdf8" }
            rect { x: "21", y: "6", width: "5", height: "20", rx: "1.5", fill: "#10b981" }
        }
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut active_page = use_signal(|| "home");
    let mut active_version = use_signal(|| "v0.2");
    let mut active_locale = use_signal(|| "en");
    let mut counter = use_signal(|| 3_i32);
    let mut demo_clicks = use_signal(|| 0_u32);

    let current = *active_page.read();
    let cur_ver = *active_version.read();
    let cur_loc = *active_locale.read();
    let toc = toc_for(current);
    let mode = if current == "home" {
        ShellMode::Landing
    } else {
        ShellMode::Docs
    };
    let (hero_sub, hero_title, hero_summary, hero_cta) = landing_copy_for(cur_loc);

    rsx! {
        document::Stylesheet { href: PREVIEW_CSS }

        DocsShell {
            brand_name: "dx-docs-kit",
            version: cur_ver,
            layout_mode: mode,
            page_title: Some(page_title_for(current)),
            meta_description: Some("Conflict-free Linear/Geist documentation & landing engine for Rust and Dioxus 0.8."),
            favicon_href: Some("./favicon.svg"),
            logo: Some(rsx! { BrandLogo {} }),
            top_nav: TOP_NAV,
            announcement: Some(ANNOUNCEMENT),
            versions: VERSIONS,
            active_version: Some(cur_ver),
            on_version_change: move |v| active_version.set(v),
            locales: LOCALES,
            active_locale: Some(cur_loc),
            on_locale_change: move |c| active_locale.set(c),
            labels: Some(labels_for(cur_loc)),
            github_url: "https://github.com/iamAhsanMalik/docs-kit",
            quick_install: "cargo add dx-docs-kit",
            ai_skill_cmd: Some(AI_SKILL_CMD),
            llms_txt_url: Some(LLMS_TXT_URL),
            rail_promo: Some(RAIL_PROMO),
            nav_groups: NAV_GROUPS,
            nav_items: NAV_ITEMS,
            active_id: current,
            on_select: move |id| active_page.set(id),
            toc_items: toc,
            snapshot_stats: SNAPSHOT_STATS,
            footer: Some(rsx! {
                DocsFooter {
                    brand_name: "dx-docs-kit",
                    tagline: "Conflict-free Linear/Vercel Geist documentation & landing engine for Rust and Dioxus 0.8.",
                    columns: FOOTER_COLUMNS,
                    copyright: "MIT OR Apache-2.0 · Built with dx-docs-kit",
                    logo: Some(rsx! { BrandLogo {} }),
                    on_select: move |id| active_page.set(id),
                }
            }),

            match current {
                "home" => rsx! {
                    LandingHero {
                        eyebrow: Some(hero_sub),
                        title: hero_title,
                        description: hero_summary,
                        command: Some(INIT_CMD),
                        primary_label: hero_cta,
                        on_primary: move |_| active_page.set("overview"),
                        secondary_label: Some("API Reference"),
                        on_secondary: move |_| active_page.set("reference"),
                        preview: Some(rsx! {
                            PreviewWindow {
                                title: "live-preview.rs",
                                code: WINDOW_DEMO_CODE,
                                viewport_controls: false,
                                on_reset: move |_| counter.set(3),
                                div { class: "preview-demo-box",
                                    div { class: "preview-metric-pill",
                                        span { class: "preview-metric-value", "{counter}" }
                                        span { class: "preview-metric-label", "active items" }
                                    }
                                    div { class: "preview-btn-row",
                                        button {
                                            r#type: "button",
                                            class: "kit-pill-btn",
                                            onclick: move |_| counter -= 1,
                                            "- Decrement"
                                        }
                                        button {
                                            r#type: "button",
                                            class: "dx-btn-primary",
                                            onclick: move |_| counter += 1,
                                            "+ Increment"
                                        }
                                    }
                                }
                            }
                        }),
                    }

                    MetricStrip { items: LANDING_METRICS }

                    section { class: "dx-doc-section",
                        h2 { "Designed for Any Rust or Dioxus Project" }
                        p { "Whether you are documenting a programming language, a UI library, a CLI, or a portfolio of apps, dx-docs-kit adapts cleanly without fighting your styles." }
                        div { class: "kit-bento-grid",
                            FeatureCard {
                                eyebrow: "Zero-Conflict CSS",
                                title: "@layer + @scope Demo Isolation",
                                description: "Every kit rule lives in @layer dx-kit.* and resets stop at [data-dx-demo-boundary] so existing demos stay untouched.",
                                on_click: move |_| active_page.set("css-isolation"),
                            }
                            FeatureCard {
                                eyebrow: "Full Branding",
                                title: "Logo, Favicon, Titles & Sponsors",
                                description: "Swap your SVG logo, favicon, dynamic browser titles, top-bar links, announcement bar, right-rail promo, and footer.",
                                on_click: move |_| active_page.set("branding"),
                            }
                            FeatureCard {
                                eyebrow: "Global UX",
                                title: "Searchable Versions & RTL Locales",
                                description: "Keyboard-first comboboxes on desktop and searchable drill-down sub-sheets on mobile with native dir=rtl.",
                                on_click: move |_| active_page.set("i18n-versions"),
                            }
                            FeatureCard {
                                eyebrow: "GPUI Previews",
                                title: "Live Viewport & Code Sandbox",
                                description: "Desktop, Tablet, and Mobile preview presets, DEMO/CODE tabs, Copy, Reset, iframe sandboxing, and edge-to-edge fullscreen.",
                                on_click: move |_| active_page.set("preview-window"),
                            }
                            FeatureCard {
                                eyebrow: "Markdown-First IR",
                                title: "Typed Prose & Component Slots",
                                description: "Styled .kit-prose typography, Dark/Light syntax highlight tokens, and zero-bloat host-side Markdown compilation.",
                                on_click: move |_| active_page.set("reference"),
                            }
                            FeatureCard {
                                eyebrow: "30-Second Setup",
                                title: "init.sh + Reusable Pages CI",
                                description: "Scaffold a full docs site in one command and deploy via a 10-line reusable GitHub Actions workflow.",
                                on_click: move |_| active_page.set("installation"),
                            }
                        }
                    }

                    section { class: "dx-doc-section",
                        h2 { "Go Live in 30 Seconds" }
                        p { "Scaffold a complete Landing + 3-column Docs site with reusable GitHub Pages CI, or hand SKILL.md directly to your AI coding assistant." }
                        div { class: "kit-quickstart-split",
                            Steps {
                                Step { number: "1", title: "Scaffold with one command",
                                    p { "Creates preview/, optimized WASM release profile, favicon.svg, and a starter Landing + Docs app." }
                                }
                                Step { number: "2", title: "Customize branding & pages",
                                    p { "Pass your logo, top_nav, versions, locales, rail_promo, and footer directly to DocsShell." }
                                }
                                Step { number: "3", title: "Push to main",
                                    p { "The 10-line reusable GitHub Pages workflow builds and publishes automatically." }
                                }
                            }
                            CodeTabs { tabs: SETUP_TABS }
                        }
                    }

                    section { class: "dx-doc-section",
                        h2 { "Built With dx-docs-kit & dioxus-ui" }
                        p { "Showcase apps, component libraries, and tools powered by your ecosystem right on the landing page or a dedicated Built With route." }
                        BuiltWithGrid {
                            categories: BUILT_WITH_CATS,
                            items: BUILT_WITH_ITEMS,
                        }
                    }
                },
                "reference" => rsx! {
                    section { id: "ref-modules", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Complete Reference",
                            badge: Some(cur_ver),
                            title: "API & Design System Reference",
                            description: "Everything exported by dx-docs-kit in one place: crate modules, Cargo features, unified CSS tokens, typed WASM browser helpers, and copy-paste prelude imports.",
                            markdown: Some(REFERENCE_MD),
                        }
                        h2 { "Crate Modules" }
                        PartsTable { rows: CRATE_MODULES }
                    }
                    section { id: "ref-features", class: "dx-doc-section",
                        h2 { "Cargo Features" }
                        PropsTable { rows: CARGO_FEATURES }
                    }
                    section { id: "ref-tokens", class: "dx-doc-section",
                        h2 { "Unified CSS Design Tokens" }
                        PartsTable { rows: THEME_PARTS }
                    }
                    section { id: "ref-browser", class: "dx-doc-section",
                        h2 { "Browser Utilities (Zero eval)" }
                        PartsTable { rows: BROWSER_FNS }
                    }
                    section { id: "ref-prelude", class: "dx-doc-section",
                        h2 { "Prelude Imports" }
                        CodeBlock { title: "src/main.rs", code: PRELUDE_SNIPPET }
                    }
                },
                "installation" => rsx! {
                    section { id: "one-click-setup", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Getting Started",
                            badge: Some(cur_ver),
                            title: "One-Click Setup & Reusable CI",
                            description: "Scaffold a complete Landing + Docs site in one command, or hand SKILL.md directly to your AI coding assistant.",
                            markdown: Some(DOC_PRIMITIVES_MD),
                        }
                        CodeTabs { tabs: SETUP_TABS }
                    }
                    section { id: "step-by-step", class: "dx-doc-section",
                        h2 { "Adopt in 3 Steps" }
                        Steps {
                            Step { number: "1", title: "Run the one-command scaffolder",
                                p { "Generates preview/Cargo.toml, Dioxus.toml, index.html, favicon.svg, starter main.rs (Landing + Docs), and .github/workflows/pages.yml." }
                                CopyCommand { command: INIT_CMD }
                            }
                            Step { number: "2", title: "Customize branding & pages",
                                p { "Pass your logo, favicon_href, page_title, top_nav, rail_promo, and footer to DocsShell." }
                            }
                            Step { number: "3", title: "Push to main — deploy automatically",
                                p { "The generated workflow calls iamAhsanMalik/docs-kit/.github/workflows/reusable-pages.yml@main so you never maintain CI boilerplate." }
                            }
                        }
                    }
                    section { id: "reusable-ci", class: "dx-doc-section",
                        h2 { "10-Line GitHub Pages Workflow" }
                        CodeBlock { title: ".github/workflows/pages.yml", code: REUSABLE_CI_YML }
                    }
                },
                "branding" => rsx! {
                    section { id: "branding-overview", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Branding & Layout",
                            badge: Some("Landing + Docs"),
                            title: "Branding, Landing Mode & Monetization",
                            description: "Customize your logo, favicon, dynamic browser <title>, SEO meta description, top-bar pages, announcement banner, right-rail sponsor/promo card, and multi-column footer.",
                        }
                        CardGrid {
                            FeatureCard {
                                eyebrow: "Identity",
                                title: "Logo, Favicon & Dynamic Titles",
                                description: "Pass logo, favicon_href, page_title, and meta_description directly to DocsShell.",
                            }
                            FeatureCard {
                                eyebrow: "Monetization",
                                title: "Tasteful Right-Rail Promo",
                                description: "Use rail_promo or rail_extra for sponsors, newsletters, or ecosystem highlights without cluttering the prose.",
                            }
                        }
                    }
                    section { id: "branding-code", class: "dx-doc-section",
                        h2 { "Configuration" }
                        CodeBlock { title: "preview/src/main.rs", code: BRANDING_SNIPPET }
                    }
                },
                "built-with" => rsx! {
                    section { id: "built-with-grid", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Ecosystem",
                            badge: Some("Portfolio"),
                            title: "Built With",
                            description: "Highlight production apps, companion libraries, and community showcases built using your project.",
                        }
                        BuiltWithGrid {
                            categories: BUILT_WITH_CATS,
                            items: BUILT_WITH_ITEMS,
                        }
                    }
                },
                "css-isolation" => rsx! {
                    section { id: "isolation-overview", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Architecture",
                            badge: Some("@layer + @scope"),
                            title: "Zero-Conflict CSS Isolation",
                            description: "Your component demos never fight the documentation shell. dx-docs-kit wraps every stylesheet rule in @layer dx-kit.*, stops element resets at [data-dx-demo-boundary] via @scope, and gates Tailwind/legacy CSS behind opt-in Cargo features.",
                        }
                        Callout { kind: CalloutKind::Tip, title: Some("Unlayered Demo CSS Always Wins"),
                            "Per the CSS Cascade specification, any unlayered stylesheet in your demo automatically overrides @layer dx-kit.* — regardless of selector specificity."
                        }
                    }
                    section { id: "isolation-proof", class: "dx-doc-section",
                        h2 { "Live Hostile Demo Proof" }
                        p { "The card below uses unlayered demo styles with native list bullets and custom amber buttons inside PreviewWindow. None of dx-docs-kit's resets bleed in." }
                        PreviewWindow {
                            title: "unlayered-demo.rs",
                            code: ISOLATION_DEMO_CODE,
                            on_reset: move |_| demo_clicks.set(0),
                            div { class: "hostile-demo-card",
                                h4 { "Unlayered Consumer Demo" }
                                ul {
                                    li { "Native disc bullets stay intact inside [data-dx-demo-boundary]." }
                                    li { "Custom button border, fill, and padding beat @layer dx-kit.reset." }
                                    li { "Need total document isolation? Pass iframe_src to PreviewWindow." }
                                }
                                button {
                                    r#type: "button",
                                    class: "hostile-btn",
                                    onclick: move |_| demo_clicks += 1,
                                    "Demo Clicks: {demo_clicks}"
                                }
                            }
                        }
                    }
                    section { id: "isolation-layers", class: "dx-doc-section",
                        h2 { "Isolation Guarantees" }
                        PartsTable { rows: ISOLATION_LAYERS }
                    }
                },
                "showcase" => rsx! {
                    section { id: "showcase-catalog", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Showcase",
                            badge: Some("6 Modules"),
                            title: "Interactive Showcase Catalog",
                            description: "Filter components and capabilities by category or keyword. Click any card to jump directly to its live documentation.",
                        }
                        ShowcaseGrid {
                            categories: SHOWCASE_CATEGORIES,
                            items: SHOWCASE_ITEMS,
                            on_select: move |id| active_page.set(id),
                        }
                    }
                },
                "i18n-versions" => rsx! {
                    section { id: "versions-i18n", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Global Ready",
                            badge: Some("6 Locales · RTL"),
                            title: "Multi-Version & Multi-Language Support",
                            description: "Switch versions (v0.2.0 / v0.1.0) or 6 languages via searchable comboboxes on desktop and searchable drill-down sub-sheets on mobile.",
                        }
                        Callout { kind: CalloutKind::Info, title: Some("Active Runtime State"),
                            "Currently viewing version "
                            strong { "{cur_ver}" }
                            " in locale "
                            strong { "{cur_loc}" }
                            ". Selecting اردو or العربية automatically switches the root shell to dir=\"rtl\" and translates all chrome labels."
                        }
                        div { class: "preview-btn-row",
                            for ver in VERSIONS.iter() {
                                {
                                    let vid = ver.id;
                                    rsx! {
                                        button {
                                            key: "demo-ver-{vid}",
                                            r#type: "button",
                                            class: if cur_ver == vid { "dx-btn-primary" } else { "kit-pill-btn" },
                                            onclick: move |_| active_version.set(vid),
                                            "Version {ver.label}"
                                        }
                                    }
                                }
                            }
                            for loc in LOCALES.iter() {
                                {
                                    let code = loc.code;
                                    rsx! {
                                        button {
                                            key: "demo-loc-{code}",
                                            r#type: "button",
                                            class: if cur_loc == code { "dx-btn-primary" } else { "kit-pill-btn" },
                                            onclick: move |_| active_locale.set(code),
                                            "{loc.native_label} ({loc.label})"
                                        }
                                    }
                                }
                            }
                        }
                    }
                    section { id: "rtl-guide", class: "dx-doc-section",
                        h2 { "Logical CSS & Zero-Eval Direction" }
                        p { "All sidebar borders, active indicators, right-rail TOC markers, callout accents, and step rails use CSS logical properties (border-inline-start, inset-inline-start) so RTL locales mirror cleanly without separate stylesheets." }
                    }
                },
                "theming" => rsx! {
                    section { id: "accents", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Design System",
                            badge: Some("4 Accents"),
                            title: "Theming & Tokens",
                            description: "Switch between Dark and Light modes or toggle the 4 live accent presets in the top bar. Preferences persist automatically via localStorage with zero document::eval.",
                        }
                        div { class: "preview-swatch-grid",
                            div { class: "preview-swatch-card",
                                div { class: "preview-swatch-bar", style: "background: #5e6ad2;" }
                                span { class: "preview-swatch-name", "Ocean" }
                                span { class: "preview-swatch-hex", "#5e6ad2" }
                            }
                            div { class: "preview-swatch-card",
                                div { class: "preview-swatch-bar", style: "background: #a1a1aa;" }
                                span { class: "preview-swatch-name", "Neutral" }
                                span { class: "preview-swatch-hex", "#e4e4e7" }
                            }
                            div { class: "preview-swatch-card",
                                div { class: "preview-swatch-bar", style: "background: #10b981;" }
                                span { class: "preview-swatch-name", "Emerald" }
                                span { class: "preview-swatch-hex", "#10b981" }
                            }
                            div { class: "preview-swatch-card",
                                div { class: "preview-swatch-bar", style: "background: #f43f5e;" }
                                span { class: "preview-swatch-name", "Rose" }
                                span { class: "preview-swatch-hex", "#f43f5e" }
                            }
                        }
                    }
                    section { id: "tokens", class: "dx-doc-section",
                        h2 { "Core CSS Variables" }
                        PartsTable { rows: THEME_PARTS }
                    }
                },
                "docs-shell" => rsx! {
                    section { id: "shell-overview", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Component",
                            badge: Some("3-Column + Landing"),
                            title: "DocsShell",
                            description: "Full-width 3-column documentation layout with optional Landing mode, custom branding, searchable Version/Language comboboxes, right-rail promo card, and footer.",
                        }
                        Callout { kind: CalloutKind::Tip, title: Some("Try keyboard & rail controls"),
                            "Press ⌘K / Ctrl+K to open the Command Palette, use ↑/↓ + Enter to jump, or collapse the left sidebar into the 58px icon rail."
                        }
                    }
                    section { id: "shell-props", class: "dx-doc-section",
                        h2 { "Props" }
                        PropsTable { rows: SHELL_PROPS }
                    }
                },
                "preview-window" => rsx! {
                    section { id: "window-demo", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Component",
                            badge: Some("GPUI"),
                            title: "PreviewWindow",
                            description: "GPUI-inspired preview chrome with segmented DEMO / CODE tabs, Desktop / Tablet / Mobile viewport simulation, @scope CSS isolation, optional iframe_src sandbox, Copy, Reset, and edge-to-edge fullscreen.",
                        }
                        PreviewWindow {
                            title: "counter-preview.rs",
                            code: WINDOW_DEMO_CODE,
                            viewport_controls: true,
                            on_reset: move |_| counter.set(3),
                            div { class: "preview-demo-box",
                                div { class: "preview-metric-pill",
                                    span { class: "preview-metric-value", "{counter}" }
                                    span { class: "preview-metric-label", "active items" }
                                }
                                div { class: "preview-btn-row",
                                    button {
                                        r#type: "button",
                                        class: "kit-pill-btn",
                                        onclick: move |_| counter -= 1,
                                        "- Decrement"
                                    }
                                    button {
                                        r#type: "button",
                                        class: "dx-btn-primary",
                                        onclick: move |_| counter += 1,
                                        "+ Increment"
                                    }
                                }
                            }
                        }
                    }
                    section { id: "window-props", class: "dx-doc-section",
                        h2 { "Props" }
                        PropsTable { rows: WINDOW_PROPS }
                    }
                },
                "doc-primitives" => rsx! {
                    section { id: "primitives-header", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Documentation",
                            badge: Some("LLM Copy"),
                            title: "Docs Primitives",
                            description: "Purpose-built editorial components for technical guides: DocHeader with Copy-for-LLM, semantic Callouts, Steps, and CodeTabs.",
                            markdown: Some(DOC_PRIMITIVES_MD),
                        }
                        Callout { kind: CalloutKind::Tip, title: Some("Zero JavaScript Glue"),
                            "All clipboard copy actions use typed web-sys Clipboard API with automatic textarea fallback and 1.8s auto-reset."
                        }
                    }
                    section { id: "primitives-tabs", class: "dx-doc-section",
                        h2 { "CodeTabs" }
                        CodeTabs { tabs: SETUP_TABS }
                    }
                },
                "api-tables" => rsx! {
                    section { id: "table-components", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Components",
                            title: "Tables & Code Cards",
                            description: "Structured API documentation primitives with keyboard-focusable horizontal scroll regions, Geist Mono type chips, and built-in Copy buttons.",
                        }
                        PartsTable { rows: TABLE_PARTS }
                    }
                    section { id: "code-card-demo", class: "dx-doc-section",
                        h2 { "CodeBlock" }
                        CodeBlock { title: "Cargo.toml", code: INSTALL_CARGO }
                    }
                },
                "accessibility" => rsx! {
                    section { id: "a11y-standards", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Reference",
                            badge: Some("WCAG 2.1 AA"),
                            title: "Accessibility",
                            description: "Engineered for WCAG 2.1 AA contrast, predictable focus rings, semantic landmarks, and zero runtime script evaluation.",
                        }
                        CardGrid {
                            FeatureCard {
                                eyebrow: "Contrast",
                                title: "AA/AAA Verified Surfaces",
                                description: "High-contrast dark (#09090b) and light (#ffffff) palettes with tuned muted text tokens.",
                            }
                            FeatureCard {
                                eyebrow: "Zero Eval",
                                title: "Pure Reactive DOM",
                                description: "Theme, accent, comboboxes, search palette, and mobile sheets run strictly through Dioxus signals.",
                            }
                        }
                    }
                    section { id: "keyboard-nav", class: "dx-doc-section",
                        h2 { "Keyboard Shortcuts" }
                        PartsTable {
                            rows: &[
                                PartRow { name: "⌘K / Ctrl+K", role: "Global", desc: "Toggle the quick-jump Command Palette." },
                                PartRow { name: "↑ / ↓ + Enter", role: "Palette & Combobox", desc: "Navigate and select any page, version, or language." },
                                PartRow { name: "Escape", role: "Overlay", desc: "Close active modal, combobox, mobile sheet, or fullscreen preview." },
                            ]
                        }
                    }
                },
                _ => rsx! {
                    DocsHero {
                        subtitle: "Dioxus 0.8 · Zero-Conflict CSS · Multi-Version · RTL",
                        title: "Top-notch docs for Rust & Dioxus crates.",
                        summary: "A conflict-free Linear & Vercel Geist documentation engine with optional Landing mode, custom branding, Built With portfolio, @layer/@scope demo isolation, searchable version/RTL comboboxes, and 10-line GitHub Pages CI.",
                        command: INIT_CMD,
                        primary_label: "One-Click Setup",
                        on_primary: move |_| active_page.set("installation"),
                        secondary_label: Some("API Reference"),
                        on_secondary: move |_| active_page.set("reference"),
                    }

                    section { id: "architecture", class: "dx-doc-section",
                        h2 { "Everything a Modern Docs Site Needs" }
                        p { "Drop a single crate into your Dioxus 0.8 workspace to get landing pages, branding controls, conflict-free CSS isolation, multi-version docs, LTR/RTL localization, interactive showcase grids, and GPUI previews." }
                        CardGrid {
                            FeatureCard {
                                eyebrow: "Branding & Landing",
                                title: "Full Identity + Marketing Mode",
                                description: "Custom SVG logo, favicon, dynamic browser titles, announcement bar, right-rail promo card, and multi-column footer.",
                                on_click: move |_| active_page.set("branding"),
                            }
                            FeatureCard {
                                eyebrow: "Zero-Conflict CSS",
                                title: "@layer + @scope Demo Isolation",
                                description: "All shell CSS lives in @layer dx-kit.* and resets stop at [data-dx-demo-boundary] so existing demos never break.",
                                on_click: move |_| active_page.set("css-isolation"),
                            }
                            FeatureCard {
                                eyebrow: "Versions & i18n",
                                title: "Searchable Comboboxes + RTL",
                                description: "Searchable Version and Language comboboxes on desktop and mobile with logical CSS mirroring.",
                                on_click: move |_| active_page.set("i18n-versions"),
                            }
                            FeatureCard {
                                eyebrow: "Reference",
                                title: "Complete Crate API Reference",
                                description: "Modules, Cargo features, unified CSS tokens, browser utilities, and prelude imports in one page.",
                                on_click: move |_| active_page.set("reference"),
                            }
                        }
                    }

                    section { id: "live-preview", class: "dx-doc-section",
                        h2 { "Live PreviewWindow" }
                        p { "Test Desktop, Tablet, and Mobile widths, switch between DEMO and CODE, copy the snippet, or expand edge-to-edge." }
                        PreviewWindow {
                            title: "counter-preview.rs",
                            code: WINDOW_DEMO_CODE,
                            viewport_controls: true,
                            on_reset: move |_| counter.set(3),
                            div { class: "preview-demo-box",
                                div { class: "preview-metric-pill",
                                    span { class: "preview-metric-value", "{counter}" }
                                    span { class: "preview-metric-label", "active items" }
                                }
                                div { class: "preview-btn-row",
                                    button {
                                        r#type: "button",
                                        class: "kit-pill-btn",
                                        onclick: move |_| counter -= 1,
                                        "- Decrement"
                                    }
                                    button {
                                        r#type: "button",
                                        class: "dx-btn-primary",
                                        onclick: move |_| counter += 1,
                                        "+ Increment"
                                    }
                                }
                            }
                        }
                    }
                },
            }
        }
    }
}
