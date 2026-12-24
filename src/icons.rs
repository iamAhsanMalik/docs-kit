//! Semantic 14x14 Lucide-style navigation icon set for [`crate::shell::DocsShell`].

use dioxus::prelude::*;

/// Semantic 14x14 Lucide-style icon set for sidebar items, group headers, and command palette results.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NavIcon {
    /// Home / landing page.
    Home,
    /// Terminal / installation / CLI.
    Terminal,
    /// Palette / theming / color.
    Palette,
    /// Sparkles / AI / skill.
    Sparkles,
    /// 2x2 grid / components / default.
    Grid,
    /// Stacked layers / CSS / overlay.
    Layers,
    /// 3-column layout / shell / grid layout.
    Layout,
    /// Browser window / preview / dialog.
    Window,
    /// Document / guide / text.
    FileText,
    /// Markdown badge.
    Markdown,
    /// Data table / props.
    Table,
    /// Globe / i18n / world map.
    Globe,
    /// Link / sync / hooks.
    Link,
    /// Shield check / accessibility / validation.
    ShieldCheck,
    /// Code brackets / API / editor.
    Code,
    /// Area chart.
    AreaChart,
    /// Bar chart.
    BarChart,
    /// Pie / donut chart.
    PieChart,
    /// Line / sparkline chart.
    LineChart,
    /// Candlestick / financial chart.
    CandlestickChart,
    /// Clickable button / action.
    MousePointerClick,
    /// Text input / label / typography.
    Type,
    /// Numeric input / counter.
    Hash,
    /// OTP / key / password.
    KeyRound,
    /// Toggle switch.
    ToggleLeft,
    /// Checkbox / form check.
    CheckSquare,
    /// Radio button / selection dot.
    CircleDot,
    /// Range slider / controls.
    Sliders,
    /// Dropdown / select / combobox.
    ChevronDown,
    /// Search / filter / command.
    Search,
    /// Calendar / date picker.
    Calendar,
    /// Clock / time field / schedule.
    Clock,
    /// Color picker / eyedropper.
    Pipette,
    /// Upload / dropzone.
    Upload,
    /// Star / rating.
    Star,
    /// Checklist / questionnaire / form.
    ClipboardList,
    /// Keyboard / shortcut / kbd.
    Keyboard,
    /// Menu / navbar / menubar.
    Menu,
    /// Breadcrumb / pagination / ellipsis.
    MoreHorizontal,
    /// Toolbar / wrench / utility.
    Wrench,
    /// Message / chat / toast / popover.
    MessageSquare,
    /// Bell / alert / notification.
    Bell,
    /// Warning / alert dialog.
    AlertTriangle,
    /// Info / hover card / tooltip.
    Info,
    /// Loading spinner / skeleton.
    Loader,
    /// Progress / meter / gauge.
    Gauge,
    /// Drawer / sheet / right panel.
    PanelRight,
    /// Sidebar / left panel.
    PanelLeft,
    /// Stacked cards / carousel / accordion / tabs.
    SquareStack,
    /// Compass / navigation / dock.
    Compass,
    /// Rows / list / item / virtual list.
    Rows,
    /// Resizable columns / split pane.
    Columns,
    /// Drag and drop / move.
    Move,
    /// Tag / badge / chip / marker.
    Tag,
    /// Tree view / hierarchy.
    FolderTree,
    /// Separator / divider.
    Separator,
    /// Aspect ratio / frame / maximize.
    Maximize,
    /// Scroll area / scroll.
    Scroll,
    /// Avatar / user profile.
    User,
    /// Image / gallery.
    Image,
    /// Video player / play.
    Play,
    /// Audio player / sound / volume.
    Volume2,
    /// QR code / scanner.
    QrCode,
    /// Settings / gear.
    Settings,
    /// Bot / AI chat / prompt.
    Bot,
    /// Stepper / workflow steps.
    GitBranch,
    /// Status bar / activity pulse.
    Activity,
}

/// Renders a crisp 14x14 Lucide-style SVG for the given [`NavIcon`].
pub fn render_nav_icon(icon: NavIcon) -> Element {
    match icon {
        NavIcon::Home => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" }
                polyline { points: "9 22 9 12 15 12 15 22" }
            }
        },
        NavIcon::Terminal => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                polyline { points: "4 17 10 11 4 5" }
                line { x1: "12", y1: "19", x2: "20", y2: "19" }
            }
        },
        NavIcon::Palette => rsx! {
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
        NavIcon::Sparkles => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M12 3l1.9 5.8L20 11l-6.1 2.2L12 19l-1.9-5.8L4 11l6.1-2.2L12 3z" }
            }
        },
        NavIcon::Grid => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "7", height: "7", rx: "1" }
                rect { x: "14", y: "3", width: "7", height: "7", rx: "1" }
                rect { x: "14", y: "14", width: "7", height: "7", rx: "1" }
                rect { x: "3", y: "14", width: "7", height: "7", rx: "1" }
            }
        },
        NavIcon::Layers => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                polygon { points: "12 2 2 7 12 12 22 7 12 2" }
                polyline { points: "2 17 12 22 22 17" }
                polyline { points: "2 12 12 17 22 12" }
            }
        },
        NavIcon::Layout => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                line { x1: "9", y1: "3", x2: "9", y2: "21" }
                line { x1: "16", y1: "3", x2: "16", y2: "21" }
            }
        },
        NavIcon::Window => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "2", y: "4", width: "20", height: "16", rx: "2" }
                line { x1: "2", y1: "9", x2: "22", y2: "9" }
            }
        },
        NavIcon::FileText => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" }
                polyline { points: "14 2 14 8 20 8" }
                line { x1: "8", y1: "13", x2: "16", y2: "13" }
                line { x1: "8", y1: "17", x2: "13", y2: "17" }
            }
        },
        NavIcon::Markdown => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "2", y: "4", width: "20", height: "16", rx: "2" }
                path { d: "M6 15V9l3 3 3-3v6" }
                path { d: "M17 9v6" }
                polyline { points: "15 13 17 15 19 13" }
            }
        },
        NavIcon::Table => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                line { x1: "3", y1: "9", x2: "21", y2: "9" }
                line { x1: "3", y1: "15", x2: "21", y2: "15" }
                line { x1: "9", y1: "9", x2: "9", y2: "21" }
            }
        },
        NavIcon::Globe => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "12", cy: "12", r: "9" }
                line { x1: "3", y1: "12", x2: "21", y2: "12" }
                path { d: "M12 3a14 14 0 0 1 0 18a14 14 0 0 1 0-18" }
            }
        },
        NavIcon::Link => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71" }
                path { d: "M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71" }
            }
        },
        NavIcon::ShieldCheck => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" }
                polyline { points: "9 12 11 14 15 10" }
            }
        },
        NavIcon::Code => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                polyline { points: "16 18 22 12 16 6" }
                polyline { points: "8 6 2 12 8 18" }
            }
        },
        NavIcon::AreaChart => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M3 3v18h18" }
                path { d: "M7 15l4-5 4 3 5-6v10H7z" }
            }
        },
        NavIcon::BarChart => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M3 3v18h18" }
                rect { x: "7", y: "10", width: "3", height: "7", rx: "0.5" }
                rect { x: "12", y: "6", width: "3", height: "11", rx: "0.5" }
                rect { x: "17", y: "12", width: "3", height: "5", rx: "0.5" }
            }
        },
        NavIcon::PieChart => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M21.21 15.89A10 10 0 1 1 8 2.83" }
                path { d: "M22 12A10 10 0 0 0 12 2v10z" }
            }
        },
        NavIcon::LineChart => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M3 3v18h18" }
                polyline { points: "7 14 11 10 15 13 20 7" }
            }
        },
        NavIcon::CandlestickChart => rsx! {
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
        NavIcon::MousePointerClick => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M9 9l5 12 1.8-5.2L21 14 9 9z" }
                path { d: "M7.2 2.2L8 5.1" }
                path { d: "M5.1 8l-2.9-.8" }
                path { d: "M14 4.1L12 6" }
                path { d: "M6 12l-1.9 2" }
            }
        },
        NavIcon::Type => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                polyline { points: "4 7 4 4 20 4 20 7" }
                line { x1: "9", y1: "20", x2: "15", y2: "20" }
                line { x1: "12", y1: "4", x2: "12", y2: "20" }
            }
        },
        NavIcon::Hash => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                line { x1: "4", y1: "9", x2: "20", y2: "9" }
                line { x1: "4", y1: "15", x2: "20", y2: "15" }
                line { x1: "10", y1: "3", x2: "8", y2: "21" }
                line { x1: "16", y1: "3", x2: "14", y2: "21" }
            }
        },
        NavIcon::KeyRound => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "7.5", cy: "15.5", r: "4.5" }
                path { d: "M10.8 12.2L20 3" }
                path { d: "M17 6l3 3" }
                path { d: "M14.5 8.5l2 2" }
            }
        },
        NavIcon::ToggleLeft => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "2", y: "6", width: "20", height: "12", rx: "6" }
                circle { cx: "16", cy: "12", r: "2.5" }
            }
        },
        NavIcon::CheckSquare => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "18", height: "18", rx: "3" }
                polyline { points: "9 12 11 14 15 10" }
            }
        },
        NavIcon::CircleDot => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "12", cy: "12", r: "9" }
                circle { cx: "12", cy: "12", r: "3", fill: "currentColor" }
            }
        },
        NavIcon::Sliders => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                line { x1: "4", y1: "8", x2: "20", y2: "8" }
                line { x1: "4", y1: "16", x2: "20", y2: "16" }
                circle { cx: "9", cy: "8", r: "2.2", fill: "var(--kit-bg, #09090b)" }
                circle { cx: "15", cy: "16", r: "2.2", fill: "var(--kit-bg, #09090b)" }
            }
        },
        NavIcon::ChevronDown => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "5", width: "18", height: "14", rx: "2.5" }
                polyline { points: "8.5 10.5 12 14 15.5 10.5" }
            }
        },
        NavIcon::Search => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "11", cy: "11", r: "7" }
                line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
            }
        },
        NavIcon::Calendar => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "4", width: "18", height: "18", rx: "2" }
                line { x1: "16", y1: "2", x2: "16", y2: "6" }
                line { x1: "8", y1: "2", x2: "8", y2: "6" }
                line { x1: "3", y1: "10", x2: "21", y2: "10" }
            }
        },
        NavIcon::Clock => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "12", cy: "12", r: "9" }
                polyline { points: "12 7 12 12 15.5 14" }
            }
        },
        NavIcon::Pipette => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M12 2.69l5.66 5.66a8 8 0 1 1-11.31 0z" }
            }
        },
        NavIcon::Upload => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" }
                polyline { points: "17 8 12 3 7 8" }
                line { x1: "12", y1: "3", x2: "12", y2: "15" }
            }
        },
        NavIcon::Star => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                polygon { points: "12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" }
            }
        },
        NavIcon::ClipboardList => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "8", y: "2", width: "8", height: "4", rx: "1" }
                path { d: "M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2" }
                line { x1: "9", y1: "12", x2: "15", y2: "12" }
                line { x1: "9", y1: "16", x2: "13", y2: "16" }
            }
        },
        NavIcon::Keyboard => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "2", y: "5", width: "20", height: "14", rx: "2" }
                line { x1: "6", y1: "9", x2: "6.01", y2: "9" }
                line { x1: "10", y1: "9", x2: "10.01", y2: "9" }
                line { x1: "14", y1: "9", x2: "14.01", y2: "9" }
                line { x1: "18", y1: "9", x2: "18.01", y2: "9" }
                line { x1: "7", y1: "15", x2: "17", y2: "15" }
            }
        },
        NavIcon::Menu => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                line { x1: "4", y1: "6", x2: "20", y2: "6" }
                line { x1: "4", y1: "12", x2: "20", y2: "12" }
                line { x1: "4", y1: "18", x2: "20", y2: "18" }
            }
        },
        NavIcon::MoreHorizontal => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "6", cy: "12", r: "1.5", fill: "currentColor" }
                circle { cx: "12", cy: "12", r: "1.5", fill: "currentColor" }
                circle { cx: "18", cy: "12", r: "1.5", fill: "currentColor" }
            }
        },
        NavIcon::Wrench => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z" }
            }
        },
        NavIcon::MessageSquare => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" }
            }
        },
        NavIcon::Bell => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9" }
                path { d: "M13.73 21a2 2 0 0 1-3.46 0" }
            }
        },
        NavIcon::AlertTriangle => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z" }
                line { x1: "12", y1: "9", x2: "12", y2: "13" }
                line { x1: "12", y1: "17", x2: "12.01", y2: "17" }
            }
        },
        NavIcon::Info => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "12", cy: "12", r: "9" }
                line { x1: "12", y1: "16", x2: "12", y2: "12" }
                line { x1: "12", y1: "8", x2: "12.01", y2: "8" }
            }
        },
        NavIcon::Loader => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                line { x1: "12", y1: "2", x2: "12", y2: "6" }
                line { x1: "12", y1: "18", x2: "12", y2: "22" }
                line { x1: "4.93", y1: "4.93", x2: "7.76", y2: "7.76" }
                line { x1: "16.24", y1: "16.24", x2: "19.07", y2: "19.07" }
                line { x1: "2", y1: "12", x2: "6", y2: "12" }
                line { x1: "18", y1: "12", x2: "22", y2: "12" }
            }
        },
        NavIcon::Gauge => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M12 14l4-4" }
                path { d: "M3.34 19a10 10 0 1 1 17.32 0" }
            }
        },
        NavIcon::PanelRight => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                line { x1: "15", y1: "3", x2: "15", y2: "21" }
            }
        },
        NavIcon::PanelLeft => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                line { x1: "9", y1: "3", x2: "9", y2: "21" }
            }
        },
        NavIcon::SquareStack => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "4", y: "4", width: "12", height: "12", rx: "2" }
                path { d: "M8 20h10a2 2 0 0 0 2-2V8" }
            }
        },
        NavIcon::Compass => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "12", cy: "12", r: "9" }
                polygon { points: "16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76" }
            }
        },
        NavIcon::Rows => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "4", width: "18", height: "4", rx: "1" }
                rect { x: "3", y: "10", width: "18", height: "4", rx: "1" }
                rect { x: "3", y: "16", width: "18", height: "4", rx: "1" }
            }
        },
        NavIcon::Columns => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                line { x1: "12", y1: "3", x2: "12", y2: "21" }
            }
        },
        NavIcon::Move => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                polyline { points: "5 9 2 12 5 15" }
                polyline { points: "9 5 12 2 15 5" }
                polyline { points: "15 19 12 22 9 19" }
                polyline { points: "19 9 22 12 19 15" }
                line { x1: "2", y1: "12", x2: "22", y2: "12" }
                line { x1: "12", y1: "2", x2: "12", y2: "22" }
            }
        },
        NavIcon::Tag => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M20.59 13.41l-7.17 7.17a2 2 0 0 1-2.83 0L2 12V2h10l8.59 8.59a2 2 0 0 1 0 2.82z" }
                circle { cx: "7", cy: "7", r: "1", fill: "currentColor" }
            }
        },
        NavIcon::FolderTree => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M4 4v14a2 2 0 0 0 2 2h4" }
                path { d: "M4 10h6" }
                rect { x: "10", y: "7", width: "10", height: "6", rx: "1" }
                rect { x: "10", y: "16", width: "10", height: "5", rx: "1" }
            }
        },
        NavIcon::Separator => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                line { x1: "3", y1: "12", x2: "21", y2: "12" }
                polyline { points: "8 7 12 3 16 7" }
                polyline { points: "8 17 12 21 16 17" }
            }
        },
        NavIcon::Maximize => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "5", width: "18", height: "14", rx: "2" }
                polyline { points: "15 8 18 8 18 11" }
                polyline { points: "9 16 6 16 6 13" }
            }
        },
        NavIcon::Scroll => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "13", height: "18", rx: "2" }
                line { x1: "20", y1: "5", x2: "20", y2: "19" }
                line { x1: "20", y1: "8", x2: "20", y2: "13", stroke_width: "3" }
            }
        },
        NavIcon::User => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "12", cy: "8", r: "4" }
                path { d: "M4 20a8 8 0 0 1 16 0" }
            }
        },
        NavIcon::Image => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "18", height: "18", rx: "2" }
                circle { cx: "8.5", cy: "8.5", r: "1.5" }
                polyline { points: "21 15 16 10 5 21" }
            }
        },
        NavIcon::Play => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                polygon { points: "6 4 20 12 6 20 6 4" }
            }
        },
        NavIcon::Volume2 => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                polygon { points: "11 5 6 9 2 9 2 15 6 15 11 19 11 5" }
                path { d: "M15.54 8.46a5 5 0 0 1 0 7.07" }
                path { d: "M19.07 4.93a10 10 0 0 1 0 14.14" }
            }
        },
        NavIcon::QrCode => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "3", width: "7", height: "7", rx: "1" }
                rect { x: "14", y: "3", width: "7", height: "7", rx: "1" }
                rect { x: "3", y: "14", width: "7", height: "7", rx: "1" }
                path { d: "M14 14h3v3h-3zM20 14v3M14 20h6" }
            }
        },
        NavIcon::Settings => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "12", cy: "12", r: "3" }
                path { d: "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" }
            }
        },
        NavIcon::Bot => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                rect { x: "3", y: "8", width: "18", height: "12", rx: "2" }
                path { d: "M12 8V4H8" }
                circle { cx: "9", cy: "14", r: "1", fill: "currentColor" }
                circle { cx: "15", cy: "14", r: "1", fill: "currentColor" }
            }
        },
        NavIcon::GitBranch => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                circle { cx: "6", cy: "6", r: "2.5" }
                circle { cx: "18", cy: "6", r: "2.5" }
                circle { cx: "6", cy: "18", r: "2.5" }
                path { d: "M6 8.5v7" }
                path { d: "M18 8.5a6 6 0 0 1-6 6H6" }
            }
        },
        NavIcon::Activity => rsx! {
            svg {
                width: "14", height: "14", view_box: "0 0 24 24", fill: "none",
                stroke: "currentColor", stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                polyline { points: "22 12 18 12 15 21 9 3 6 12 2 12" }
            }
        },
    }
}

/// Resolves a 14x14 Lucide-style SVG icon for `id`, preferring explicit `nav_icons` overrides.
pub(crate) fn sidebar_item_icon(
    id: &str,
    nav_icons: &'static [(&'static str, NavIcon)],
) -> Element {
    if let Some((_, icon)) = nav_icons.iter().find(|(k, _)| *k == id) {
        return render_nav_icon(*icon);
    }
    let icon = match id {
        "installation" | "setup" | "getting-started" | "getting_started" => NavIcon::Terminal,
        "theming" | "tokens" | "styling" | "theme" => NavIcon::Palette,
        "dock" => NavIcon::Compass,
        "navbar" | "menubar" => NavIcon::Menu,
        "sidebar" => NavIcon::PanelLeft,
        "toolbar" => NavIcon::Wrench,
        "status_bar" | "status-bar" => NavIcon::Activity,
        "scroll_area" | "scroll-area" => NavIcon::Scroll,
        "textarea" => NavIcon::Type,
        "audio_player" | "audio-player" | "sound" => NavIcon::Volume2,
        "video_player" | "video-player" => NavIcon::Play,
        "questionnaire" => NavIcon::ClipboardList,
        s if s.contains("markdown") || s.contains("prose") || s.contains("mdx") => {
            NavIcon::Markdown
        }
        s if s.contains("built") || s.contains("portfolio") || s.contains("eco") => NavIcon::Layers,
        s if s.contains("brand") || s.contains("home") || s.contains("landing") => NavIcon::Home,
        s if s.contains("isolat") || s.contains("css") => NavIcon::Layers,
        s if s.contains("skill")
            || s.contains("llm")
            || s == "ai"
            || s.starts_with("ai_")
            || s.starts_with("ai-") =>
        {
            NavIcon::Sparkles
        }
        s if s.contains("i18n")
            || s.contains("lang")
            || s.contains("locale")
            || s.contains("version") =>
        {
            NavIcon::Globe
        }
        s if s.contains("showcase") || s.contains("catalog") => NavIcon::Grid,
        s if s.contains("shell") || s.contains("layout") => NavIcon::Layout,
        s if s.contains("window") || s.contains("preview") => NavIcon::Window,
        s if s.contains("guide") || s.contains("callout") || s.contains("docs") => {
            NavIcon::FileText
        }
        s if s.contains("table") || s.contains("props") => NavIcon::Table,
        s if s.contains("area_chart") || s.contains("area-chart") || s == "area" => {
            NavIcon::AreaChart
        }
        s if s.contains("bar_chart") || s.contains("bar-chart") || s == "bar" => NavIcon::BarChart,
        s if s.contains("radial") || s.contains("pie") || s.contains("donut") => NavIcon::PieChart,
        s if s.contains("line_chart")
            || s.contains("line-chart")
            || s.contains("scatter")
            || s.contains("spark") =>
        {
            NavIcon::LineChart
        }
        s if s.contains("financial") || s.contains("candle") || s.contains("radar") => {
            NavIcon::CandlestickChart
        }
        s if s.contains("world") || s.contains("map") || s.contains("geo") => NavIcon::Globe,
        s if s.contains("sync") || s.contains("hook") => NavIcon::Link,
        s if s.contains("access") || s.contains("a11y") => NavIcon::ShieldCheck,
        s if s.contains("api") || s.contains("ref") => NavIcon::Code,
        _ => NavIcon::Grid,
    };
    render_nav_icon(icon)
}
