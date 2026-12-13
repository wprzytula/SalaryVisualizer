//! IKZE — indywidualne konto zabezpieczenia emerytalnego.
//!
//! Wpłaty odlicza się od dochodu (skala, liniowy) lub od przychodu (ryczałt) do rocznego
//! limitu: 1,2 × prognozowane przeciętne wynagrodzenie, a dla osób prowadzących
//! działalność gospodarczą 1,8 × (art. 13a ustawy o IKE i IKZE).
//!
//! Uproszczenie: w rzeczywistości odliczenie następuje w zeznaniu rocznym, a ulga wraca
//! jako zwrot podatku w następnym roku. Tu wpłaty rozkładamy równo na 12 miesięcy
//! i odliczamy od podstawy opodatkowania w miesiącu wpłaty — suma roczna jest taka sama,
//! bo podatek na skali liczymy narastająco.

use crate::money::{Money, Rate};
use crate::params::YearParams;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IkzeLimit {
    /// 1,2 × prognozowane przeciętne wynagrodzenie.
    Standard,
    /// 1,8 × — dla osób prowadzących działalność gospodarczą.
    Business,
}

impl IkzeLimit {
    pub const ALL: [IkzeLimit; 2] = [IkzeLimit::Standard, IkzeLimit::Business];

    pub fn multiplier(self) -> Rate {
        match self {
            IkzeLimit::Standard => Rate::pct(120),
            IkzeLimit::Business => Rate::pct(180),
        }
    }

    /// Roczny limit wpłat w danym roku.
    pub fn amount(self, p: &YearParams) -> Money {
        p.avg_wage_forecast.mul_rate(self.multiplier())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IkzeInput {
    pub enabled: bool,
    /// Planowana roczna wpłata (ograniczana do limitu).
    pub yearly: Money,
    pub limit: IkzeLimit,
}

impl IkzeInput {
    pub const OFF: IkzeInput = IkzeInput { enabled: false, yearly: Money::ZERO, limit: IkzeLimit::Standard };

    /// Faktyczna roczna wpłata (0 gdy wyłączone, najwyżej limit).
    pub fn yearly_contribution(&self, p: &YearParams) -> Money {
        if self.enabled { self.yearly.clamp_non_negative().min(self.limit.amount(p)) } else { Money::ZERO }
    }

    /// Wpłata w miesiącu `month` (0–11): równe raty, reszta z dzielenia w grudniu.
    pub fn monthly_contribution(&self, p: &YearParams, month: usize) -> Money {
        let y = self.yearly_contribution(p);
        let base = y.mul_frac(1, 12);
        // mul_frac zaokrągla — korygujemy w grudniu, żeby suma była dokładna.
        if month == 11 { y - base.mul_frac(11, 1) } else { base }
    }
}

impl Default for IkzeInput {
    fn default() -> Self {
        Self::OFF
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TaxYear;

    #[test]
    fn limits_2026() {
        let p = TaxYear::Y2026.params();
        assert_eq!(IkzeLimit::Standard.amount(p), Money::zl(11_304));
        assert_eq!(IkzeLimit::Business.amount(p), Money::zl(16_956));
    }

    #[test]
    fn monthly_sums_to_yearly() {
        let p = TaxYear::Y2026.params();
        let i = IkzeInput { enabled: true, yearly: Money::zl(99_999), limit: IkzeLimit::Business };
        let sum: Money = (0..12).map(|m| i.monthly_contribution(p, m)).sum();
        assert_eq!(sum, Money::zl(16_956));
    }
}
