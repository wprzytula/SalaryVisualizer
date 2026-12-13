//! Wykresy rysowane ręcznie w SVG.

pub mod curve;
pub mod donut;
pub mod monthly;
pub mod sankey;
pub mod stacked_bar;

use salary_core::{Component, Group, Money, Payer};

use super::colors::{color, group_color};
use crate::i18n::pl;

/// Jeden kawałek wykresu.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub label: String,
    pub color: &'static str,
    pub value: Money,
    pub desc: &'static str,
}

/// Składniki → segmenty (pomija wartości ≤ 0).
pub fn segments(components: &[Component], with_payer: bool) -> Vec<Segment> {
    components
        .iter()
        .filter(|c| c.amount > Money::ZERO)
        .map(|c| Segment {
            label: pl::component(c.kind, c.payer, with_payer),
            color: color(c.kind, c.payer),
            value: c.amount,
            desc: pl::kind_desc(c.kind),
        })
        .collect()
}

pub fn has_employer(components: &[Component]) -> bool {
    components.iter().any(|c| c.payer == Payer::Employer)
}

pub fn pct(part: Money, total: Money) -> f64 {
    if total.as_grosze() == 0 { 0.0 } else { part.as_grosze() as f64 / total.as_grosze() as f64 * 100.0 }
}

/// Linie dymka dla segmentu: nazwa, kwota z udziałem, opis.
pub fn seg_tip(s: &Segment, total: Money) -> Vec<String> {
    vec![s.label.clone(), format!("{} zł ({})", s.value.fmt_pl(), fmt_pct(pct(s.value, total))), s.desc.to_string()]
}

pub fn fmt_pct(v: f64) -> String {
    format!("{v:.1}%").replace('.', ",")
}

/// Składniki zagregowane do grup (pomija wartości ≤ 0).
pub fn group_segments(components: &[Component]) -> Vec<Segment> {
    Group::ALL
        .iter()
        .map(|&g| Segment {
            label: pl::group(g).to_string(),
            color: group_color(g),
            value: components.iter().filter(|c| c.kind.group() == g).map(|c| c.amount).sum(),
            desc: pl::group_desc(g),
        })
        .filter(|s| s.value > Money::ZERO)
        .collect()
}
