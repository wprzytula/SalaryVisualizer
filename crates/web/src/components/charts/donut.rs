//! Wykres pierścieniowy.

use std::f64::consts::PI;

use leptos::prelude::*;
use salary_core::Money;

use super::{Segment, pct, seg_tip};
use crate::components::tooltip::use_tooltip;

fn arc_path(cx: f64, cy: f64, r_out: f64, r_in: f64, a0: f64, a1: f64) -> String {
    // Kąty od góry, zgodnie z ruchem wskazówek zegara.
    let p = |r: f64, a: f64| (cx + r * (a - PI / 2.0).cos(), cy + r * (a - PI / 2.0).sin());
    let large = if a1 - a0 > PI { 1 } else { 0 };
    let (x0, y0) = p(r_out, a0);
    let (x1, y1) = p(r_out, a1);
    let (x2, y2) = p(r_in, a1);
    let (x3, y3) = p(r_in, a0);
    format!(
        "M{x0:.3},{y0:.3} A{r_out},{r_out} 0 {large} 1 {x1:.3},{y1:.3} L{x2:.3},{y2:.3} A{r_in},{r_in} 0 {large} 0 {x3:.3},{y3:.3} Z"
    )
}

#[component]
pub fn Donut(
    #[prop(into)] segments: Signal<Vec<Segment>>,
    /// Tekst w środku (np. „na rękę”).
    #[prop(into)]
    center_label: Signal<String>,
    #[prop(into)] center_value: Signal<String>,
) -> impl IntoView {
    let tip = use_tooltip();
    view! {
        <svg class="donut chart" viewBox="0 0 200 200" role="img">
            {move || {
                let segs = segments.get();
                let total: Money = segs.iter().map(|s| s.value).sum();
                let mut a = 0.0;
                segs.into_iter()
                    .map(|s| {
                        let frac = pct(s.value, total) / 100.0;
                        // Pełny okrąg nie da się narysować jednym łukiem — minimalnie skracamy.
                        let sweep = (frac * 2.0 * PI).min(2.0 * PI - 1e-4);
                        let d = arc_path(100.0, 100.0, 95.0, 58.0, a, a + sweep);
                        a += frac * 2.0 * PI;
                        let lines = seg_tip(&s, total);
                        view! {
                            <path
                                d=d
                                fill=s.color
                                class="donut-seg"
                                on:mousemove=move |ev| tip.show(&ev, lines.clone())
                                on:mouseleave=move |_| tip.hide()
                            />
                        }
                    })
                    .collect_view()
            }}
            <text x="100" y="94" text-anchor="middle" class="donut-label">
                {center_label}
            </text>
            <text x="100" y="116" text-anchor="middle" class="donut-value">
                {center_value}
            </text>
        </svg>
    }
}
