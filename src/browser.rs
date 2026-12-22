//! Typed browser utilities for clipboard copy, theme/accent persistence,
//! scroll restoration, and async UI timers — strictly zero `document::eval`.

use crate::theme::{AccentTheme, ColorTheme};

#[cfg(target_arch = "wasm32")]
const THEME_STORAGE_KEY: &str = "dx-docs-kit:theme";
#[cfg(target_arch = "wasm32")]
const ACCENT_STORAGE_KEY: &str = "dx-docs-kit:accent";

/// Copies `text` to the system clipboard using the Clipboard API with an
/// automatic hidden `<textarea>` fallback for non-HTTPS or legacy contexts.
#[cfg(target_arch = "wasm32")]
pub fn copy_text(text: &str) -> bool {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return false;
    };

    let clipboard = window.navigator().clipboard();
    if !clipboard.is_undefined() && !clipboard.is_null() {
        let _ = clipboard.write_text(text);
        return true;
    }

    let Some(document) = window.document() else {
        return false;
    };
    let Some(body) = document.body() else {
        return false;
    };
    let Ok(el) = document.create_element("textarea") else {
        return false;
    };
    let Ok(textarea) = el.dyn_into::<web_sys::HtmlTextAreaElement>() else {
        return false;
    };

    textarea.set_value(text);
    textarea.set_read_only(true);
    let _ = textarea.set_attribute(
        "style",
        "position:fixed;top:-9999px;left:-9999px;opacity:0;pointer-events:none;",
    );

    if body.append_child(&textarea).is_err() {
        return false;
    }
    textarea.select();

    let copied = document
        .dyn_into::<web_sys::HtmlDocument>()
        .ok()
        .and_then(|doc| doc.exec_command("copy").ok())
        .unwrap_or(false);

    textarea.remove();
    copied
}

/// No-op clipboard helper on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn copy_text(_text: &str) -> bool {
    true
}

/// Awaits `ms` milliseconds on WASM targets (used to auto-reset copy feedback).
#[cfg(target_arch = "wasm32")]
pub async fn sleep_ms(ms: u32) {
    gloo_timers::future::TimeoutFuture::new(ms).await;
}

/// Immediate no-op timer on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub async fn sleep_ms(_ms: u32) {}

/// Scrolls the browser viewport back to the top on page navigation.
#[cfg(target_arch = "wasm32")]
pub fn scroll_to_top() {
    if let Some(window) = web_sys::window() {
        window.scroll_to_with_x_and_y(0.0, 0.0);
    }
}

/// No-op scroll helper on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn scroll_to_top() {}

/// Loads the persisted [`ColorTheme`] from `localStorage`, falling back to
/// `prefers-color-scheme` and defaulting to [`ColorTheme::Dark`].
#[cfg(target_arch = "wasm32")]
pub fn load_theme() -> ColorTheme {
    let Some(window) = web_sys::window() else {
        return ColorTheme::Dark;
    };

    if let Ok(Some(storage)) = window.local_storage() {
        if let Ok(Some(saved)) = storage.get_item(THEME_STORAGE_KEY) {
            return match saved.as_str() {
                "light" => ColorTheme::Light,
                _ => ColorTheme::Dark,
            };
        }
    }

    if let Ok(Some(mql)) = window.match_media("(prefers-color-scheme: light)") {
        if mql.matches() {
            return ColorTheme::Light;
        }
    }

    ColorTheme::Dark
}

/// Returns [`ColorTheme::Dark`] on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn load_theme() -> ColorTheme {
    ColorTheme::Dark
}

/// Persists `theme` to `localStorage` and syncs `<html data-theme>`, root
/// `background-color`, `color`, and `color-scheme` so overscroll / scrollbars
/// never flash dark in Light Mode (even if consumer `index.html` sets an
/// unlayered dark background).
#[cfg(target_arch = "wasm32")]
pub fn save_theme(theme: ColorTheme) {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return;
    };

    if let Ok(Some(storage)) = window.local_storage() {
        let _ = storage.set_item(THEME_STORAGE_KEY, theme.as_str());
    }

    let (bg, fg, scheme) = match theme {
        ColorTheme::Light => ("#ffffff", "#09090b", "light"),
        ColorTheme::Dark => ("#09090b", "#fafafa", "dark"),
    };

    if let Some(document) = window.document() {
        if let Some(root) = document.document_element() {
            let _ = root.set_attribute("data-theme", theme.as_str());
            if let Ok(html_el) = root.dyn_into::<web_sys::HtmlElement>() {
                let style = html_el.style();
                let _ = style.set_property("background-color", bg);
                let _ = style.set_property("color", fg);
                let _ = style.set_property("color-scheme", scheme);
            }
        }
        if let Some(body) = document.body() {
            let style = body.style();
            let _ = style.set_property("background-color", bg);
            let _ = style.set_property("color", fg);
        }
    }
}

/// No-op theme persistence on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn save_theme(_theme: ColorTheme) {}

/// Loads the persisted [`AccentTheme`] from `localStorage`, defaulting to [`AccentTheme::Ocean`].
#[cfg(target_arch = "wasm32")]
pub fn load_accent() -> AccentTheme {
    let Some(window) = web_sys::window() else {
        return AccentTheme::Ocean;
    };

    if let Ok(Some(storage)) = window.local_storage() {
        if let Ok(Some(saved)) = storage.get_item(ACCENT_STORAGE_KEY) {
            return match saved.as_str() {
                "neutral" => AccentTheme::Neutral,
                "emerald" => AccentTheme::Emerald,
                "rose" => AccentTheme::Rose,
                _ => AccentTheme::Ocean,
            };
        }
    }

    AccentTheme::Ocean
}

/// Returns [`AccentTheme::Ocean`] on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn load_accent() -> AccentTheme {
    AccentTheme::Ocean
}

/// Persists `accent` to `localStorage` and syncs `<html data-accent>`.
#[cfg(target_arch = "wasm32")]
pub fn save_accent(accent: AccentTheme) {
    let Some(window) = web_sys::window() else {
        return;
    };

    if let Ok(Some(storage)) = window.local_storage() {
        let _ = storage.set_item(ACCENT_STORAGE_KEY, accent.as_str());
    }

    if let Some(root) = window.document().and_then(|d| d.document_element()) {
        let _ = root.set_attribute("data-accent", accent.as_str());
    }
}

/// No-op accent persistence on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn save_accent(_accent: AccentTheme) {}
