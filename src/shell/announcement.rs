//! Dismissible announcement banner rendered above the sticky navbar.

use dioxus::prelude::*;

use super::types::Announcement;

#[component]
pub(super) fn AnnouncementBar(
    announcement: Announcement,
    on_select: EventHandler<&'static str>,
) -> Element {
    let mut dismissed = use_signal(|| false);
    if *dismissed.read() {
        return rsx! {};
    }

    rsx! {
        div { class: "kit-announcement", role: "region", "aria-label": "Announcement",
            div { class: "kit-announcement-inner",
                if let Some(b) = announcement.badge {
                    span { class: "kit-menu-tag", "{b}" }
                }
                span { class: "kit-announcement-text", "{announcement.text}" }
                if let Some(link_lbl) = announcement.link_label {
                    if let Some(url) = announcement.href {
                        a {
                            class: "kit-announcement-link",
                            href: "{url}",
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "{link_lbl}"
                        }
                    } else if let Some(pid) = announcement.page_id {
                        button {
                            r#type: "button",
                            class: "kit-announcement-link",
                            onclick: move |_| on_select.call(pid),
                            "{link_lbl}"
                        }
                    }
                }
            }
            button {
                r#type: "button",
                class: "kit-announcement-close",
                title: "Dismiss announcement",
                "aria-label": "Dismiss announcement",
                onclick: move |_| dismissed.set(true),
                svg {
                    width: "13", height: "13", view_box: "0 0 24 24", fill: "none",
                    stroke: "currentColor", stroke_width: "2.2", stroke_linecap: "round", stroke_linejoin: "round",
                    "aria-hidden": "true",
                    line { x1: "18", y1: "6", x2: "6", y2: "18" }
                    line { x1: "6", y1: "6", x2: "18", y2: "18" }
                }
            }
        }
    }
}
