//! Kolumny skumulowane dla 12 miesięcy — pokazuje próg 32%, limit 30-krotności
//! i wyczerpanie limitu kosztów autorskich.

use leptos::prelude::*;
use salary_core::{Money, YearBreakdown};

use super::{group_segments, segments};
use crate::components::tooltip::use_tooltip;
use crate::i18n::pl;

const W: f64 = 640.0;
const H: f64 = 300.0;
const LEFT: f64 = 56.0;
const BOTTOM: f64 = 58.0;
const TOP: f64 = 10.0;

/// Zaokrąglenie skali osi w górę do „ładnej” wartości.
pub fn nice_max(v: f64) -> f64 {
    if v <= 0.0 {
        return 1.0;
    }
    let mag = 10f64.powf(v.log10().floor());
    for m in [1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0] {
        if v <= m * mag {
            return m * mag;
        }
    }
    10.0 * mag
}

pub fn fmt_axis(v: f64) -> String {
    if v >= 1_000_000.0 {
        let m = v / 1_000_000.0;
        if (m - m.round()).abs() < 1e-9 { format!("{m:.0} mln") } else { format!("{} mln", format!("{m:.1}").replace('.', ",")) }
    } else if v >= 1000.0 {
        let k = v / 1000.0;
        if (k - k.round()).abs() < 1e-9 { format!("{k:.0} tys.") } else { format!("{} tys.", format!("{k:.1}").replace('.', ",")) }
    } else {
        format!("{v:.0}")
    }
}

#[component]
pub fn MonthlyChart(
    #[prop(into)] year: Signal<YearBreakdown>,
    #[prop(into)] with_payer: Signal<bool>,
    #[prop(into)] grouped: Signal<bool>,
) -> impl IntoView {
    let tip = use_tooltip();
    view! {
        <svg class="monthly chart" viewBox=format!("0 0 {W} {H}") role="img">
            {move || {
                let y = year.get();
                let wp = with_payer.get();
                let grp = grouped.get();
                let max = y.months.iter().map(|m| m.total_cost()).max().unwrap_or(Money::ZERO).as_f64_zl();
                let max = nice_max(max);
                let plot_h = H - BOTTOM - TOP;
                let col_w = (W - LEFT) / 12.0;
                let sy = move |v: f64| TOP + plot_h - v / max * plot_h;
                let grid = (0..=4)
                    .map(|k| {
                        let v = max * k as f64 / 4.0;
                        let yy = sy(v);
                        view! {
                            <line x1=LEFT x2=W y1=yy y2=yy class="grid" />
                            <text x=LEFT - 6.0 y=yy + 4.0 text-anchor="end" class="axis">
                                {fmt_axis(v)}
                            </text>
                        }
                    })
                    .collect_view();
                let cols = y
                    .months
                    .iter()
                    .enumerate()
                    .map(|(idx, m)| {
                        let x = LEFT + idx as f64 * col_w + col_w * 0.15;
                        let w = col_w * 0.7;
                        let mut acc = 0.0;
                        let segs = if grp { group_segments(&m.components) } else { segments(&m.components, wp) };
                        let mut lines = vec![pl::MONTHS_FULL[idx].to_string()];
                        lines.extend(segs.iter().map(|s| format!("{}: {} zł", s.label, s.value.fmt_pl())));
                        lines.push(format!("Razem: {} zł", m.total_cost().fmt_pl()));
                        let rects = segs
                            .into_iter()
                            .map(|s| {
                                let v = s.value.as_f64_zl();
                                let y0 = sy(acc + v);
                                let h = sy(acc) - y0;
                                acc += v;
                                view! { <rect x=x y=y0 width=w height=h.max(0.0) fill=s.color /> }
                            })
                            .collect_view();
                        let mut marks = Vec::new();
                        if m.details.second_bracket {
                            marks.push("32%");
                        }
                        if m.details.zus_capped {
                            marks.push("30×");
                        }
                        if m.details.creative_capped {
                            marks.push("50%↓");
                        }
                        view! {
                            <g class="month-col">
                                {rects}
                                <rect
                                    class="hit"
                                    x=LEFT + idx as f64 * col_w
                                    y=TOP
                                    width=col_w
                                    height=plot_h
                                    on:mousemove=move |ev| tip.show(&ev, lines.clone())
                                    on:mouseleave=move |_| tip.hide()
                                />
                                <text x=x + w / 2.0 y=H - BOTTOM + 16.0 text-anchor="middle" class="axis">
                                    {pl::MONTHS[idx]}
                                </text>
                                {marks
                                    .into_iter()
                                    .enumerate()
                                    .map(|(k, t)| {
                                        view! {
                                            <text
                                                x=x + w / 2.0
                                                y=H - BOTTOM + 29.0 + k as f64 * 11.0
                                                text-anchor="middle"
                                                class="mark"
                                            >
                                                {t}
                                            </text>
                                        }
                                    })
                                    .collect_view()}
                            </g>
                        }
                    })
                    .collect_view();
                view! {
                    {grid}
                    {cols}
                }
            }}
        </svg>
    }
}
