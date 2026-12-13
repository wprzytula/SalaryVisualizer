//! Poziomy pasek podzielony na składniki + legenda z kwotami.

use leptos::prelude::*;
use salary_core::Money;

use super::{Segment, fmt_pct, pct, seg_tip};
use crate::components::tooltip::use_tooltip;

#[component]
pub fn StackedBar(#[prop(into)] segments: Signal<Vec<Segment>>) -> impl IntoView {
    let total = move || segments.with(|s| s.iter().map(|x| x.value).sum::<Money>());
    let tip = use_tooltip();
    view! {
        <div class="stacked-bar">
            <div class="bar">
                {move || {
                    let t = total();
                    segments
                        .get()
                        .into_iter()
                        .map(|s| {
                            let p = pct(s.value, t);
                            let lines = seg_tip(&s, t);
                            view! {
                                <div
                                    class="seg"
                                    style:width=format!("{p}%")
                                    style:background=s.color
                                    on:mousemove=move |ev| tip.show(&ev, lines.clone())
                                    on:mouseleave=move |_| tip.hide()
                                >
                                    {(p >= 7.0).then(|| view! { <span>{fmt_pct(p)}</span> })}
                                </div>
                            }
                        })
                        .collect_view()
                }}
            </div>
            <ul class="legend">
                {move || {
                    let t = total();
                    segments
                        .get()
                        .into_iter()
                        .map(|s| {
                            let lines = seg_tip(&s, t);
                            view! {
                                <li
                                    on:mousemove=move |ev| tip.show(&ev, lines.clone())
                                    on:mouseleave=move |_| tip.hide()
                                >
                                    <i style:background=s.color></i>
                                    <span class="name">{s.label.clone()}</span>
                                    <span class="amount">{s.value.fmt_pl()}" zł"</span>
                                    <span class="share">{fmt_pct(pct(s.value, t))}</span>
                                </li>
                            }
                        })
                        .collect_view()
                }}
            </ul>
        </div>
    }
}
