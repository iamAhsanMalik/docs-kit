//! Right rail containing `ON THIS PAGE` TOC, Quick Install, Library Snapshot, AI skill, and promo cards.

use dioxus::prelude::*;

use crate::browser;

use super::types::{RailPromo, ShellLabels, SnapshotStat, TocEntry};

#[component]
pub(super) fn RightRail(
    toc_items: &'static [TocEntry],
    mut active_toc_id: Signal<Option<&'static str>>,
    quick_install: &'static str,
    snapshot_stats: &'static [SnapshotStat],
    ai_skill_cmd: Option<&'static str>,
    llms_txt_url: Option<&'static str>,
    rail_promo: Option<RailPromo>,
    rail_extra: Option<Element>,
    labels: ShellLabels,
) -> Element {
    let mut copied_install = use_signal(|| false);
    let mut copied_skill = use_signal(|| false);

    let cur_toc_id = *active_toc_id.read();
    let install_copied = *copied_install.read();
    let skill_copied = *copied_skill.read();

    rsx! {
        aside { class: "dx-right-panel kit-rail", "aria-label": "On this page",
            div { class: "kit-rail-section",
                div { class: "kit-rail-title", "{labels.on_this_page}" }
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
                div { class: "kit-rail-title", "{labels.quick_install}" }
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
                    div { class: "kit-rail-title", "{labels.library_snapshot}" }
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
                    div { class: "kit-rail-title", "{labels.ai_resources}" }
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
