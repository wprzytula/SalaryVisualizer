use leptos::context::Provider;
use leptos::prelude::*;

use crate::components::compare::Compare;
use crate::components::inputs::InputsPanel;
use crate::components::results::Results;
use crate::components::scenarios::{ScenarioCompare, Scenarios};
use crate::components::tooltip::{TooltipLayer, provide_tooltip};
use crate::state::Mode;

#[component]
pub fn App() -> impl IntoView {
    let (a, b) = crate::url::read();
    let sc = Scenarios {
        b_on: RwSignal::new(b.is_some()),
        edit_b: RwSignal::new(false),
        b: RwSignal::new(b.unwrap_or_else(|| a.clone())),
        a: RwSignal::new(a),
    };
    provide_context(sc);
    provide_tooltip();
    Effect::new(move |_| {
        let b_on = sc.b_on.get();
        sc.a.with(|a| sc.b.with(|b| crate::url::write(a, b_on.then_some(b))));
    });
    // Panel, zakładki i wykresy działają na scenariuszu aktualnie edytowanym.
    let active = Memo::new(move |_| sc.active());
    let mode = Memo::new(move |_| active.get().with(|i| i.mode));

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
                                on:click=move |_| active.get_untracked().update(|i| i.mode = m)
                            >
                                {m.label()}
                            </button>
                        }
                    })
                    .collect_view()}
            </nav>
        </header>
        <main class="layout">
            {move || {
                let inputs = active.get();
                view! {
                    <Provider value=inputs>
                        <InputsPanel />
                    </Provider>
                }
            }}
            <div class="results-col">
                <Show when=move || sc.b_on.get()>
                    <ScenarioCompare />
                </Show>
                {move || {
                    let inputs = active.get();
                    let m = mode.get();
                    view! {
                        <Provider value=inputs>
                            {match m {
                                Mode::Compare => view! { <Compare /> }.into_any(),
                                _ => view! { <Results /> }.into_any(),
                            }}
                        </Provider>
                    }
                }}
            </div>
        </main>
        <TooltipLayer />
        <footer>
            "Obliczenia orientacyjne, wg przepisów na wybrany rok. Aplikacja działa w całości w przeglądarce — żadne dane nie są nigdzie wysyłane."
        </footer>
    }
}
