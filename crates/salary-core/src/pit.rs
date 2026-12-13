//! Skala podatkowa (12% / 32%) liczona narastająco od początku roku.

use crate::money::Money;
use crate::params::PitParams;

/// Wynik obliczenia zaliczki w jednym miesiącu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScaleAdvance {
    pub tax_before_relief: Money,
    pub relief: Money,
    /// Zaliczka zaokrąglona do pełnych złotych, nieujemna.
    pub advance: Money,
    pub second_bracket: bool,
}

/// Zaliczka na skali za miesiąc, gdy narastająca podstawa przed tym miesiącem wynosi
/// `base_before`, a podstawa tego miesiąca (już zaokrąglona) — `base`.
///
/// Stawka 32% obowiązuje od nadwyżki ponad próg (art. 32 ust. 1a ustawy o PIT —
/// od miesiąca przekroczenia płatnik pobiera 32% od nadwyżki).
pub fn scale_advance(p: &PitParams, base_before: Money, base: Money, relief: Money) -> ScaleAdvance {
    let base = base.clamp_non_negative();
    let room = (p.threshold - base_before).clamp_non_negative();
    let low = base.min(room);
    let high = base - low;
    let tax = low.mul_rate(p.rate_low) + high.mul_rate(p.rate_high);
    let applied_relief = relief.min(tax);
    ScaleAdvance {
        tax_before_relief: tax,
        relief: applied_relief,
        advance: (tax - applied_relief).round_zl().clamp_non_negative(),
        second_bracket: high > Money::ZERO,
    }
}

/// Miesięczna kwota zmniejszająca (1/12 rocznej).
pub fn monthly_relief(p: &PitParams) -> Money {
    p.relief_annual.mul_frac(1, 12)
}
