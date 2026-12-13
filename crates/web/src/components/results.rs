//! Wyniki dla jednej formy zatrudnienia: podsumowanie, wykresy, tabela.

use leptos::prelude::*;
use salary_core::{Component, Group, Money, YearBreakdown};

use super::charts::curve::{CurvePoint, NetCurve};
use super::charts::donut::Donut;
use super::charts::monthly::MonthlyChart;
use super::charts::sankey::Sankey;
use super::charts::stacked_bar::StackedBar;
use super::charts::{fmt_pct, group_segments, has_employer, pct, segments};
use super::controls::Choice;
use crate::export::{CsvDownload, SvgDownload, csv_money};
use crate::i18n::pl;
use crate::state::{Inputs, Mode};

/// Roczne sumy podzielone przez 12 — „przeciętny miesiąc”.
fn monthly_avg(year: &YearBreakdown) -> Vec<Component> {
    year.totals().into_iter().map(|c| Component { amount: c.amount.mul_frac(1, 12), ..c }).collect()
}

#[component]
pub fn Results() -> impl IntoView {
    let inputs = expect_context::<RwSignal<Inputs>>();
    let year = Memo::new(move |_| inputs.with(|i| i.compute()));
    let is_b2b = Memo::new(move |_| inputs.with(|i| i.is_b2b()));
    let with_payer = Signal::derive(move || year.with(|y| has_employer(&y.totals())));
    let yearly = Signal::derive(move || inputs.with(|i| i.yearly));
    let avg = Memo::new(move |_| year.with(|y| if yearly.get() { y.totals() } else { monthly_avg(y) }));
    let grouped = Signal::derive(move || inputs.with(|i| i.grouped));
    let segs = Signal::derive(move || {
        avg.with(|a| if grouped.get() { group_segments(a) } else { segments(a, with_payer.get()) })
    });

    let curve = Memo::new(move |_| {
        inputs.with(|i| {
            let current = if i.is_b2b() { i.b2b.revenue } else { i.emp.gross };
            let max = (current.as_f64_zl() * 2.0).max(20_000.0);
            let n = 80;
            (0..=n)
                .map(|k| {
                    let x = max * k as f64 / n as f64;
                    let mut j = i.clone();
                    let m = Money::grosze((x * 100.0) as i64);
                    if j.is_b2b() {
                        j.b2b.revenue = m;
                    } else {
                        j.emp.gross = m;
                    }
                    let y = j.compute();
                    CurvePoint {
                        x,
                        net: y.net().as_f64_zl() / 12.0,
                        cost: y.total_cost().as_f64_zl() / 12.0,
                        tax: y.group(Group::Tax).as_f64_zl() / 12.0,
                    }
                })
                .collect::<Vec<_>>()
        })
    });
    let current_x = Signal::derive(move || {
        inputs.with(|i| if i.is_b2b() { i.b2b.revenue } else { i.emp.gross }.as_f64_zl())
    });

    view! {
        <div class="results">
            <SummaryCards year=year is_b2b=is_b2b />
            <section class="card">
                <div class="card-head">
                <h2>
                    {move || {
                        if yearly.get() {
                            "Dokąd płyną pieniądze — cały rok"
                        } else {
                            "Dokąd płyną pieniądze — przeciętny miesiąc"
                        }
                    }}
                </h2>
                <SvgDownload name="przeplyw-pieniedzy" />
                </div>
                <Sankey
                    components=avg
                    source_label=Signal::derive(move || {
                        if is_b2b.get() { "Przychód z faktur" } else { "Koszt pracodawcy" }
                    })
                />
            </section>
            <section class="card">
                <div class="card-head">
                    <h2>
                        {move || {
                            if yearly.get() {
                                "Na co idą pieniądze — cały rok"
                            } else {
                                "Na co idą pieniądze — przeciętny miesiąc"
                            }
                        }}
                    </h2>
                    <div class="head-controls">
                        <Choice
                            label=""
                            options=vec![(false, "Miesiąc".to_string()), (true, "Rok".to_string())]
                            value=yearly
                            on_change=Callback::new(move |v| inputs.update(|i| i.yearly = v))
                        />
                        <Choice
                            label=""
                            options=vec![(false, "Szczegółowo".to_string()), (true, "Zgrupowane".to_string())]
                            value=grouped
                            on_change=Callback::new(move |g| inputs.update(|i| i.grouped = g))
                        />
                    </div>
                </div>
                <p class="sub">
                    {move || {
                        if is_b2b.get() {
                            "Cały pasek to Twój miesięczny przychód z faktur."
                        } else {
                            "Cały pasek to całkowity koszt pracodawcy (brutto + składki pracodawcy)."
                        }
                    }}
                </p>
                <StackedBar segments=segs />
            </section>
            <div class="row">
                <section class="card">
                    <div class="card-head">
                        <h2>"Struktura"</h2>
                        <SvgDownload name="struktura" />
                    </div>
                    <Donut
                        segments=segs
                        center_label=Signal::derive(|| "na rękę".to_string())
                        center_value=Signal::derive(move || {
                            year.with(|y| fmt_pct(pct(y.net(), y.total_cost())))
                        })
                    />
                </section>
                <section class="card grow">
                    <div class="card-head">
                        <h2>"Miesiąc po miesiącu"</h2>
                        <SvgDownload name="miesiac-po-miesiacu" />
                    </div>
                    <p class="sub">
                        "32% — próg podatkowy przekroczony; 30× — osiągnięty limit składek emerytalno-rentowych; 50%↓ — wyczerpany limit kosztów autorskich."
                    </p>
                    <MonthlyChart year=year with_payer=with_payer grouped=grouped />
                </section>
            </div>
            <section class="card">
                <div class="card-head">
                    <h2>"Na rękę a wysokość wynagrodzenia"</h2>
                    <SvgDownload name="netto-a-brutto" />
                </div>
                <NetCurve
                    points=curve
                    current_x=current_x
                    x_label=if inputs.with_untracked(|i| i.mode == Mode::B2b) {
                        "Przychód miesięcznie"
                    } else {
                        "Brutto miesięcznie"
                    }
                />
            </section>
            <MonthTable year=year with_payer=with_payer />
        </div>
    }
}

#[component]
fn SummaryCards(#[prop(into)] year: Signal<YearBreakdown>, #[prop(into)] is_b2b: Signal<bool>) -> impl IntoView {
    let card = |label: &'static str, value: Signal<String>, sub: Signal<String>, class: &'static str| {
        view! {
            <div class=format!("stat {class}")>
                <div class="stat-label">{label}</div>
                <div class="stat-value">{value}</div>
                <div class="stat-sub">{sub}</div>
            </div>
        }
    };
    let net_m = Signal::derive(move || year.with(|y| format!("{} zł", y.net().mul_frac(1, 12).fmt_pl())));
    let net_y = Signal::derive(move || {
        year.with(|y| {
            let ikze = y.amount(salary_core::ComponentKind::Ikze);
            if ikze > salary_core::Money::ZERO {
                format!("rocznie {} zł · plus IKZE {} zł", y.net().fmt_pl_zl(), ikze.fmt_pl_zl())
            } else {
                format!("rocznie {} zł", y.net().fmt_pl_zl())
            }
        })
    });
    let first = Signal::derive(move || {
        year.with(|y| {
            let a = y.months[0].net();
            let b = y.months[11].net();
            if a == b { format!("{} zł", a.fmt_pl_zl()) } else { format!("{} → {} zł", a.fmt_pl_zl(), b.fmt_pl_zl()) }
        })
    });
    let cost_m = Signal::derive(move || year.with(|y| format!("{} zł", y.total_cost().mul_frac(1, 12).fmt_pl())));
    let cost_sub = Signal::derive(move || {
        year.with(|y| {
            if is_b2b.get() {
                format!("rocznie {} zł", y.total_cost().fmt_pl_zl())
            } else {
                format!("brutto {} zł", y.gross().mul_frac(1, 12).fmt_pl())
            }
        })
    });
    let share = Signal::derive(move || year.with(|y| fmt_pct(pct(y.net(), y.total_cost()))));
    let share_sub = Signal::derive(move || {
        year.with(|y| {
            let tax = y.group(Group::Tax);
            let of = if is_b2b.get() { "przychodu" } else { "kosztu" };
            format!("daniny: {} {of} ({} zł/rok)", fmt_pct(pct(tax, y.total_cost())), tax.fmt_pl_zl())
        })
    });
    view! {
        <div class="stats">
            {card("Na rękę — średnio miesięcznie", net_m, net_y, "primary")}
            {card(
                "Na rękę: styczeń → grudzień",
                first,
                Signal::derive(move || {
                    year.with(|y| {
                        let min = y.months.iter().map(|m| m.net()).min().unwrap_or_default();
                        let max = y.months.iter().map(|m| m.net()).max().unwrap_or_default();
                        if min == max {
                            "takie samo co miesiąc".to_string()
                        } else {
                            format!("od {} do {} zł", min.fmt_pl_zl(), max.fmt_pl_zl())
                        }
                    })
                }),
                "compact",
            )}
            {move || {
                card(
                    if is_b2b.get() { "Przychód miesięcznie" } else { "Koszt pracodawcy miesięcznie" },
                    cost_m,
                    cost_sub,
                    "",
                )
            }}
            {move || {
                card(
                    if is_b2b.get() { "Udział netto w przychodzie" } else { "Udział netto w koszcie" },
                    share,
                    share_sub,
                    "",
                )
            }}
        </div>
    }
}

#[component]
fn MonthTable(#[prop(into)] year: Signal<YearBreakdown>, #[prop(into)] with_payer: Signal<bool>) -> impl IntoView {
    view! {
        <section class="card">
            <details>
                <summary>
                    <h2>"Tabela miesięczna"</h2>
                    <CsvDownload name="tabela-miesieczna" rows=Callback::new(move |_| year.with_untracked(|y| table_csv(y, with_payer.get_untracked()))) />
                </summary>
                <div class="table-wrap">
                    {move || {
                        let y = year.get();
                        let wp = with_payer.get();
                        let totals = y.totals();
                        let header = pl::MONTHS
                            .iter()
                            .map(|m| view! { <th>{*m}</th> })
                            .collect_view();
                        let detail_row = |label: &'static str, f: fn(&salary_core::TaxDetails) -> Money| {
                            let cells = y
                                .months
                                .iter()
                                .map(|m| view! { <td>{f(&m.details).fmt_pl()}</td> })
                                .collect_view();
                            let sum = f(&y.details_sum());
                            view! {
                                <tr class="detail">
                                    <th>{label}</th>
                                    {cells}
                                    <td class="sum">{sum.fmt_pl()}</td>
                                </tr>
                            }
                        };
                        let rows = totals
                            .iter()
                            .map(|t| {
                                let cells = y
                                    .months
                                    .iter()
                                    .map(|m| view! { <td>{m.amount_by(t.kind, t.payer).fmt_pl()}</td> })
                                    .collect_view();
                                view! {
                                    <tr>
                                        <th>{pl::component(t.kind, t.payer, wp)}</th>
                                        {cells}
                                        <td class="sum">{t.amount.fmt_pl()}</td>
                                    </tr>
                                }
                            })
                            .collect_view();
                        let gross_cells = y
                            .months
                            .iter()
                            .map(|m| view! { <td>{m.gross.fmt_pl()}</td> })
                            .collect_view();
                        let total_cells = y
                            .months
                            .iter()
                            .map(|m| view! { <td>{m.total_cost().fmt_pl()}</td> })
                            .collect_view();
                        view! {
                            <table>
                                <thead>
                                    <tr>
                                        <th></th>
                                        {header}
                                        <th>"Rok"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    <tr class="strong">
                                        <th>"Brutto / przychód"</th>
                                        {gross_cells}
                                        <td class="sum">{y.gross().fmt_pl()}</td>
                                    </tr>
                                    {rows}
                                    <tr class="strong">
                                        <th>"Koszt całkowity"</th>
                                        {total_cells}
                                        <td class="sum">{y.total_cost().fmt_pl()}</td>
                                    </tr>
                                    {detail_row("Koszty uzyskania (zwykłe)", |d| d.kup_standard)}
                                    {detail_row("Koszty autorskie 50%", |d| d.kup_creative)}
                                    {detail_row("Przychód zwolniony (ulga dla młodych)", |d| d.exempt_revenue)}
                                    {detail_row("Odliczenie IKZE", |d| d.ikze_deducted)}
                                    {detail_row("Podstawa opodatkowania", |d| d.tax_base)}
                                </tbody>
                            </table>
                        }
                    }}
                </div>
            </details>
        </section>
    }
}

/// Tabela miesięczna jako wiersze CSV.
fn table_csv(y: &YearBreakdown, wp: bool) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut head = vec![String::new()];
    head.extend(pl::MONTHS_FULL.iter().map(|m| m.to_string()));
    head.push("Rok".into());
    rows.push(head);
    let mut line = |label: String, vals: Vec<Money>, sum: Money| {
        let mut r = vec![label];
        r.extend(vals.into_iter().map(csv_money));
        r.push(csv_money(sum));
        rows.push(r);
    };
    line("Brutto / przychód".into(), y.months.iter().map(|m| m.gross).collect(), y.gross());
    for t in y.totals() {
        line(pl::component(t.kind, t.payer, wp), y.months.iter().map(|m| m.amount_by(t.kind, t.payer)).collect(), t.amount);
    }
    line("Koszt całkowity".into(), y.months.iter().map(|m| m.total_cost()).collect(), y.total_cost());
    let d = y.details_sum();
    let details: [(&str, fn(&salary_core::TaxDetails) -> Money); 5] = [
        ("Koszty uzyskania (zwykłe)", |d| d.kup_standard),
        ("Koszty autorskie 50%", |d| d.kup_creative),
        ("Przychód zwolniony (ulga dla młodych)", |d| d.exempt_revenue),
        ("Odliczenie IKZE", |d| d.ikze_deducted),
        ("Podstawa opodatkowania", |d| d.tax_base),
    ];
    for (label, f) in details {
        line(label.into(), y.months.iter().map(|m| f(&m.details)).collect(), f(&d));
    }
    rows
}
