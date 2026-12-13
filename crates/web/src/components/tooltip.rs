//! Wspólny dymek podpowiedzi dla wszystkich wykresów (zamiast natywnego `title`).

use leptos::ev::MouseEvent;
use leptos::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    /// Pierwsza linia pogrubiona, kolejne zwykłe.
    pub lines: Vec<String>,
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy)]
pub struct TooltipCtx(pub RwSignal<Option<Tip>>);

impl TooltipCtx {
    pub fn show(&self, ev: &MouseEvent, lines: Vec<String>) {
        self.0.set(Some(Tip { lines, x: ev.client_x(), y: ev.client_y() }));
    }
    pub fn hide(&self) {
        self.0.set(None);
    }
}

pub fn provide_tooltip() {
    provide_context(TooltipCtx(RwSignal::new(None)));
}

pub fn use_tooltip() -> TooltipCtx {
    expect_context::<TooltipCtx>()
}

/// Warstwa z dymkiem — renderowana raz w aplikacji.
#[component]
pub fn TooltipLayer() -> impl IntoView {
    let tip = use_tooltip().0;
    view! {
        {move || {
            tip.get()
                .map(|t| {
                    // Dymek po prawej od kursora; przy prawej krawędzi okna — po lewej.
                    let vw = window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1200.0);
                    let left = t.x as f64 > vw - 300.0;
                    let style = if left {
                        format!("right:{}px;top:{}px", vw - t.x as f64 + 14.0, t.y + 14)
                    } else {
                        format!("left:{}px;top:{}px", t.x + 14, t.y + 14)
                    };
                    let mut lines = t.lines.into_iter();
                    let head = lines.next().unwrap_or_default();
                    view! {
                        <div class="tooltip" style=style>
                            <strong>{head}</strong>
                            {lines.map(|l| view! { <div>{l}</div> }).collect_view()}
                        </div>
                    }
                })
        }}
    }
}
