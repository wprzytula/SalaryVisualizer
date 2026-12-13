//! Podstawowe kontrolki: suwak z polem liczbowym, przełącznik, lista wyboru.

use leptos::prelude::*;

/// Suwak sprzężony z polem liczbowym.
#[component]
pub fn Slider(
    label: &'static str,
    #[prop(into)] value: Signal<f64>,
    on_change: Callback<f64>,
    min: f64,
    max: f64,
    step: f64,
    #[prop(default = "zł")] unit: &'static str,
    #[prop(optional)] hint: Option<&'static str>,
    #[prop(into, optional)] disabled: Signal<bool>,
) -> impl IntoView {
    let parse = move |s: String| s.replace(',', ".").replace([' ', '\u{a0}'], "").parse::<f64>().ok();
    view! {
        <div class="control slider" class:disabled=disabled>
            <label>
                <span class="label">{label}</span>
                <span class="value-box">
                    <input
                        type="number"
                        min=min
                        step=step
                        prop:value=move || value.get().to_string()
                        prop:disabled=disabled
                        on:change=move |ev| {
                            if let Some(v) = parse(event_target_value(&ev)) {
                                on_change.run(v.max(min));
                            }
                        }
                    />
                    <span class="unit">{unit}</span>
                </span>
            </label>
            <input
                type="range"
                min=min
                max=max
                step=step
                prop:value=move || value.get().to_string()
                prop:disabled=disabled
                on:input=move |ev| {
                    if let Some(v) = parse(event_target_value(&ev)) {
                        on_change.run(v);
                    }
                }
            />
            {hint.map(|h| view! { <small class="hint">{h}</small> })}
        </div>
    }
}

/// Przełącznik (checkbox).
#[component]
pub fn Toggle(
    label: &'static str,
    #[prop(into)] value: Signal<bool>,
    on_change: Callback<bool>,
    #[prop(optional)] hint: Option<&'static str>,
    #[prop(into, optional)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {
        <label class="control toggle" class:disabled=disabled title=hint.unwrap_or("")>
            <input
                type="checkbox"
                prop:checked=value
                prop:disabled=disabled
                on:change=move |ev| on_change.run(event_target_checked(&ev))
            />
            <span>{label}</span>
        </label>
    }
}

/// Grupa przycisków wyboru jednej opcji (segmented control).
#[component]
pub fn Choice<T>(
    label: &'static str,
    options: Vec<(T, String)>,
    #[prop(into)] value: Signal<T>,
    on_change: Callback<T>,
) -> impl IntoView
where
    T: Copy + PartialEq + Send + Sync + 'static,
{
    view! {
        <div class="control choice">
            <span class="label">{label}</span>
            <div class="segmented">
                {options
                    .into_iter()
                    .map(|(opt, text)| {
                        view! {
                            <button
                                type="button"
                                class:active=move || value.get() == opt
                                on:click=move |_| on_change.run(opt)
                            >
                                {text}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}
