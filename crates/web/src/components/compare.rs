//! Porównanie form zatrudnienia przy tym samym koszcie za dzień pracy.

use leptos::prelude::*;
use salary_core::compare::{CompareRow, Variant};
use salary_core::{Component, ComponentKind, Money};

use super::charts::{fmt_pct, group_segments, has_employer, pct, segments};
use super::controls::Choice;
use crate::i18n::pl;
use crate::state::Inputs;

fn variant_label(v: Variant) -> String {
    match v {
        Variant::Uop => "Umowa o pracę".into(),
        Variant::Zlecenie => "Umowa zlecenie".into(),
        Variant::B2b(f) => format!("B2B — {}", pl::tax_form(f)),
    }
}

fn avg_components(r: &CompareRow) -> Vec<Component> {
    r.year.totals().into_iter().map(|c| Component { amount: c.amount.mul_frac(1, 12), ..c }).collect()
}

#[component]
pub fn Compare() -> impl IntoView {
    let inputs = expect_context::<RwSignal<Inputs>>();
    let rows = Memo::new(move |_| inputs.with(|i| i.compare()));
    let grouped = Signal::derive(move || inputs.with(|i| i.grouped));
    let best_net = Memo::new(move |_| rows.with(|r| r.iter().map(|x| x.year.net()).max().unwrap_or(Money::ZERO)));

    view! {
        <div class="results">
            <section class="card">
                <div class="card-head">
                    <h2>"Na rękę — średnio miesięcznie"</h2>
                    <Choice
                        label=""
                        options=vec![(false, "Szczegółowo".to_string()), (true, "Zgrupowane".to_string())]
                        value=grouped
                        on_change=Callback::new(move |g| inputs.update(|i| i.grouped = g))
                    />
                </div>
                <p class="sub">
                    "Ten sam koszt pracodawcy/klienta za dzień pracy. Na UoP urlop jest płatny; na zleceniu i B2B dni wolne nie są opłacane."
                </p>
                <div class="compare-bars">
                    {move || {
                        let rs = rows.get();
                        let max = rs.iter().map(|r| r.year.total_cost()).max().unwrap_or(Money::ZERO);
                        let best = best_net.get();
                        rs.iter()
                            .map(|r| {
                                let comps = avg_components(r);
                                let wp = has_employer(&comps);
                                let segs = if grouped.get() { group_segments(&comps) } else { segments(&comps, wp) };
                                let total = r.year.total_cost().mul_frac(1, 12);
                                let net = r.year.net().mul_frac(1, 12);
                                let width = pct(r.year.total_cost(), max);
                                let is_best = r.year.net() == best;
                                view! {
                                    <div class="compare-row" class:best=is_best>
                                        <div class="compare-label">
                                            <strong>{variant_label(r.variant)}</strong>
                                            <span class="net">{net.fmt_pl()}" zł"</span>
                                        </div>
                                        <div class="bar" style:width=format!("{width}%")>
                                            {segs
                                                .into_iter()
                                                .map(|s| {
                                                    let p = pct(s.value, total);
                                                    let title = format!(
                                                        "{}: {} zł ({})",
                                                        s.label,
                                                        s.value.fmt_pl(),
                                                        fmt_pct(p),
                                                    );
                                                    view! {
                                                        <div
                                                            class="seg"
                                                            style:width=format!("{p}%")
                                                            style:background=s.color
                                                            title=title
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
                <ul class="legend inline small">
                    {move || {
                        if grouped.get() {
                            salary_core::Group::ALL
                                .into_iter()
                                .map(|g| {
                                    view! {
                                        <li>
                                            <i style:background=super::colors::group_color(g)></i>
                                            {pl::group(g)}
                                        </li>
                                    }
                                })
                                .collect_view()
                                .into_any()
                        } else {
                            [
                                ComponentKind::Net,
                                ComponentKind::Ppk,
                                ComponentKind::Pension,
                                ComponentKind::Disability,
                                ComponentKind::Sickness,
                                ComponentKind::Accident,
                                ComponentKind::LaborFund,
                                ComponentKind::Health,
                                ComponentKind::Pit,
                                ComponentKind::BusinessCosts,
                            ]
                                .into_iter()
                                .map(|k| {
                                    view! {
                                        <li>
                                            <i style:background=super::colors::color(
                                                k,
                                                salary_core::Payer::Worker,
                                            )></i>
                                            {pl::kind(k)}
                                        </li>
                                    }
                                })
                                .collect_view()
                                .into_any()
                        }
                    }}
                </ul>
            </section>
            <section class="card">
                <h2>"Zestawienie roczne"</h2>
                <div class="table-wrap">
                    <table>
                        <thead>
                            <tr>
                                <th></th>
                                <th>"Koszt roczny"</th>
                                <th>"Brutto / przychód mies."</th>
                                <th>"Na rękę mies."</th>
                                <th>"Na rękę rocznie"</th>
                                <th>"Dni pracy"</th>
                                <th>"Netto za dzień pracy"</th>
                                <th>"Emerytalna rocznie"</th>
                                <th>"Udział netto"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {move || {
                                let best = best_net.get();
                                rows.get()
                                    .iter()
                                    .map(|r| {
                                        let y = &r.year;
                                        view! {
                                            <tr class:best=y.net() == best>
                                                <th>{variant_label(r.variant)}</th>
                                                <td>{y.total_cost().fmt_pl_zl()}</td>
                                                <td>{y.gross().mul_frac(1, 12).fmt_pl()}</td>
                                                <td class="sum">{y.net().mul_frac(1, 12).fmt_pl()}</td>
                                                <td>{y.net().fmt_pl_zl()}</td>
                                                <td>{r.worked_days}</td>
                                                <td>{r.net_per_worked_day().fmt_pl()}</td>
                                                <td>{y.amount(ComponentKind::Pension).fmt_pl_zl()}</td>
                                                <td>{fmt_pct(pct(y.net(), y.total_cost()))}</td>
                                            </tr>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </tbody>
                    </table>
                </div>
                <p class="sub note">
                    "Uwaga: na zleceniu i B2B nie przysługuje płatny urlop ani (bez dobrowolnej składki) zasiłek chorobowy. Niższa składka emerytalna na B2B oznacza niższą przyszłą emeryturę. PPK na zleceniu liczone jak na UoP."
                </p>
            </section>
        </div>
    }
}
