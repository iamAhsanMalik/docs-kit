//! Typed browser utilities for clipboard copy, global keyboard shortcuts,
//! scroll-spy heading tracking, theme/accent persistence, focus management,
//! scroll restoration, and async UI timers — strictly zero `document::eval`.

use crate::theme::{AccentTheme, ColorTheme};

#[cfg(target_arch = "wasm32")]
const THEME_STORAGE_KEY: &str = "dx-docs-kit:theme";
#[cfg(target_arch = "wasm32")]
const ACCENT_STORAGE_KEY: &str = "dx-docs-kit:accent";

/// Global keyboard shortcuts handled by [`crate::shell::DocsShell`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GlobalShortcut {
    /// `⌘K` / `Ctrl+K` command palette toggle.
    TogglePalette,
    /// `Escape` key to dismiss active overlays.
    Escape,
}

#[cfg(target_arch = "wasm32")]
struct GlobalKeyGuardInner {
    window: web_sys::Window,
    closure: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::KeyboardEvent)>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for GlobalKeyGuardInner {
    fn drop(&mut self) {
        use wasm_bindgen::JsCast;
        let _ = self
            .window
            .remove_event_listener_with_callback("keydown", self.closure.as_ref().unchecked_ref());
    }
}

/// Cloneable RAII guard that removes the global `window` `keydown` listener
/// once the last clone (held by `use_hook`) is dropped on unmount.
#[cfg(target_arch = "wasm32")]
#[derive(Clone)]
pub struct GlobalKeyGuard(#[allow(dead_code)] std::rc::Rc<GlobalKeyGuardInner>);

/// No-op cloneable RAII guard on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub struct GlobalKeyGuard;

/// Attaches a global `window` `keydown` listener for `⌘K` / `Ctrl+K` and `Escape`
/// so shortcuts work immediately anywhere on the page without needing focus inside the shell.
#[cfg(target_arch = "wasm32")]
pub fn register_global_shortcuts(
    mut on_shortcut: impl FnMut(GlobalShortcut) + 'static,
) -> Option<GlobalKeyGuard> {
    use wasm_bindgen::{JsCast, closure::Closure};

    let window = web_sys::window()?;
    let closure =
        Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |evt: web_sys::KeyboardEvent| {
            let key = evt.key();
            if key == "Escape" {
                on_shortcut(GlobalShortcut::Escape);
            } else if (evt.meta_key() || evt.ctrl_key()) && key.eq_ignore_ascii_case("k") {
                evt.prevent_default();
                on_shortcut(GlobalShortcut::TogglePalette);
            }
        });

    let _ = window.add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref());

    Some(GlobalKeyGuard(std::rc::Rc::new(GlobalKeyGuardInner {
        window,
        closure,
    })))
}

/// No-op shortcut registration on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn register_global_shortcuts(
    _on_shortcut: impl FnMut(GlobalShortcut) + 'static,
) -> Option<GlobalKeyGuard> {
    None
}

#[cfg(target_arch = "wasm32")]
struct ScrollSpyGuardInner {
    window: web_sys::Window,
    closure: wasm_bindgen::closure::Closure<dyn FnMut()>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for ScrollSpyGuardInner {
    fn drop(&mut self) {
        use wasm_bindgen::JsCast;
        let _ = self
            .window
            .remove_event_listener_with_callback("scroll", self.closure.as_ref().unchecked_ref());
    }
}

/// Cloneable RAII guard that removes the `window` scroll-spy listener on drop.
#[cfg(target_arch = "wasm32")]
#[derive(Clone)]
pub struct ScrollSpyGuard(#[allow(dead_code)] std::rc::Rc<ScrollSpyGuardInner>);

/// No-op scroll-spy guard on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub struct ScrollSpyGuard;

/// Tracks which section heading `id` is currently near the top of the viewport
/// and invokes `on_active` as the user scrolls.
#[cfg(target_arch = "wasm32")]
pub fn register_scroll_spy(
    heading_ids: Vec<&'static str>,
    mut on_active: impl FnMut(&'static str) + 'static,
) -> Option<ScrollSpyGuard> {
    use wasm_bindgen::{JsCast, closure::Closure};

    if heading_ids.is_empty() {
        return None;
    }

    let window = web_sys::window()?;
    let win_for_cb = window.clone();
    let closure = Closure::<dyn FnMut()>::new(move || {
        let Some(doc) = win_for_cb.document() else {
            return;
        };
        // Pick the last heading that has scrolled past the sticky navbar offset (112px).
        let mut active = heading_ids[0];
        for &id in &heading_ids {
            if let Some(el) = doc.get_element_by_id(id) {
                let top = el.get_bounding_client_rect().top();
                if top <= 112.0 {
                    active = id;
                }
            }
        }
        on_active(active);
    });

    let _ = window.add_event_listener_with_callback("scroll", closure.as_ref().unchecked_ref());

    Some(ScrollSpyGuard(std::rc::Rc::new(ScrollSpyGuardInner {
        window,
        closure,
    })))
}

/// No-op scroll-spy registration on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn register_scroll_spy(
    _heading_ids: Vec<&'static str>,
    _on_active: impl FnMut(&'static str) + 'static,
) -> Option<ScrollSpyGuard> {
    None
}

/// Focuses the first element matching `selector` in the browser DOM.
#[cfg(target_arch = "wasm32")]
pub fn focus_selector(selector: &str) {
    use wasm_bindgen::JsCast;
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector(selector).ok().flatten())
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = el.focus();
    }
}

/// No-op DOM focus helper on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn focus_selector(_selector: &str) {}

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

/// Loads the persisted [`ColorTheme`] from `localStorage`, defaulting to [`ColorTheme::Dark`]
/// so initial paint never flashes from dark to light.
#[cfg(target_arch = "wasm32")]
pub fn load_theme() -> ColorTheme {
    let Some(window) = web_sys::window() else {
        return ColorTheme::Dark;
    };

    if let Ok(Some(storage)) = window.local_storage()
        && let Ok(Some(saved)) = storage.get_item(THEME_STORAGE_KEY)
    {
        return match saved.as_str() {
            "light" => ColorTheme::Light,
            _ => ColorTheme::Dark,
        };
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

/// Synchronously suppresses CSS color transitions on `<html>` (`data-theme-switching="true"`)
/// and applies `theme` to `<html data-theme>`, `html`/`body` colors, and `localStorage` before
/// Dioxus commits `.dx-app-shell[data-theme]` so every surface switches in one atomic frame.
#[cfg(target_arch = "wasm32")]
pub fn begin_theme_switch(theme: ColorTheme) {
    if let Some(window) = web_sys::window()
        && let Some(document) = window.document()
        && let Some(root) = document.document_element()
    {
        let _ = root.set_attribute("data-theme-switching", "true");
    }
    save_theme(theme);
}

/// No-op on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn begin_theme_switch(_theme: ColorTheme) {}

/// Re-enables CSS transitions after a theme switch has painted.
#[cfg(target_arch = "wasm32")]
pub fn end_theme_switch() {
    if let Some(window) = web_sys::window()
        && let Some(document) = window.document()
        && let Some(root) = document.document_element()
    {
        let _ = root.remove_attribute("data-theme-switching");
    }
}

/// No-op on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn end_theme_switch() {}

/// Loads the persisted [`AccentTheme`] from `localStorage`, defaulting to [`AccentTheme::Ocean`].
#[cfg(target_arch = "wasm32")]
pub fn load_accent() -> AccentTheme {
    let Some(window) = web_sys::window() else {
        return AccentTheme::Ocean;
    };

    if let Ok(Some(storage)) = window.local_storage()
        && let Ok(Some(saved)) = storage.get_item(ACCENT_STORAGE_KEY)
    {
        return match saved.as_str() {
            "neutral" => AccentTheme::Neutral,
            "emerald" => AccentTheme::Emerald,
            "rose" => AccentTheme::Rose,
            _ => AccentTheme::Ocean,
        };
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

#[cfg(target_arch = "wasm32")]
struct HashRouteGuardInner {
    window: web_sys::Window,
    closure: wasm_bindgen::closure::Closure<dyn FnMut()>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for HashRouteGuardInner {
    fn drop(&mut self) {
        use wasm_bindgen::JsCast;
        let _ = self.window.remove_event_listener_with_callback(
            "hashchange",
            self.closure.as_ref().unchecked_ref(),
        );
        let _ = self
            .window
            .remove_event_listener_with_callback("popstate", self.closure.as_ref().unchecked_ref());
    }
}

/// Cloneable RAII guard that removes `hashchange` and `popstate` listeners on unmount.
#[cfg(target_arch = "wasm32")]
#[derive(Clone)]
pub struct HashRouteGuard(#[allow(dead_code)] std::rc::Rc<HashRouteGuardInner>);

/// No-op cloneable RAII guard on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub struct HashRouteGuard;

/// Reads the current URL hash route (trimmed of leading `#` and `/`), if non-empty.
#[cfg(target_arch = "wasm32")]
pub fn read_hash_route() -> Option<String> {
    let hash = web_sys::window()?.location().hash().ok()?;
    let trimmed = hash.trim().trim_start_matches('#').trim_start_matches('/');
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Returns `None` on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_hash_route() -> Option<String> {
    None
}

/// Syncs `page_id` into `window.location.hash` (clearing hash when `page_id == home_id`)
/// using `history.pushState` so refresh and browser Back/Forward preserve the active page.
#[cfg(target_arch = "wasm32")]
pub fn write_hash_route(page_id: &str, home_id: &str) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let target = if page_id == home_id {
        String::new()
    } else {
        format!("#{page_id}")
    };
    let current = window.location().hash().unwrap_or_default();
    if current == target {
        return;
    }
    if let Ok(history) = window.history() {
        let base = window
            .location()
            .pathname()
            .unwrap_or_else(|_| "/".to_string());
        let search = window.location().search().unwrap_or_default();
        let next_url = format!("{base}{search}{target}");
        let _ = history.push_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&next_url));
    } else {
        let _ = window.location().set_hash(&target);
    }
}

/// No-op hash route write on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn write_hash_route(_page_id: &str, _home_id: &str) {}

/// Subscribes to `hashchange` and `popstate` events to keep Dioxus route state in sync
/// with browser Back/Forward navigation.
#[cfg(target_arch = "wasm32")]
pub fn register_hash_listener(
    mut on_change: impl FnMut(Option<String>) + 'static,
) -> Option<HashRouteGuard> {
    use wasm_bindgen::{JsCast, closure::Closure};
    let window = web_sys::window()?;
    let closure = Closure::<dyn FnMut()>::new(move || {
        on_change(read_hash_route());
    });
    let _ = window.add_event_listener_with_callback("hashchange", closure.as_ref().unchecked_ref());
    let _ = window.add_event_listener_with_callback("popstate", closure.as_ref().unchecked_ref());
    Some(HashRouteGuard(std::rc::Rc::new(HashRouteGuardInner {
        window,
        closure,
    })))
}

/// No-op hash listener on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn register_hash_listener(
    _on_change: impl FnMut(Option<String>) + 'static,
) -> Option<HashRouteGuard> {
    None
}

/// Returns `true` once every same-origin `<link rel="stylesheet">` has a populated CSSOM `sheet`.
#[cfg(target_arch = "wasm32")]
pub fn all_same_origin_stylesheets_loaded() -> bool {
    use wasm_bindgen::JsCast;

    let Some(window) = web_sys::window() else {
        return true;
    };
    let origin = window.location().origin().unwrap_or_default();
    let Some(document) = window.document() else {
        return true;
    };
    let Ok(nodes) = document.query_selector_all("link[rel=\"stylesheet\"]") else {
        return true;
    };
    let len = nodes.length();
    if len == 0 {
        return false;
    }
    let mut saw_same_origin = false;
    for i in 0..len {
        let Some(node) = nodes.item(i) else {
            continue;
        };
        let Ok(link) = node.dyn_into::<web_sys::HtmlLinkElement>() else {
            continue;
        };
        let href = link.href();
        if !origin.is_empty() && !href.starts_with(&origin) {
            continue;
        }
        saw_same_origin = true;
        if link.sheet().is_none() {
            return false;
        }
    }
    saw_same_origin
}

/// Returns `true` on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn all_same_origin_stylesheets_loaded() -> bool {
    true
}

/// Marks `<html data-kit-ready="true">` so the zero-JS `#dx-boot-splash` dismisses only after
/// all same-origin stylesheets have finished downloading and parsing (zero FOUC).
#[cfg(target_arch = "wasm32")]
pub fn set_kit_ready() {
    if let Some(window) = web_sys::window()
        && let Some(document) = window.document()
        && let Some(root) = document.document_element()
    {
        let _ = root.set_attribute("data-kit-ready", "true");
    }
}

/// No-op on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_kit_ready() {}
