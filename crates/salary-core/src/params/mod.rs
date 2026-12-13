//! Parametry prawne na dany rok podatkowy — dane, nie kod.

mod y2026;
mod y2027;

use crate::money::{Money, Rate};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TaxYear {
    Y2026,
    Y2027,
}

impl TaxYear {
    pub const ALL: [TaxYear; 2] = [TaxYear::Y2026, TaxYear::Y2027];

    pub fn params(self) -> &'static YearParams {
        match self {
            TaxYear::Y2026 => &y2026::PARAMS,
            TaxYear::Y2027 => &y2027::PARAMS,
        }
    }

    pub fn number(self) -> u16 {
        self.params().year
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct YearParams {
    pub year: u16,
    /// Minimalne wynagrodzenie za pracę (miesięcznie).
    pub min_wage: Money,
    /// Prognozowane przeciętne wynagrodzenie miesięczne (podstawa limitu 30-krotności i ZUS B2B).
    pub avg_wage_forecast: Money,
    /// Roczna podstawa składek emerytalnej i rentowych (30-krotność).
    pub zus_annual_cap: Money,
    /// Liczba dni roboczych w roku (do porównań i stawek dziennych).
    pub working_days: u32,

    pub zus: ZusRates,
    pub pit: PitParams,
    pub ppk: PpkParams,
    pub b2b: B2bParams,
}

/// Stawki składek ZUS.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZusRates {
    /// Emerytalna — po stronie pracownika i pracodawcy (każda).
    pub pension_each: Rate,
    pub disability_worker: Rate,
    pub disability_employer: Rate,
    pub sickness: Rate,
    /// Domyślna stawka wypadkowa.
    pub accident_default: Rate,
    pub labor_fund: Rate,
    pub fgsp: Rate,
    /// Zdrowotna (UoP, zlecenie, B2B na skali).
    pub health: Rate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PitParams {
    /// Próg skali podatkowej (roczny).
    pub threshold: Money,
    pub rate_low: Rate,
    pub rate_high: Rate,
    /// Roczna kwota zmniejszająca podatek (12% × kwota wolna).
    pub relief_annual: Money,
    /// Miesięczne KUP przy UoP — zwykłe.
    pub kup_monthly: Money,
    /// Miesięczne KUP przy UoP — dojeżdżający z innej miejscowości.
    pub kup_monthly_commuting: Money,
    /// KUP przy umowie zlecenia (procent przychodu pomniejszonego o składki).
    pub kup_contract_rate: Rate,
    /// Stawka kosztów autorskich.
    pub kup_creative_rate: Rate,
    /// Roczny limit kosztów autorskich.
    pub kup_creative_limit: Money,
    /// Roczny limit przychodów zwolnionych w uldze dla młodych.
    pub young_limit: Money,
    /// Podatek liniowy (B2B).
    pub linear_rate: Rate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PpkParams {
    pub worker_default: Rate,
    pub worker_min: Rate,
    pub worker_max: Rate,
    pub employer_default: Rate,
    pub employer_max: Rate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct B2bParams {
    /// Podstawa składek społecznych — pełny ZUS (60% prognozowanego przeciętnego wynagrodzenia).
    pub full_base: Money,
    /// Podstawa składek społecznych — preferencyjny ZUS (30% minimalnego wynagrodzenia).
    pub preferential_base: Money,
    /// Emerytalna przedsiębiorcy (całość: 19,52%).
    pub pension: Rate,
    /// Rentowa przedsiębiorcy (całość: 8%).
    pub disability: Rate,
    /// Minimalna podstawa składki zdrowotnej (skala, liniowy), miesięcznie.
    pub health_min_base: Money,
    /// Stawka zdrowotnej na podatku liniowym.
    pub health_linear_rate: Rate,
    /// Roczny limit odliczenia zdrowotnej na podatku liniowym.
    pub health_linear_deduction_limit: Money,
    /// Ryczałt: podstawy zdrowotnej dla progów przychodu (do 60 tys., do 300 tys., powyżej).
    pub health_lump_bases: [Money; 3],
    /// Ryczałt: progi rocznego przychodu.
    pub health_lump_thresholds: [Money; 2],
    /// Ryczałt: procent zapłaconej zdrowotnej odliczany od przychodu.
    pub health_lump_deduction: Rate,
}
