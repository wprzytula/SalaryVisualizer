use leptos::prelude::*;

use crate::components::compare::Compare;
use crate::components::inputs::InputsPanel;
use crate::components::results::Results;
use crate::components::tooltip::{TooltipLayer, provide_tooltip};
use crate::state::Mode;

#[component]
pub fn App() -> impl IntoView {
    let inputs = RwSignal::new(crate::url::read());
    provide_context(inputs);
    provide_tooltip();
    Effect::new(move |_| inputs.with(crate::url::write));
    let mode = Memo::new(move |_| inputs.with(|i| i.mode));

    view! {
        <header>
            <div class="header-top">
                <h1>"Wizualizator wynagrodzeń"</h1>
                <crate::theme::ThemeButton />
            </div>
            <nav class="tabs">
                {Mode::ALL
                    .iter()
                    .map(|&m| {
                        view! {
                            <button
                                class:active=move || mode.get() == m
                                on:click=move |_| inputs.update(|i| i.mode = m)
                            >
                                {m.label()}
                            </button>
                        }
                    })
                    .collect_view()}
            </nav>
        </header>
        <main class="layout">
            <InputsPanel />
            {move || match mode.get() {
                Mode::Compare => view! { <Compare /> }.into_any(),
                _ => view! { <Results /> }.into_any(),
            }}
        </main>
        <TooltipLayer />
        <footer>
            "Obliczenia orientacyjne, wg przepisów na wybrany rok. Aplikacja działa w całości w przeglądarce — żadne dane nie są nigdzie wysyłane."
        </footer>
    }
}
