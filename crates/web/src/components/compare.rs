//! Porównanie form zatrudnienia przy tym samym koszcie za dzień pracy.

use leptos::prelude::*;
use salary_core::compare::{CompareBasis, CompareRow, Variant};
use salary_core::{Component, ComponentKind, Money};

use super::charts::{fmt_pct, group_segments, has_employer, pct, seg_tip, segments};
use super::tooltip::use_tooltip;
use super::controls::Choice;
use crate::export::{CsvDownload, csv_money};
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
    let tip = use_tooltip();
    let grouped = Signal::derive(move || inputs.with(|i| i.grouped));
    // Najlepsza forma: przy tym samym koszcie — najwyższe netto; przy tym samym netto — najniższy koszt.
    let best = Memo::new(move |_| {
        let same_net = inputs.with(|i| i.compare_basis) == CompareBasis::SameNet;
        rows.with(|r| {
            if same_net {
                r.iter().min_by_key(|x| x.year.total_cost()).map(|x| x.variant)
            } else {
                r.iter().max_by_key(|x| x.year.net()).map(|x| x.variant)
            }
        })
    });

    view! {
        <div class="results">
            <section class="card">
                <div class="card-head">
                    <h2>
                        {move || {
                            if inputs.with(|i| i.compare_basis) == CompareBasis::SameNet {
                                "Koszt tego samego netto — średnio miesięcznie"
                            } else {
                                "Na rękę — średnio miesięcznie"
                            }
                        }}
                    </h2>
                    <Choice
                        label=""
                        options=vec![(false, "Szczegółowo".to_string()), (true, "Zgrupowane".to_string())]
                        value=grouped
                        on_change=Callback::new(move |g| inputs.update(|i| i.grouped = g))
                    />
                </div>
                <p class="sub">
                    {move || {
                        if inputs.with(|i| i.compare_basis) == CompareBasis::SameNet {
                            "To samo roczne netto co na umowie o pracę — długość paska pokazuje, ile musi kosztować pracodawcę/klienta każda forma. Na zleceniu i B2B dni wolne nie są opłacane."
                        } else {
                            "Ten sam koszt pracodawcy/klienta za dzień pracy. Na UoP urlop jest płatny; na zleceniu i B2B dni wolne nie są opłacane."
                        }
                    }}
                </p>
                <div class="compare-bars">
                    {move || {
                        let rs = rows.get();
                        let max = rs.iter().map(|r| r.year.total_cost()).max().unwrap_or(Money::ZERO);
                        let best = best.get();
                        let same_net = inputs.with(|i| i.compare_basis) == CompareBasis::SameNet;
                        rs.iter()
                            .map(|r| {
                                let comps = avg_components(r);
                                let wp = has_employer(&comps);
                                let segs = if grouped.get() { group_segments(&comps) } else { segments(&comps, wp) };
                                let total = r.year.total_cost().mul_frac(1, 12);
                                let net = r.year.net().mul_frac(1, 12);
                                let width = pct(r.year.total_cost(), max);
                                let is_best = Some(r.variant) == best;
                                view! {
                                    <div class="compare-row" class:best=is_best>
                                        <div class="compare-label">
                                            <strong>{variant_label(r.variant)}</strong>
                                            <span class="net">
                                                {if same_net {
                                                    format!("koszt {} zł/mies.", total.fmt_pl())
                                                } else {
                                                    format!("{} zł", net.fmt_pl())
                                                }}
                                            </span>
                                        </div>
                                        <div class="bar" style:width=format!("{width}%")>
                                            {segs
                                                .into_iter()
                                                .map(|s| {
                                                    let p = pct(s.value, total);
                                                    let mut lines = seg_tip(&s, total);
                                                    lines.insert(1, variant_label(r.variant));
                                                    view! {
                                                        <div
                                                            class="seg"
                                                            style:width=format!("{p}%")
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
                <ul class="legend inline small">
                    {move || {
                        if grouped.get() {
                            let present: Vec<salary_core::Group> = rows.with(|rs| {
                                salary_core::Group::ALL
                                    .into_iter()
                                    .filter(|g| rs.iter().any(|r| r.year.group(*g) > Money::ZERO))
                                    .collect()
                            });
                            present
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
                            let present: Vec<ComponentKind> = rows.with(|rs| {
                                ComponentKind::ALL
                                    .into_iter()
                                    .filter(|k| *k != ComponentKind::Fgsp && rs.iter().any(|r| r.year.amount(*k) > Money::ZERO))
                                    .collect()
                            });
                            present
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
                <div class="card-head">
                    <h2>"Zestawienie roczne"</h2>
                    <CsvDownload
                        name="porownanie"
                        rows=Callback::new(move |_| rows.with_untracked(|rs| compare_csv(rs)))
                    />
                </div>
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
                                <th>"Koszt za dzień pracy"</th>
                                <th>"Koszt za godzinę (8 h)"</th>
                                <th>"Emerytalna rocznie"</th>
                                <th>"Udział netto"</th>
                            </tr>
                        </thead>
                        <tbody>
                            {move || {
                                let best = best.get();
                                rows.get()
                                    .iter()
                                    .map(|r| {
                                        let y = &r.year;
                                        view! {
                                            <tr class:best=Some(r.variant) == best>
                                                <th>{variant_label(r.variant)}</th>
                                                <td>{y.total_cost().fmt_pl_zl()}</td>
                                                <td>{y.gross().mul_frac(1, 12).fmt_pl()}</td>
                                                <td class="sum">{y.net().mul_frac(1, 12).fmt_pl()}</td>
                                                <td>{y.net().fmt_pl_zl()}</td>
                                                <td>{r.worked_days}</td>
                                                <td>{r.net_per_worked_day().fmt_pl()}</td>
                                                <td>{r.cost_per_worked_day().fmt_pl()}</td>
                                                <td>{r.cost_per_worked_day().mul_frac(1, 8).fmt_pl()}</td>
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

fn compare_csv(rows: &[CompareRow]) -> Vec<Vec<String>> {
    let mut out = vec![
        [
            "Forma",
            "Koszt roczny",
            "Brutto / przychód mies.",
            "Na rękę mies.",
            "Na rękę rocznie",
            "Dni pracy",
            "Netto za dzień pracy",
            "Koszt za dzień pracy",
            "Koszt za godzinę (8 h)",
            "Emerytalna rocznie",
        ]
        .map(String::from)
        .to_vec(),
    ];
    for r in rows {
        let y = &r.year;
        out.push(vec![
            variant_label(r.variant),
            csv_money(y.total_cost()),
            csv_money(y.gross().mul_frac(1, 12)),
            csv_money(y.net().mul_frac(1, 12)),
            csv_money(y.net()),
            r.worked_days.to_string(),
            csv_money(r.net_per_worked_day()),
            csv_money(r.cost_per_worked_day()),
            csv_money(r.cost_per_worked_day().mul_frac(1, 8)),
            csv_money(y.amount(ComponentKind::Pension)),
        ]);
    }
    out
}
