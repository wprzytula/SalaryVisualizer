//! Prognoza emerytalna: ile uzbiera się w I filarze (ZUS) i III filarze (PPK, IKZE)
//! przy obecnych wpłatach — w dzisiejszych pieniądzach (stopy realne, ponad inflację).
//!
//! Uproszczenia: stałe realne wynagrodzenie, wpłaty na koniec roku, start od zera,
//! składki w ZUS waloryzowane jedną stopą (bez podziału konto/subkonto), emerytura =
//! kapitał / liczba miesięcy wypłaty (ZUS dzieli przez dalsze trwanie życia z tablic GUS),
//! kwoty brutto (emerytura z ZUS jest opodatkowana; IKZE — 10% przy wypłacie; PPK po 60.
//! roku życia bez podatku od zysków przy wypłacie min. 75% w ratach).

use leptos::prelude::*;
use salary_core::{ComponentKind as K, Money, Rate};

use super::charts::monthly::{fmt_axis, nice_max};
use super::charts::{fmt_pct, sankey::Dest};
use super::controls::Slider;
use super::tooltip::use_tooltip;
use crate::export::SvgDownload;
use crate::state::{Inputs, Mode};

/// Dopłaty państwa do PPK: powitalna 250 zł i roczna 240 zł (ustawa o PPK, art. 31–32).
const PPK_WELCOME: f64 = 250.0;
const PPK_YEARLY: f64 = 240.0;
/// Zryczałtowany podatek przy wypłacie z IKZE.
const IKZE_PAYOUT_TAX: f64 = 0.10;

#[derive(Clone, Debug, PartialEq)]
struct Pillars {
    /// Kapitał po każdym roku: (ZUS, PPK, IKZE).
    path: Vec<(f64, f64, f64)>,
    zus_yearly: f64,
    ppk_yearly: f64,
    ikze_yearly: f64,
    /// Koszt netto (o ile spada „na rękę” w roku) i wpłata na konto — PPK i IKZE.
    ppk_net_cost: f64,
    ikze_net_cost: f64,
}

fn compute(i: &Inputs) -> Pillars {
    let y = i.compute();
    let zus_yearly = y.amount(K::Pension).as_f64_zl();
    let ppk_contrib = y.amount(K::Ppk).as_f64_zl();
    let ikze_yearly = y.amount(K::Ikze).as_f64_zl();
    let ppk_on = ppk_contrib > 0.0;
    let ppk_yearly = ppk_contrib + if ppk_on { PPK_YEARLY } else { 0.0 };

    // Ile kosztuje Cię dany filar: różnica netto z nim i bez niego (z uwzględnieniem podatku).
    let net = y.net();
    let ppk_net_cost = if ppk_on {
        let mut j = i.clone();
        j.emp.ppk = false;
        (j.compute().net() - net).as_f64_zl()
    } else {
        0.0
    };
    let ikze_net_cost = if ikze_yearly > 0.0 {
        let mut j = i.clone();
        j.ikze.enabled = false;
        (j.compute().net() - net).as_f64_zl()
    } else {
        0.0
    };

    let r = i.proj_return.0 as f64 / 10_000.0;
    let v = i.proj_zus.0 as f64 / 10_000.0;
    let (mut zus, mut ppk, mut ikze) = (0.0, 0.0, 0.0);
    let path = (0..i.proj_years)
        .map(|year| {
            zus = zus * (1.0 + v) + zus_yearly;
            ppk = ppk * (1.0 + r) + ppk_yearly + if ppk_on && year == 0 { PPK_WELCOME } else { 0.0 };
            ikze = ikze * (1.0 + r) + ikze_yearly;
            (zus, ppk, ikze)
        })
        .collect();
    Pillars { path, zus_yearly, ppk_yearly, ikze_yearly, ppk_net_cost, ikze_net_cost }
}

fn zl(v: f64) -> String {
    Money::grosze((v * 100.0).round() as i64).fmt_pl_zl()
}

const W: f64 = 960.0;
const H: f64 = 280.0;
const LEFT: f64 = 64.0;
const RIGHT: f64 = 16.0;
const TOP: f64 = 10.0;
const BOTTOM: f64 = 30.0;

#[component]
pub fn Projection() -> impl IntoView {
    let inputs = expect_context::<RwSignal<Inputs>>();
    let tip = use_tooltip();
    let data = Memo::new(move |_| inputs.with(compute));
    let payout_months = Signal::derive(move || inputs.with(|i| i.proj_payout as f64 * 12.0));
    let is_employment = Signal::derive(move || inputs.with(|i| matches!(i.mode, Mode::Uop | Mode::Zlecenie)));

    let pct_field = |get: fn(&Inputs) -> Rate| Signal::derive(move || inputs.with(|i| get(i).0 as f64 / 100.0));

    view! {
        <section class="card">
            <div class="card-head">
                <h2>"Twoja przyszła emerytura — I i III filar"</h2>
                <SvgDownload name="prognoza-emerytalna" />
            </div>
            <p class="sub">
                "Ile uzbierasz przy obecnych wpłatach — w dzisiejszych pieniądzach. Prognoza orientacyjna: zależy od założeń poniżej."
            </p>
            <div class="proj-controls">
                <Slider
                    label="Lata oszczędzania"
                    value=Signal::derive(move || inputs.with(|i| i.proj_years as f64))
                    on_change=Callback::new(move |v: f64| inputs.update(|i| i.proj_years = v.round().clamp(1.0, 50.0) as u32))
                    min=1.0
                    max=45.0
                    step=1.0
                    unit="lat"
                />
                <Slider
                    label="Realny zysk PPK i IKZE rocznie"
                    value=pct_field(|i| i.proj_return)
                    on_change=Callback::new(move |v: f64| inputs.update(|i| i.proj_return = Rate((v * 100.0).round().clamp(0.0, 1500.0) as u32)))
                    min=0.0
                    max=8.0
                    step=0.5
                    unit="%"
                    hint="Ponad inflację. Fundusze zdefiniowanej daty: historycznie kilka procent."
                />
                <Slider
                    label="Realna waloryzacja w ZUS rocznie"
                    value=pct_field(|i| i.proj_zus)
                    on_change=Callback::new(move |v: f64| inputs.update(|i| i.proj_zus = Rate((v * 100.0).round().clamp(0.0, 1000.0) as u32)))
                    min=0.0
                    max=5.0
                    step=0.5
                    unit="%"
                    hint="Składki w ZUS rosną w tempie wzrostu funduszu płac, nie rynku."
                />
                <Slider
                    label="Okres wypłaty"
                    value=Signal::derive(move || inputs.with(|i| i.proj_payout as f64))
                    on_change=Callback::new(move |v: f64| inputs.update(|i| i.proj_payout = v.round().clamp(1.0, 40.0) as u32))
                    min=5.0
                    max=30.0
                    step=1.0
                    unit="lat"
                    hint="Dla 65-latka GUS przyjmuje ok. 18–21 lat dalszego trwania życia."
                />
            </div>
            {move || {
                let d = data.get();
                let (zus, ppk, ikze) = d.path.last().copied().unwrap_or_default();
                let months = payout_months.get();
                let ikze_net = ikze * (1.0 - IKZE_PAYOUT_TAX);
                let card = |dest: Dest, title: &'static str, cap: f64, monthly: f64, note: String| {
                    view! {
                        <div class="stat pillar" style:border-left-color=dest.color()>
                            <div class="stat-label">{title}</div>
                            <div class="stat-value">{format!("{} zł", zl(cap))}</div>
                            <div class="stat-sub">{format!("≈ {} zł miesięcznie", zl(monthly))}</div>
                            <div class="stat-sub">{note}</div>
                        </div>
                    }
                };
                view! {
                    <div class="stats pillars">
                        {card(
                            Dest::ZusPension,
                            "ZUS — I filar",
                            zus,
                            zus / months,
                            format!("wpłaty {} zł/rok; emerytura brutto", zl(d.zus_yearly)),
                        )}
                        {card(
                            Dest::Gpw,
                            "PPK — III filar",
                            ppk,
                            ppk / months,
                            format!("wpłaty {} zł/rok z dopłatą państwa", zl(d.ppk_yearly)),
                        )}
                        {card(
                            Dest::Gpw,
                            "IKZE — III filar",
                            ikze_net,
                            ikze_net / months,
                            format!("wpłaty {} zł/rok; po 10% podatku", zl(d.ikze_yearly)),
                        )}
                        {card(
                            Dest::Pocket,
                            "Razem",
                            zus + ppk + ikze_net,
                            (zus + ppk + ikze_net) / months,
                            "suma trzech filarów".to_string(),
                        )}
                    </div>
                }
            }}
            {move || {
                let d = data.get();
                let n = d.path.len();
                if n == 0 {
                    return view! {}.into_any();
                }
                let max = nice_max(d.path.iter().map(|(a, b, c)| a + b + c).fold(0.0, f64::max));
                let pw = W - LEFT - RIGHT;
                let ph = H - TOP - BOTTOM;
                let bw = pw / n as f64;
                let sy = move |v: f64| TOP + ph - v / max * ph;
                let grid = (0..=4)
                    .map(|k| {
                        let v = max * k as f64 / 4.0;
                        view! {
                            <line x1=LEFT x2=W - RIGHT y1=sy(v) y2=sy(v) class="grid" />
                            <text x=LEFT - 6.0 y=sy(v) + 4.0 text-anchor="end" class="axis">
                                {fmt_axis(v)}
                            </text>
                        }
                    })
                    .collect_view();
                let step = ((n as f64 / 10.0).ceil() as usize).max(1);
                let bars = d
                    .path
                    .iter()
                    .enumerate()
                    .map(|(k, &(z, p, ik))| {
                        let x = LEFT + k as f64 * bw + bw * 0.12;
                        let w = bw * 0.76;
                        let lines = vec![
                            format!("Po {} {}", k + 1, if k == 0 { "roku" } else { "latach" }),
                            format!("ZUS: {} zł", zl(z)),
                            format!("PPK: {} zł", zl(p)),
                            format!("IKZE: {} zł (brutto)", zl(ik)),
                            format!("Razem: {} zł", zl(z + p + ik)),
                        ];
                        let label = ((k + 1) % step == 0 || k == 0).then(|| {
                            view! {
                                <text x=x + w / 2.0 y=H - BOTTOM + 16.0 text-anchor="middle" class="axis">
                                    {k + 1}
                                </text>
                            }
                        });
                        view! {
                            <g class="month-col">
                                <rect x=x y=sy(z) width=w height=sy(0.0) - sy(z) fill=Dest::ZusPension.color() />
                                <rect x=x y=sy(z + p) width=w height=sy(z) - sy(z + p) fill=Dest::Gpw.color() />
                                <rect x=x y=sy(z + p + ik) width=w height=sy(z + p) - sy(z + p + ik) fill="#0b7285" />
                                {label}
                                <rect
                                    class="hit"
                                    x=LEFT + k as f64 * bw
                                    y=TOP
                                    width=bw
                                    height=ph
                                    on:mousemove=move |ev| tip.show(&ev, lines.clone())
                                    on:mouseleave=move |_| tip.hide()
                                />
                            </g>
                        }
                    })
                    .collect_view();
                view! {
                    <svg class="projection chart" viewBox=format!("0 0 {W} {H}") role="img">
                        {grid}
                        {bars}
                        <text x=LEFT + pw / 2.0 y=H - 2.0 text-anchor="middle" class="axis">
                            "Lata oszczędzania"
                        </text>
                    </svg>
                    <ul class="legend inline">
                        <li>
                            <i style:background=Dest::ZusPension.color()></i>
                            "ZUS — I filar"
                        </li>
                        <li>
                            <i style:background=Dest::Gpw.color()></i>
                            "PPK"
                        </li>
                        <li>
                            <i style:background="#0b7285"></i>
                            "IKZE"
                        </li>
                    </ul>
                }
                    .into_any()
            }}
            {move || {
                let d = data.get();
                let row = |name: &'static str, cost: f64, account: f64, note: &'static str| {
                    let mult = if cost > 0.0 { account / cost } else { 0.0 };
                    view! {
                        <tr>
                            <th>{name}</th>
                            <td>{format!("{} zł", zl(cost))}</td>
                            <td>{format!("{} zł", zl(account))}</td>
                            <td class="sum">{format!("{:.2}×", mult).replace('.', ",")}</td>
                            <td class="note-cell">{note}</td>
                        </tr>
                    }
                };
                let any = d.ppk_net_cost > 0.0 || d.ikze_net_cost > 0.0;
                view! {
                    <h3 class="sub-h">"Ile wart jest każdy złoty z Twojej pensji"</h3>
                    {if any {
                        view! {
                            <div class="table-wrap">
                                <table class="pillar-table">
                                    <thead>
                                        <tr>
                                            <th></th>
                                            <th>"Twój koszt netto / rok"</th>
                                            <th>"Trafia na konto / rok"</th>
                                            <th>"Mnożnik"</th>
                                            <th></th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {(d.ppk_net_cost > 0.0)
                                            .then(|| row(
                                                "PPK",
                                                d.ppk_net_cost,
                                                d.ppk_yearly,
                                                "Twoja wpłata + wpłata pracodawcy (od której płacisz PIT) + dopłata państwa 240 zł.",
                                            ))}
                                        {(d.ikze_net_cost > 0.0)
                                            .then(|| row(
                                                "IKZE",
                                                d.ikze_net_cost,
                                                d.ikze_yearly,
                                                "Wpłata pomniejszona o ulgę w PIT; przy wypłacie 10% podatku.",
                                            ))}
                                    </tbody>
                                </table>
                            </div>
                        }
                            .into_any()
                    } else {
                        view! {
                            <p class="sub">
                                {if is_employment.get() {
                                    "Włącz PPK lub IKZE w ustawieniach, żeby zobaczyć, ile każdy złoty Twojej pensji daje w III filarze."
                                } else {
                                    "Włącz IKZE w ustawieniach, żeby zobaczyć, ile każdy złoty daje w III filarze."
                                }}
                            </p>
                        }
                            .into_any()
                    }}
                    <p class="sub note">
                        {format!(
                            "Założenia: stałe realne wynagrodzenie, start od zera, zysk {} i waloryzacja ZUS {} rocznie ponad inflację. Emerytura z ZUS to kapitał podzielony przez liczbę miesięcy wypłaty, brutto (przed PIT i NFZ). Do I filaru liczymy tylko składkę emerytalną (pracownika i pracodawcy).",
                            fmt_pct(inputs.with(|i| i.proj_return.0 as f64 / 100.0)),
                            fmt_pct(inputs.with(|i| i.proj_zus.0 as f64 / 100.0)),
                        )}
                    </p>
                }
            }}
        </section>
    }
}
