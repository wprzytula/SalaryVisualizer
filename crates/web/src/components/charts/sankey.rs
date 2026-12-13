//! Diagram przepływu (Sankey): koszt pracodawcy → (składki pracodawcy, brutto) → dokąd
//! trafiają pieniądze: na rękę, benefity, ZUS (emerytura), GPW (PPK, IKZE), ZUS (pozostałe),
//! NFZ, Urząd Skarbowy, koszty firmy.

use leptos::prelude::*;
use salary_core::{Component, ComponentKind as K, Money, Payer};

use super::fmt_pct;
use crate::components::tooltip::use_tooltip;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dest {
    Pocket,
    Benefits,
    ZusPension,
    Gpw,
    ZusOther,
    Nfz,
    Us,
    Costs,
}

impl Dest {
    /// Kolejność z góry na dół: najpierw to, co płaci też pracodawca, a „na rękę” — to, co zostaje — na dole.
    pub const ALL: [Dest; 8] =
        [Dest::Benefits, Dest::ZusPension, Dest::Gpw, Dest::ZusOther, Dest::Nfz, Dest::Us, Dest::Costs, Dest::Pocket];

    pub fn of(kind: K) -> Dest {
        match kind {
            K::Net => Dest::Pocket,
            K::Benefits => Dest::Benefits,
            K::Pension => Dest::ZusPension,
            K::Ppk | K::Ikze => Dest::Gpw,
            K::Disability | K::Sickness | K::Accident | K::LaborFund | K::Fgsp => Dest::ZusOther,
            K::Health => Dest::Nfz,
            K::Pit => Dest::Us,
            K::BusinessCosts => Dest::Costs,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Dest::Pocket => "Na rękę",
            Dest::Benefits => "Benefity",
            Dest::ZusPension => "ZUS — emerytura (I filar)",
            Dest::Gpw => "GPW — PPK i IKZE (III filar)",
            Dest::ZusOther => "ZUS — pozostałe składki",
            Dest::Nfz => "NFZ — składka zdrowotna",
            Dest::Us => "Urząd Skarbowy — PIT",
            Dest::Costs => "Koszty firmy",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Dest::Pocket => "Przelew na Twoje konto.",
            Dest::Benefits => "Świadczenia w naturze (karta sportowa, opieka medyczna…).",
            Dest::ZusPension => "Składki emerytalne zapisywane na Twoim koncie w ZUS.",
            Dest::Gpw => "PPK i IKZE — Twoje oszczędności inwestowane na rynku kapitałowym.",
            Dest::ZusOther => "Rentowa, chorobowa, wypadkowa, Fundusz Pracy, FGŚP — nie budują Twojej emerytury.",
            Dest::Nfz => "Składka na publiczną opiekę zdrowotną.",
            Dest::Us => "Podatek dochodowy.",
            Dest::Costs => "Koszty prowadzenia działalności.",
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            Dest::Pocket => "#2e9d5b",
            Dest::Benefits => "#8db84a",
            Dest::ZusPension => "#3366cc",
            Dest::Gpw => "#17a2b8",
            Dest::ZusOther => "#8f6fd0",
            Dest::Nfz => "#e05f5f",
            Dest::Us => "#a8323e",
            Dest::Costs => "#6c757d",
        }
    }
}

/// Ikona 24×24 (obrys, kolor dziedziczony), rysowana w środku punktu (0, 0).
fn icon(d: Dest) -> impl IntoView {
    let body = match d {
        // portfel
        Dest::Pocket => view! {
            <rect x="3" y="6" width="18" height="13" rx="2" />
            <path d="M3 9h14a2 2 0 0 1 2 2v0" />
            <path d="M15 12.5h6v3h-6z" />
            <path d="M6 6l9-3 1.5 3" />
        }
        .into_any(),
        // prezent
        Dest::Benefits => view! {
            <rect x="4" y="10" width="16" height="10" rx="1" />
            <rect x="3" y="7" width="18" height="3" rx="1" />
            <path d="M12 7v13" />
            <path d="M12 7c-1-3-5-4-5-1.5S10 7 12 7c2 0 5 .5 5-1.5S13 4 12 7z" />
        }
        .into_any(),
        // klepsydra — przyszła emerytura
        Dest::ZusPension => view! {
            <path d="M6 3h12M6 21h12" />
            <path d="M7 3c0 5 5 6 5 9s-5 4-5 9" />
            <path d="M17 3c0 5-5 6-5 9s5 4 5 9" />
            <path d="M9.5 18.5h5" />
        }
        .into_any(),
        // wykres giełdowy w górę
        Dest::Gpw => view! {
            <path d="M3 20h18" />
            <path d="M4 16l5-5 4 3 7-7" />
            <path d="M15 7h5v5" />
        }
        .into_any(),
        // parasol — ubezpieczenia
        Dest::ZusOther => view! {
            <path d="M3 12a9 9 0 0 1 18 0z" />
            <path d="M12 12v6a2 2 0 0 0 4 0" />
            <path d="M12 3v0" />
        }
        .into_any(),
        // krzyż medyczny
        Dest::Nfz => view! { <path d="M9 3h6v6h6v6h-6v6H9v-6H3V9h6z" /> }.into_any(),
        // gmach urzędu (kolumny)
        Dest::Us => view! {
            <path d="M3 9l9-6 9 6z" />
            <path d="M5 9v9M9.5 9v9M14.5 9v9M19 9v9" />
            <path d="M3 21h18M4 18h16" />
        }
        .into_any(),
        // teczka
        Dest::Costs => view! {
            <rect x="3" y="7" width="18" height="13" rx="2" />
            <path d="M8 7V5a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
            <path d="M3 13h18" />
        }
        .into_any(),
    };
    view! { <g class="sankey-icon" transform="translate(-12,-12)">{body}</g> }
}

const W: f64 = 960.0;
const COL0_X: f64 = 150.0;
const COL1_X: f64 = 420.0;
const DEST_X: f64 = 640.0;
const NODE_W: f64 = 14.0;
const SCALE_H: f64 = 300.0;
const SLOT_MIN: f64 = 38.0;
const GAP: f64 = 10.0;
const TOP: f64 = 12.0;

fn band(x0: f64, y0: f64, x1: f64, y1: f64, h: f64) -> String {
    let xm = (x0 + x1) / 2.0;
    format!(
        "M{x0:.1},{y0:.2} C{xm:.1},{y0:.2} {xm:.1},{y1:.2} {x1:.1},{y1:.2} L{x1:.1},{:.2} C{xm:.1},{:.2} {xm:.1},{:.2} {x0:.1},{:.2} Z",
        y1 + h,
        y1 + h,
        y0 + h,
        y0 + h
    )
}

#[component]
pub fn Sankey(
    #[prop(into)] components: Signal<Vec<Component>>,
    /// Nazwa źródła: „Koszt pracodawcy” lub „Przychód z faktur”.
    #[prop(into)]
    source_label: Signal<&'static str>,
) -> impl IntoView {
    let tip = use_tooltip();
    view! {
        {move || {
            let comps = components.get();
            let total: Money = comps.iter().map(|c| c.amount.clamp_non_negative()).sum();
            if total <= Money::ZERO {
                return view! { <p class="sub">"Brak danych."</p> }.into_any();
            }
            let k = SCALE_H / total.as_f64_zl();
            let sum = |f: &dyn Fn(&Component) -> bool| -> Money {
                comps.iter().filter(|c| f(c)).map(|c| c.amount.clamp_non_negative()).sum()
            };
            // Węzły pośrednie: tylko gdy są dwie strony (pracodawca i pracownik).
            let payers: Vec<Payer> = [Payer::Employer, Payer::Worker]
                .into_iter()
                .filter(|p| sum(&|c| c.payer == *p) > Money::ZERO)
                .collect();
            let three_cols = payers.len() > 1;
            let dests: Vec<(Dest, Money)> = Dest::ALL
                .into_iter()
                .map(|d| (d, sum(&|c| Dest::of(c.kind) == d)))
                .filter(|(_, v)| *v > Money::ZERO)
                .collect();

            // Pozycje celów: slot = max(wysokość proporcjonalna, miejsce na etykietę).
            let mut y = TOP;
            let dest_pos: Vec<(Dest, Money, f64, f64, f64)> = dests
                .iter()
                .map(|&(d, v)| {
                    let h = (v.as_f64_zl() * k).max(1.5);
                    let slot = h.max(SLOT_MIN);
                    let top = y + (slot - h) / 2.0;
                    y += slot + GAP;
                    (d, v, top, h, top + h / 2.0)
                })
                .collect();
            let height = y - GAP + TOP;
            let src_h = total.as_f64_zl() * k;
            let src_top = (height - src_h) / 2.0;

            // Węzły pośrednie (pracodawca na górze, brutto pod spodem), wyśrodkowane.
            let mid_gap = 24.0;
            let mid_total = src_h + if three_cols { mid_gap } else { 0.0 };
            let mut my = (height - mid_total) / 2.0;
            let mids: Vec<(Payer, Money, f64, f64)> = if three_cols {
                payers
                    .iter()
                    .map(|&p| {
                        let v = sum(&|c| c.payer == p);
                        let h = v.as_f64_zl() * k;
                        let top = my;
                        my += h + mid_gap;
                        (p, v, top, h)
                    })
                    .collect()
            } else {
                vec![]
            };

            let mut links = Vec::new();
            let share = |v: Money| fmt_pct(v.as_f64_zl() / total.as_f64_zl() * 100.0);
            let src = source_label.get();
            let mid_label = |p: Payer| match p {
                Payer::Employer => "Składki pracodawcy",
                Payer::Worker => "Brutto",
            };
            // Kolumna 0 → kolumna 1.
            let mut src_y = src_top;
            for &(p, v, top, h) in &mids {
                let lines = vec![format!("{src} → {}", mid_label(p)), format!("{} zł ({})", v.fmt_pl(), share(v))];
                links.push((band(COL0_X + NODE_W, src_y, COL1_X, top, h), "#9aa5b1", lines));
                src_y += h;
            }
            // → cele. Wyjścia ze źródła (lub węzła pośredniego) w kolejności celów;
            // wejścia do celu w kolejności źródeł.
            let mut dest_fill: Vec<f64> = dest_pos.iter().map(|d| d.2).collect();
            let sources: Vec<(Option<Payer>, f64, f64)> = if three_cols {
                mids.iter().map(|&(p, _, top, _)| (Some(p), COL1_X + NODE_W, top)).collect()
            } else {
                vec![(None, COL0_X + NODE_W, src_top)]
            };
            for (payer, x0, top) in sources {
                let mut out_y = top;
                for (di, &(d, _, _, _, _)) in dest_pos.iter().enumerate() {
                    let v = sum(&|c| Dest::of(c.kind) == d && payer.is_none_or(|p| c.payer == p));
                    if v <= Money::ZERO {
                        continue;
                    }
                    let h = v.as_f64_zl() * k;
                    let from = payer.map(mid_label).unwrap_or(src);
                    let lines = vec![format!("{from} → {}", d.label()), format!("{} zł ({})", v.fmt_pl(), share(v))];
                    links.push((band(x0, out_y, DEST_X, dest_fill[di], h), d.color(), lines));
                    out_y += h;
                    dest_fill[di] += h;
                }
            }

            let link_views = links
                .into_iter()
                .map(|(d, color, lines)| {
                    view! {
                        <path
                            d=d
                            fill=color
                            class="sankey-link"
                            on:mousemove=move |ev| tip.show(&ev, lines.clone())
                            on:mouseleave=move |_| tip.hide()
                        />
                    }
                })
                .collect_view();
            let mid_views = mids
                .iter()
                .map(|&(p, v, top, h)| {
                    view! {
                        <rect x=COL1_X y=top width=NODE_W height=h.max(1.0) class="sankey-node" />
                        <text x=COL1_X + NODE_W + 8.0 y=top + h / 2.0 - 2.0 class="sankey-label halo">
                            {mid_label(p)}
                        </text>
                        <text x=COL1_X + NODE_W + 8.0 y=top + h / 2.0 + 14.0 class="sankey-amount halo">
                            {format!("{} zł", v.fmt_pl())}
                        </text>
                    }
                })
                .collect_view();
            let dest_views = dest_pos
                .iter()
                .map(|&(d, v, top, h, mid)| {
                    let lines = vec![d.label().to_string(), format!("{} zł ({})", v.fmt_pl(), share(v)), d.desc().to_string()];
                    view! {
                        <g
                            class="sankey-dest"
                            on:mousemove=move |ev| tip.show(&ev, lines.clone())
                            on:mouseleave=move |_| tip.hide()
                        >
                            <rect x=DEST_X y=top width=NODE_W height=h fill=d.color() />
                            <circle cx=DEST_X + 38.0 cy=mid r="15" fill=d.color() />
                            <g transform=format!("translate({},{}) scale(0.8)", DEST_X + 38.0, mid)>{icon(d)}</g>
                            <text x=DEST_X + 62.0 y=mid - 3.0 class="sankey-label">
                                {d.label()}
                            </text>
                            <text x=DEST_X + 62.0 y=mid + 13.0 class="sankey-amount">
                                {format!("{} zł · {}", v.fmt_pl(), share(v))}
                            </text>
                        </g>
                    }
                })
                .collect_view();
            view! {
                <svg class="sankey chart" viewBox=format!("0 0 {W} {height:.0}") role="img">
                    {link_views}
                    <rect x=COL0_X y=src_top width=NODE_W height=src_h class="sankey-node" />
                    <text x=COL0_X - 10.0 y=height / 2.0 - 3.0 text-anchor="end" class="sankey-label">
                        {src}
                    </text>
                    <text x=COL0_X - 10.0 y=height / 2.0 + 13.0 text-anchor="end" class="sankey-amount">
                        {format!("{} zł", total.fmt_pl())}
                    </text>
                    {mid_views}
                    {dest_views}
                </svg>
            }
                .into_any()
        }}
    }
}
