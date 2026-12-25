//! `⌘K` Command Palette dialog with isolated search & keyboard-selection state.

use dioxus::prelude::*;

use crate::browser;
use crate::icons::{NavIcon, sidebar_item_icon};

use super::types::{NavEntry, ShellLabels};

#[component]
pub(super) fn CommandPalette(
    mut cmd_open: Signal<bool>,
    nav_items: &'static [NavEntry],
    nav_icons: &'static [(&'static str, NavIcon)],
    on_select: EventHandler<&'static str>,
    labels: ShellLabels,
) -> Element {
    let mut cmd_query = use_signal(String::new);
    let mut cmd_selected_idx = use_signal(|| 0_usize);

    use_effect(move || {
        if *cmd_open.read() {
            cmd_query.set(String::new());
            cmd_selected_idx.set(0);
            browser::focus_selector(".kit-cmd-input");
        }
    });

    if !*cmd_open.read() {
        return rsx! {};
    }

    let cq = cmd_query.read().trim().to_lowercase();
    let cmd_matches: Vec<NavEntry> = nav_items
        .iter()
        .copied()
        .filter(|item| {
            cq.is_empty()
                || item.label.to_lowercase().contains(&cq)
                || item.group.to_lowercase().contains(&cq)
                || item.id.to_lowercase().contains(&cq)
        })
        .collect();
    let cmd_match_count = cmd_matches.len();
    let cmd_match_label = if cmd_match_count == 1 {
        "result"
    } else {
        "results"
    };
    let active_cmd_idx = if cmd_match_count == 0 {
        0
    } else {
        (*cmd_selected_idx.read()).min(cmd_match_count - 1)
    };
    let active_cmd_id = cmd_matches.get(active_cmd_idx).map(|item| item.id);

    rsx! {
        div {
            class: "kit-cmd-backdrop",
            onclick: move |_| cmd_open.set(false),
            div {
                class: "kit-cmd-dialog",
                role: "dialog",
                "aria-modal": "true",
                "aria-label": "Search documentation",
                onclick: move |evt| evt.stop_propagation(),
                div { class: "kit-cmd-handle", "aria-hidden": "true" }
                div { class: "kit-cmd-head",
                    svg {
                        width: "15",
                        height: "15",
                        view_box: "0 0 24 24",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        "aria-hidden": "true",
                        circle { cx: "11", cy: "11", r: "8" }
                        line { x1: "21", y1: "21", x2: "16.65", y2: "16.65" }
                    }
                    input {
                        class: "kit-cmd-input",
                        r#type: "search",
                        autofocus: true,
                        placeholder: "{labels.palette_placeholder}",
                        value: "{cmd_query}",
                        oninput: move |evt| {
                            cmd_query.set(evt.value());
                            cmd_selected_idx.set(0);
                        },
                        onkeydown: move |evt| {
                            match evt.key() {
                                Key::Named(NamedKey::ArrowDown) => {
                                    evt.prevent_default();
                                    if cmd_match_count > 0 {
                                        let next = (active_cmd_idx + 1) % cmd_match_count;
                                        cmd_selected_idx.set(next);
                                    }
                                }
                                Key::Named(NamedKey::ArrowUp) => {
                                    evt.prevent_default();
                                    if cmd_match_count > 0 {
                                        let prev = if active_cmd_idx == 0 {
                                            cmd_match_count - 1
                                        } else {
                                            active_cmd_idx - 1
                                        };
                                        cmd_selected_idx.set(prev);
                                    }
                                }
                                Key::Named(NamedKey::Enter) => {
                                    if let Some(id) = active_cmd_id {
                                        evt.prevent_default();
                                        on_select.call(id);
                                        cmd_open.set(false);
                                    }
                                }
                                _ => {}
                            }
                        },
                    }
                    button {
                        r#type: "button",
                        class: "kit-pill-btn",
                        onclick: move |_| cmd_open.set(false),
                        "Esc"
                    }
                }
                div { class: "kit-cmd-list", role: "listbox", "aria-label": "Search results",
                    for (idx, item) in cmd_matches.iter().enumerate() {
                        {
                            let id = item.id;
                            let is_selected = idx == active_cmd_idx;
                            rsx! {
                                button {
                                    key: "cmd-{id}",
                                    r#type: "button",
                                    role: "option",
                                    "aria-selected": if is_selected { "true" } else { "false" },
                                    class: if is_selected {
                                        "kit-cmd-item kit-cmd-item--active"
                                    } else {
                                        "kit-cmd-item"
                                    },
                                    onmouseenter: move |_| cmd_selected_idx.set(idx),
                                    onclick: move |_| {
                                        on_select.call(id);
                                        cmd_open.set(false);
                                    },
                                    span { class: "kit-cmd-item-main",
                                        span { class: "dx-sidebar-item-icon", "aria-hidden": "true",
                                            {sidebar_item_icon(id, nav_icons)}
                                        }
                                        span { "{item.label}" }
                                    }
                                    span { class: "kit-cmd-group", "{item.group}" }
                                }
                            }
                        }
                    }
                    if cmd_matches.is_empty() {
                        div { class: "kit-cmd-empty", "{labels.palette_empty}" }
                    }
                }
                div { class: "kit-cmd-footer",
                    span { "{cmd_match_count} {cmd_match_label}" }
                    span { class: "kit-cmd-kbd-hints", "↑↓ navigate · ↵ open · esc close" }
                }
            }
        }
    }
}
