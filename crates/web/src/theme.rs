//! Motyw jasny/ciemny: „auto” (wg systemu), jasny lub ciemny; zapamiętany w localStorage.

use leptos::prelude::*;

const KEY: &str = "motyw";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Theme {
    Auto,
    Light,
    Dark,
    /// Czysta czerń — dla ekranów OLED.
    Oled,
}

impl Theme {
    fn attr(self) -> &'static str {
        match self {
            Theme::Auto => "",
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::Oled => "oled",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Theme::Auto => "◐ Motyw: auto",
            Theme::Light => "☀ Motyw: jasny",
            Theme::Dark => "☾ Motyw: ciemny",
            Theme::Oled => "● Motyw: OLED",
        }
    }
    fn next(self) -> Self {
        match self {
            Theme::Auto => Theme::Light,
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Oled,
            Theme::Oled => Theme::Auto,
        }
    }
}

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn apply(t: Theme) {
    if let Some(el) = document().document_element() {
        let _ = match t {
            Theme::Auto => el.remove_attribute("data-theme"),
            _ => el.set_attribute("data-theme", t.attr()),
        };
    }
    if let Some(s) = storage() {
        let _ = s.set_item(KEY, t.attr());
    }
}

#[component]
pub fn ThemeButton() -> impl IntoView {
    let initial = match storage().and_then(|s| s.get_item(KEY).ok().flatten()).as_deref() {
        Some("light") => Theme::Light,
        Some("dark") => Theme::Dark,
        Some("oled") => Theme::Oled,
        _ => Theme::Auto,
    };
    let theme = RwSignal::new(initial);
    Effect::new(move |_| apply(theme.get()));
    view! {
        <button
            class="theme-btn"
            title="Przełącz motyw: auto (wg systemu) → jasny → ciemny → OLED (czysta czerń)"
            on:click=move |_| theme.update(|t| *t = t.next())
        >
            {move || theme.get().label()}
        </button>
    }
}
