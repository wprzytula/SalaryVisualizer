//! Dwa scenariusze obok siebie (np. podwyżka albo oferta B2B vs obecna UoP).

use leptos::prelude::*;
use salary_core::{Group, Money, YearBreakdown};

use super::charts::{group_segments, pct, seg_tip};
use super::tooltip::use_tooltip;
use crate::state::{Inputs, Mode};

#[derive(Clone, Copy)]
pub struct Scenarios {
    pub a: RwSignal<Inputs>,
    pub b: RwSignal<Inputs>,
    pub b_on: RwSignal<bool>,
    pub edit_b: RwSignal<bool>,
}

impl Scenarios {
    /// Scenariusz aktualnie edytowany.
    pub fn active(&self) -> RwSignal<Inputs> {
        if self.edit_b.get() && self.b_on.get() { self.b } else { self.a }
    }
}

/// Opis scenariusza: forma i kwota.
fn describe(i: &Inputs) -> String {
    let amount = i.amount().fmt_pl_zl();
    match i.mode {
        Mode::Uop | Mode::Compare => format!("UoP, {amount} zł brutto"),
        Mode::Zlecenie => format!("Zlecenie, {amount} zł brutto"),
        Mode::B2b => {
            let form = match i.b2b.form {
                salary_core::b2b::TaxForm::Scale => "skala".to_string(),
                salary_core::b2b::TaxForm::Linear => "liniowy".to_string(),
                salary_core::b2b::TaxForm::Lump(r) => format!("ryczałt {}", r.fmt_pl()),
            };
            format!("B2B ({form}), {amount} zł przychodu")
        }
    }
}

/// Przełącznik A/B na górze panelu ustawień.
#[component]
pub fn ScenarioSwitch() -> impl IntoView {
    let sc = expect_context::<Scenarios>();
    view! {
        <div class="scenario-switch">
            {move || {
                if sc.b_on.get() {
                    view! {
                        <div class="segmented scen-tabs">
                            <button
                                class:active=move || !sc.edit_b.get()
                                on:click=move |_| sc.edit_b.set(false)
                            >
                                "Scenariusz A"
                            </button>
                            <button class:active=move || sc.edit_b.get() on:click=move |_| sc.edit_b.set(true)>
                                "Scenariusz B"
                            </button>
                        </div>
                        <div class="scen-actions">
                            <button
                                class="mini"
                                title="Skopiuj ustawienia edytowanego scenariusza do drugiego"
                                on:click=move |_| {
                                    if sc.edit_b.get_untracked() {
                                        sc.a.set(sc.b.get_untracked());
                                    } else {
                                        sc.b.set(sc.a.get_untracked());
                                    }
                                }
                            >
                                {move || if sc.edit_b.get() { "Kopiuj B → A" } else { "Kopiuj A → B" }}
                            </button>
                            <button
                                class="mini"
                                on:click=move |_| {
                                    sc.b_on.set(false);
                                    sc.edit_b.set(false);
                                }
                            >
                                "Usuń scenariusz B"
                            </button>
                        </div>
                    }
                        .into_any()
                } else {
                    view! {
                        <button
                            class="mini add-scenario"
                            title="Porównaj dwa warianty, np. podwyżkę albo ofertę B2B z obecną umową"
                            on:click=move |_| {
                                sc.b.set(sc.a.get_untracked());
                                sc.b_on.set(true);
                                sc.edit_b.set(true);
                            }
                        >
                            "+ Porównaj z drugim scenariuszem"
                        </button>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

/// `higher_is_better`: `None` — różnica bez oceny (np. koszt pracodawcy).
fn row(label: &'static str, a: Money, b: Money, higher_is_better: Option<bool>) -> impl IntoView {
    let diff = b - a;
    let class = if diff == Money::ZERO || higher_is_better.is_none() {
        ""
    } else if (diff > Money::ZERO) == higher_is_better.unwrap_or(true) {
        "better"
    } else {
        "worse"
    };
    let sign = if diff > Money::ZERO { "+" } else { "" };
    view! {
        <tr>
            <th>{label}</th>
            <td>{a.fmt_pl()}</td>
            <td>{b.fmt_pl()}</td>
            <td class=format!("diff {class}")>{format!("{sign}{}", diff.fmt_pl())}</td>
        </tr>
    }
}

/// Karta porównania scenariuszy A i B.
#[component]
pub fn ScenarioCompare() -> impl IntoView {
    let sc = expect_context::<Scenarios>();
    let tip = use_tooltip();
    let ya = Memo::new(move |_| sc.a.with(|i| i.compute()));
    let yb = Memo::new(move |_| sc.b.with(|i| i.compute()));
    let la = Signal::derive(move || sc.a.with(describe));
    let lb = Signal::derive(move || sc.b.with(describe));
    view! {
        <section class="card scenario-card">
            <h2>"Scenariusz A a scenariusz B"</h2>
            <p class="sub">
                <span class="tag a">"A"</span>
                {la}
                " · "
                <span class="tag b">"B"</span>
                {lb}
            </p>
            <div class="compare-bars">
                {move || {
                    let (a, b) = (ya.get(), yb.get());
                    let max = a.total_cost().max(b.total_cost());
                    [("A", a), ("B", b)]
                        .into_iter()
                        .map(|(name, y)| {
                            let comps: Vec<_> = y
                                .totals()
                                .into_iter()
                                .map(|c| salary_core::Component { amount: c.amount.mul_frac(1, 12), ..c })
                                .collect();
                            let total = y.total_cost().mul_frac(1, 12);
                            let segs = group_segments(&comps);
                            view! {
                                <div class="compare-row">
                                    <div class="compare-label">
                                        <strong>{format!("Scenariusz {name}")}</strong>
                                        <span class="net">{format!("{} zł na rękę", y.net().mul_frac(1, 12).fmt_pl())}</span>
                                    </div>
                                    <div class="bar" style:width=format!("{}%", pct(y.total_cost(), max))>
                                        {segs
                                            .into_iter()
                                            .map(|s| {
                                                let lines = seg_tip(&s, total);
                                                view! {
                                                    <div
                                                        class="seg"
                                                        style:width=format!("{}%", pct(s.value, total))
                                                        style:background=s.color
                                                        on:mousemove=move |ev| tip.show(&ev, lines.clone())
                                                        on:mouseleave=move |_| tip.hide()
                                                    ></div>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()
                }}
            </div>
            <div class="table-wrap">
                {move || {
                    let (a, b) = (ya.get(), yb.get());
                    let m = |y: &YearBreakdown, f: fn(&YearBreakdown) -> Money| f(y).mul_frac(1, 12);
                    view! {
                        <table class="scenario-table">
                            <thead>
                                <tr>
                                    <th>"Średnio miesięcznie"</th>
                                    <th>"A"</th>
                                    <th>"B"</th>
                                    <th>"Różnica (B − A)"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {row("Koszt pracodawcy / przychód", m(&a, |y| y.total_cost()), m(&b, |y| y.total_cost()), None)}
                                {row("Brutto / przychód", m(&a, |y| y.gross()), m(&b, |y| y.gross()), Some(true))}
                                {row("Na rękę", m(&a, |y| y.net()), m(&b, |y| y.net()), Some(true))}
                                {row("Emerytura — I filar", m(&a, |y| y.group(Group::Pension)), m(&b, |y| y.group(Group::Pension)), Some(true))}
                                {row("Emerytura — III filar", m(&a, |y| y.group(Group::Savings)), m(&b, |y| y.group(Group::Savings)), Some(true))}
                                {row("Benefity", m(&a, |y| y.group(Group::Benefits)), m(&b, |y| y.group(Group::Benefits)), Some(true))}
                                {row("Daniny (US, NFZ, ZUS)", m(&a, |y| y.group(Group::Tax)), m(&b, |y| y.group(Group::Tax)), Some(false))}
                                <tr class="strong">
                                    <th>"Na rękę rocznie"</th>
                                    <td>{a.net().fmt_pl()}</td>
                                    <td>{b.net().fmt_pl()}</td>
                                    {
                                        let d = b.net() - a.net();
                                        let class = if d > Money::ZERO { "better" } else if d < Money::ZERO { "worse" } else { "" };
                                        let sign = if d > Money::ZERO { "+" } else { "" };
                                        view! { <td class=format!("diff {class}")>{format!("{sign}{}", d.fmt_pl())}</td> }
                                    }
                                </tr>
                            </tbody>
                        </table>
                    }
                }}
            </div>
        </section>
    }
}
