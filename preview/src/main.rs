use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

const PREVIEW_CSS: Asset = asset!("/assets/preview.css");

const AI_SKILL_CMD: &str =
    "curl -fsSL https://iamahsanmalik.github.io/docs-kit/SKILL.md -o SKILL.md";
const LLMS_TXT_URL: &str = "https://iamahsanmalik.github.io/docs-kit/llms.txt";

const INSTALL_CARGO: &str = r#"[dependencies]
dx-docs-kit = { git = "https://github.com/iamAhsanMalik/docs-kit" }"#;

const VERSIONS: &[VersionOption] = &[
    VersionOption {
        id: "v0.2",
        label: "v0.2.0",
        badge: Some("Latest"),
    },
    VersionOption {
        id: "v0.1",
        label: "v0.1.0",
        badge: Some("Stable"),
    },
];

const LOCALES: &[LocaleOption] = &[
    LocaleOption {
        code: "en",
        label: "EN",
        native_label: "English",
        rtl: false,
    },
    LocaleOption {
        code: "ur",
        label: "UR",
        native_label: "اردو",
        rtl: true,
    },
    LocaleOption {
        code: "ar",
        label: "AR",
        native_label: "العربية",
        rtl: true,
    },
    LocaleOption {
        code: "es",
        label: "ES",
        native_label: "Español",
        rtl: false,
    },
    LocaleOption {
        code: "fr",
        label: "FR",
        native_label: "Français",
        rtl: false,
    },
    LocaleOption {
        code: "de",
        label: "DE",
        native_label: "Deutsch",
        rtl: false,
    },
];

const NAV_GROUPS: &[&str] = &["Getting Started", "Capabilities", "Components", "Reference"];

const NAV_ITEMS: &[NavEntry] = &[
    NavEntry {
        id: "overview",
        label: "Overview",
        group: "Getting Started",
        badge: None,
    },
    NavEntry {
        id: "installation",
        label: "One-Click Setup",
        group: "Getting Started",
        badge: Some("AI"),
    },
    NavEntry {
        id: "css-isolation",
        label: "CSS Isolation",
        group: "Capabilities",
        badge: Some("0-Conflict"),
    },
    NavEntry {
        id: "showcase",
        label: "Showcase Catalog",
        group: "Capabilities",
        badge: Some("6"),
    },
    NavEntry {
        id: "i18n-versions",
        label: "Versions & i18n",
        group: "Capabilities",
        badge: Some("RTL"),
    },
    NavEntry {
        id: "theming",
        label: "Theming & Tokens",
        group: "Capabilities",
        badge: Some("4"),
    },
    NavEntry {
        id: "docs-shell",
        label: "DocsShell",
        group: "Components",
        badge: Some("3-Col"),
    },
    NavEntry {
        id: "preview-window",
        label: "PreviewWindow",
        group: "Components",
        badge: Some("GPUI"),
    },
    NavEntry {
        id: "doc-primitives",
        label: "Docs Primitives",
        group: "Components",
        badge: Some("New"),
    },
    NavEntry {
        id: "api-tables",
        label: "Tables & Code",
        group: "Components",
        badge: None,
    },
    NavEntry {
        id: "accessibility",
        label: "Accessibility",
        group: "Reference",
        badge: Some("AA"),
    },
];

const SHOWCASE_CATEGORIES: &[&str] = &["Layout", "Preview", "Docs", "Global"];

const SHOWCASE_ITEMS: &[ShowcaseItem] = &[
    ShowcaseItem {
        id: "docs-shell",
        title: "DocsShell",
        category: "Layout",
        description: "3-column Linear shell with collapsible icon rail, ⌘K palette, and mobile sheets.",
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
        badge: Some("New"),
    },
    ShowcaseItem {
        id: "i18n-versions",
        title: "Versions & RTL i18n",
        category: "Global",
        description: "Navbar version switcher, scalable mobile drill-down pickers, and automatic dir=rtl.",
        badge: Some("RTL"),
    },
    ShowcaseItem {
        id: "installation",
        title: "One-Click AI Skill",
        category: "Global",
        description: "Bundled SKILL.md and llms.txt so any developer or coding agent adopts it instantly.",
        badge: Some("AI"),
    },
];

const SNAPSHOT_STATS: &[SnapshotStat] = &[
    SnapshotStat {
        label: "Dioxus",
        value: "0.8",
    },
    SnapshotStat {
        label: "CSS Layers",
        value: "@layer + @scope",
    },
    SnapshotStat {
        label: "document::eval",
        value: "0",
    },
    SnapshotStat {
        label: "WCAG",
        value: "2.1 AA",
    },
];

const SHELL_PROPS: &[PropRow] = &[
    PropRow {
        name: "brand_name",
        ty: "&'static str",
        default: "—",
        desc: "Product title shown in the top-left navbar.",
    },
    PropRow {
        name: "version",
        ty: "&'static str",
        default: "—",
        desc: "Fallback version chip when `versions` is empty.",
    },
    PropRow {
        name: "versions",
        ty: "&'static [VersionOption]",
        default: "&[]",
        desc: "Interactive multi-version dropdown in navbar & scalable drill-down sheet on mobile.",
    },
    PropRow {
        name: "locales",
        ty: "&'static [LocaleOption]",
        default: "&[]",
        desc: "Interactive language switcher with searchable mobile sub-sheet and automatic LTR/RTL.",
    },
    PropRow {
        name: "labels",
        ty: "Option<ShellLabels>",
        default: "None",
        desc: "Localized chrome labels for search, right rail, pager, and mobile tabs.",
    },
    PropRow {
        name: "ai_skill_cmd",
        ty: "Option<&'static str>",
        default: "None",
        desc: "One-click AI skill install command shown in the right rail & mobile sheet.",
    },
    PropRow {
        name: "llms_txt_url",
        ty: "Option<&'static str>",
        default: "None",
        desc: "External link to llms.txt rendered in the right rail & mobile sheet.",
    },
    PropRow {
        name: "nav_groups",
        ty: "&'static [&'static str]",
        default: "—",
        desc: "Ordered sidebar category headings.",
    },
    PropRow {
        name: "nav_items",
        ty: "&'static [NavEntry]",
        default: "—",
        desc: "Sidebar entries, ⌘K Command Palette items, and footer pager order.",
    },
    PropRow {
        name: "active_id",
        ty: "&'static str",
        default: "—",
        desc: "Currently active page identifier.",
    },
    PropRow {
        name: "on_select",
        ty: "EventHandler<&'static str>",
        default: "—",
        desc: "Invoked on sidebar, topbar, pager, or ⌘K selection.",
    },
];

const WINDOW_PROPS: &[PropRow] = &[
    PropRow {
        name: "title",
        ty: "&'static str",
        default: "—",
        desc: "Centered label in the GPUI window chrome bar.",
    },
    PropRow {
        name: "code",
        ty: "&'static str",
        default: "—",
        desc: "Monospace Rust/RSX snippet shown in CODE tab and copied via Copy.",
    },
    PropRow {
        name: "viewport_controls",
        ty: "bool",
        default: "true",
        desc: "Toggle Desktop (100%), Tablet (720px), and Mobile (390px) stage presets.",
    },
    PropRow {
        name: "iframe_src",
        ty: "Option<&'static str>",
        default: "None",
        desc: "Render an external or routed demo inside a fully isolated <iframe>.",
    },
    PropRow {
        name: "iframe_height",
        ty: "&'static str",
        default: "\"360px\"",
        desc: "CSS height for the sandboxed iframe when `iframe_src` is set.",
    },
    PropRow {
        name: "on_reset",
        ty: "Option<EventHandler<()>>",
        default: "None",
        desc: "Optional callback rendered as a Reset button in the chrome.",
    },
    PropRow {
        name: "children",
        ty: "Element",
        default: "empty",
        desc: "Interactive live preview rendered inside the @scope-isolated DEMO stage.",
    },
];

const ISOLATION_LAYERS: &[PartRow] = &[
    PartRow {
        name: "@layer dx-kit.*",
        role: "Cascade Layer",
        desc: "All kit styles live inside dx-kit.reset / tokens / shell so unlayered demo CSS always wins.",
    },
    PartRow {
        name: "@scope ... to ([data-dx-demo-boundary])",
        role: "Donut Scope",
        desc: "Element resets (button, ul, ol, a) stop hard at PreviewWindow's demo boundary.",
    },
    PartRow {
        name: "default-features = false",
        role: "Cargo Features",
        desc: "Opt out of dioxus-ui-theme or opt into tailwind / legacy-css with zero stylesheet collisions.",
    },
    PartRow {
        name: "iframe_src",
        role: "Hard Sandbox",
        desc: "Optional iframe mode in PreviewWindow for full-page demos with custom global CSS.",
    },
];

const THEME_PARTS: &[PartRow] = &[
    PartRow {
        name: "--kit-bg",
        role: "Surface",
        desc: "Page canvas (#09090b dark / #ffffff light).",
    },
    PartRow {
        name: "--kit-surface-1",
        role: "Surface",
        desc: "Elevated card and panel background (#101013 / #fafafa).",
    },
    PartRow {
        name: "--kit-border",
        role: "Stroke",
        desc: "1px structural hairlines for sidebar, rail, and cards.",
    },
    PartRow {
        name: "--kit-accent",
        role: "Accent",
        desc: "Live accent switched via data-accent (Ocean, Neutral, Emerald, Rose).",
    },
    PartRow {
        name: "--kit-mono",
        role: "Typography",
        desc: "Geist Mono stack for CLI commands, badges, and API signatures.",
    },
];

const TABLE_PARTS: &[PartRow] = &[
    PartRow {
        name: "PropsTable",
        role: "4-Column Grid",
        desc: "Scrollable Prop / Type / Default / Description API table.",
    },
    PartRow {
        name: "PartsTable",
        role: "3-Column Grid",
        desc: "Anatomy, tokens, or enum variant reference table.",
    },
    PartRow {
        name: "CodeBlock",
        role: "Code Card",
        desc: "Framed monospace snippet with filename header and Copy button.",
    },
];

const SETUP_TABS: &[CodeTab] = &[
    CodeTab {
        label: "AI Skill (1-Click)",
        code: "curl -fsSL https://iamahsanmalik.github.io/docs-kit/SKILL.md -o SKILL.md",
    },
    CodeTab {
        label: "Cargo.toml",
        code: INSTALL_CARGO,
    },
    CodeTab {
        label: "Minimal (No Theme)",
        code: "[dependencies]\ndx-docs-kit = { git = \"https://github.com/iamAhsanMalik/docs-kit\", default-features = false }",
    },
    CodeTab {
        label: "Dioxus.toml",
        code: "[application]\nname = \"my-docs\"\n\n[web.app]\ntitle = \"my-crate — Documentation\"",
    },
];

const QUICKSTART_RS: &str = r#"use dioxus::prelude::*;
use dx_docs_kit::prelude::*;

#[component]
fn App() -> Element {
    let mut page = use_signal(|| "overview");
    let mut ver = use_signal(|| "v0.2");
    let mut loc = use_signal(|| "en");

    rsx! {
        DocsShell {
            brand_name: "my-crate",
            version: *ver.read(),
            versions: VERSIONS,
            active_version: Some(*ver.read()),
            on_version_change: move |v| ver.set(v),
            locales: LOCALES,
            active_locale: Some(*loc.read()),
            on_locale_change: move |c| loc.set(c),
            github_url: "https://github.com/iamAhsanMalik/docs-kit",
            quick_install: "cargo add my-crate",
            ai_skill_cmd: Some("curl -fsSL https://iamahsanmalik.github.io/docs-kit/SKILL.md -o SKILL.md"),
            llms_txt_url: Some("https://iamahsanmalik.github.io/docs-kit/llms.txt"),
            nav_groups: &["Guide"],
            nav_items: &[NavEntry { id: "overview", label: "Overview", group: "Guide", badge: None }],
            active_id: *page.read(),
            on_select: move |id| page.set(id),
            toc_items: &[TocEntry { id: "overview-hero", label: "Overview" }],
            snapshot_stats: &[SnapshotStat { label: "Dioxus", value: "0.8" }],
            DocsHero {
                subtitle: "Dioxus 0.8 · Zero eval",
                title: "Ship crisp documentation fast.",
                summary: "Multi-version, i18n/RTL, showcase catalog, and GPUI live previews.",
                command: "cargo add my-crate",
                primary_label: "Get Started",
                on_primary: move |_| page.set("overview"),
            }
        }
    }
}"#;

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

const DOC_PRIMITIVES_MD: &str = r#"# Documentation Primitives

`dx-docs-kit` ships `DocHeader`, `Callout`, `Steps`, `Step`, `CodeTabs`, `CopyCommand`, `CardGrid`, and `FeatureCard` out of the box with zero `document::eval` and conflict-free `@layer dx-kit.*` + `@scope` CSS isolation.
"#;

fn labels_for(locale: &str) -> ShellLabels {
    match locale {
        "ur" => ShellLabels {
            nav_showcase: "شوکیس",
            nav_docs: "دستاویزات",
            nav_api: "اے پی آئی",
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
            mobile_overview: "جائزہ",
            mobile_browse: "براؤز",
            mobile_search: "تلاش",
            mobile_theme: "تھیم",
        },
        "ar" => ShellLabels {
            nav_showcase: "العرض",
            nav_docs: "التوثيق",
            nav_api: "الواجهة",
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
            mobile_overview: "نظرة عامة",
            mobile_browse: "تصفح",
            mobile_search: "بحث",
            mobile_theme: "المظهر",
        },
        "es" => ShellLabels {
            nav_showcase: "Vitrina",
            nav_docs: "Guías",
            nav_api: "API",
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
            nav_api: "API",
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
            nav_api: "API",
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
        _ => ShellLabels::default(),
    }
}

fn hero_copy_for(locale: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    match locale {
        "ur" => (
            "Dioxus 0.8 · ملٹی ورژن، RTL اور زیرو CSS ٹکراؤ",
            "رسٹ اور Dioxus کے لیے بہترین دستاویزات۔",
            "تھری کالم Linear شیل، @layer + @scope CSS آئسولیشن، ملٹی ورژن سوئچر، اردو RTL سپورٹ، انٹرایکٹو شوکیس، اور ون کلک AI Skill۔",
            "شروع کریں",
        ),
        "ar" => (
            "Dioxus 0.8 · متعدد الإصدارات ودعم RTL",
            "توثيق احترافي لمشاريع Rust و Dioxus.",
            "واجهة Linear بثلاثة أعمدة، عزل CSS عبر @layer و @scope، مبدّل إصدارات ولغات قابل للبحث على الجوال، ومعاينات GPUI حية.",
            "ابدأ الآن",
        ),
        "es" => (
            "Dioxus 0.8 · Multi-versión, i18n y CSS aislado",
            "Documentación de primer nivel para Rust y Dioxus.",
            "Shell Linear de 3 columnas con aislamiento @layer/@scope, selector de versiones, i18n/RTL, catálogo interactivo y skill AI en un clic.",
            "Empezar",
        ),
        "fr" => (
            "Dioxus 0.8 · Multi-versions, i18n & CSS isolé",
            "Documentation haut de gamme pour Rust & Dioxus.",
            "Shell Linear 3 colonnes avec isolation @layer/@scope, sélecteurs mobiles évolutifs, aperçus GPUI et skill IA en un clic.",
            "Démarrer",
        ),
        "de" => (
            "Dioxus 0.8 · Multi-Version, i18n & isoliertes CSS",
            "Erstklassige Doku für Rust- & Dioxus-Crates.",
            "3-Spalten-Linear-Shell mit @layer/@scope CSS-Isolation, skalierbaren Mobile-Sheets, GPUI-Vorschau und 1-Klick-AI-Skill.",
            "Loslegen",
        ),
        _ => (
            "Dioxus 0.8 · Zero-Conflict CSS · Multi-Version · RTL",
            "Top-notch docs for Rust & Dioxus crates.",
            "A conflict-free Linear & Vercel Geist documentation engine with @layer/@scope demo isolation, multi-version switching, LTR/RTL locales, showcase catalog, GPUI viewport previews, and one-click AI skill adoption.",
            "One-Click Setup",
        ),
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
            TocEntry { id: "minimal-app", label: "Full Shell Example" },
        ],
        "css-isolation" => &[
            TocEntry { id: "isolation-overview", label: "Isolation Architecture" },
            TocEntry { id: "isolation-proof", label: "Live Hostile Demo" },
            TocEntry { id: "isolation-layers", label: "Guarantees & Features" },
        ],
        "showcase" => &[
            TocEntry { id: "showcase-catalog", label: "Interactive Catalog" },
        ],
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
        _ => &[
            TocEntry { id: "a11y-standards", label: "WCAG 2.1 AA" },
            TocEntry { id: "keyboard-nav", label: "Keyboard UX" },
        ],
    }
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut active_page = use_signal(|| "overview");
    let mut active_version = use_signal(|| "v0.2");
    let mut active_locale = use_signal(|| "en");
    let mut counter = use_signal(|| 3_i32);
    let mut demo_clicks = use_signal(|| 0_u32);

    let current = *active_page.read();
    let cur_ver = *active_version.read();
    let cur_loc = *active_locale.read();
    let toc = toc_for(current);
    let (hero_sub, hero_title, hero_summary, hero_cta) = hero_copy_for(cur_loc);

    rsx! {
        document::Stylesheet { href: PREVIEW_CSS }

        DocsShell {
            brand_name: "dx-docs-kit",
            version: cur_ver,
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
            nav_groups: NAV_GROUPS,
            nav_items: NAV_ITEMS,
            active_id: current,
            on_select: move |id| active_page.set(id),
            toc_items: toc,
            snapshot_stats: SNAPSHOT_STATS,

            match current {
                "installation" => rsx! {
                    section { id: "one-click-setup", class: "dx-doc-section",
                        DocHeader {
                            eyebrow: "Getting Started",
                            badge: Some(cur_ver),
                            title: "One-Click Setup & AI Skill",
                            description: "Drop dx-docs-kit into any Dioxus 0.8 repository manually or hand SKILL.md directly to your AI coding assistant.",
                            markdown: Some(DOC_PRIMITIVES_MD),
                        }
                        CodeTabs { tabs: SETUP_TABS }
                    }
                    section { id: "step-by-step", class: "dx-doc-section",
                        h2 { "Adopt in 3 Steps" }
                        Steps {
                            Step { number: "1", title: "Install the AI Skill or Cargo dependency",
                                p { "Run this command in your repo root so Claude Code, Cursor, or Gemini CLI knows every component and GitHub Pages workflow automatically." }
                                CopyCommand { command: AI_SKILL_CMD }
                            }
                            Step { number: "2", title: "Wrap your docs in DocsShell",
                                p { "Pass your nav_items, optional versions/locales arrays, and ai_skill_cmd for instant 3-column navigation and mobile bottom sheets." }
                            }
                            Step { number: "3", title: "Publish to GitHub Pages",
                                p { "Push to main — the bundled GitHub Actions workflow verifies all Cargo features, runs cached Playwright tests, builds WASM via dx bundle --web --release, and deploys to gh-pages." }
                            }
                        }
                    }
                    section { id: "minimal-app", class: "dx-doc-section",
                        h2 { "Full Shell Example" }
                        CodeBlock { title: "preview/src/main.rs", code: QUICKSTART_RS }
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
                            description: "Switch versions (v0.2.0 / v0.1.0) or 6 languages (English, اردو, العربية, Español, Français, Deutsch). On mobile, Version and Language drill down into dedicated searchable sub-sheets.",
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
                            badge: Some("3-Column"),
                            title: "DocsShell",
                            description: "Full-width 3-column layout with a 256px collapsible sidebar (58px icon rail), centered 960px editorial stage, and 244px contextual right rail.",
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
                            description: "GPUI-inspired preview chrome with segmented DEMO / CODE tabs, Desktop / Tablet / Mobile viewport simulation, @scope CSS isolation, optional iframe_src sandbox, Copy, Reset, and Escape fullscreen zoom.",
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
                        Callout { kind: CalloutKind::Warning, title: Some("Dioxus 0.8 Pin"),
                            "Pin the same Dioxus 0.8-alpha.4 rev across your workspace to avoid duplicate dioxus-core versions."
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
                                description: "Theme, accent, version/locale dropdowns, search palette, and mobile sheets run strictly through Dioxus signals.",
                            }
                        }
                    }
                    section { id: "keyboard-nav", class: "dx-doc-section",
                        h2 { "Keyboard Shortcuts" }
                        PartsTable {
                            rows: &[
                                PartRow { name: "⌘K / Ctrl+K", role: "Global", desc: "Toggle the quick-jump Command Palette." },
                                PartRow { name: "↑ / ↓ + Enter", role: "Palette", desc: "Navigate and open any matching documentation page." },
                                PartRow { name: "Escape", role: "Overlay", desc: "Close active modal, dropdown, mobile sheet, or fullscreen preview." },
                            ]
                        }
                    }
                },
                _ => rsx! {
                    DocsHero {
                        subtitle: hero_sub,
                        title: hero_title,
                        summary: hero_summary,
                        command: AI_SKILL_CMD,
                        primary_label: hero_cta,
                        on_primary: move |_| active_page.set("installation"),
                        secondary_label: Some("Zero-Conflict CSS"),
                        on_secondary: move |_| active_page.set("css-isolation"),
                    }

                    section { id: "architecture", class: "dx-doc-section",
                        h2 { "Everything a Modern Docs Site Needs" }
                        p { "Drop a single crate into your Dioxus 0.8 workspace to get conflict-free CSS isolation, multi-version docs, LTR/RTL localization, interactive showcase grids, GPUI previews, and one-click AI skill distribution." }
                        CardGrid {
                            FeatureCard {
                                eyebrow: "Zero-Conflict CSS",
                                title: "@layer + @scope Demo Isolation",
                                description: "All shell CSS lives in @layer dx-kit.* and resets stop at [data-dx-demo-boundary] so existing demos never break.",
                                on_click: move |_| active_page.set("css-isolation"),
                            }
                            FeatureCard {
                                eyebrow: "One-Click AI Skill",
                                title: "SKILL.md & llms.txt Built-In",
                                description: "Right-rail AI box and Copy-Markdown page headers let any developer or coding agent adopt your docs in seconds.",
                                on_click: move |_| active_page.set("installation"),
                            }
                            FeatureCard {
                                eyebrow: "Versions & i18n",
                                title: "Multi-Version + Native RTL",
                                description: "Desktop dropdowns plus scalable drill-down searchable Version & Language sheets on mobile.",
                                on_click: move |_| active_page.set("i18n-versions"),
                            }
                            FeatureCard {
                                eyebrow: "Preview & Showcase",
                                title: "GPUI PreviewWindow + Catalog",
                                description: "Desktop / Tablet / Mobile viewport simulation, optional iframe_src sandbox, filterable ShowcaseGrid, and Copy/Reset.",
                                on_click: move |_| active_page.set("preview-window"),
                            }
                        }
                    }

                    section { id: "live-preview", class: "dx-doc-section",
                        h2 { "Live PreviewWindow" }
                        p { "Test Desktop, Tablet, and Mobile widths, switch between DEMO and CODE, copy the snippet, or expand to fullscreen." }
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
