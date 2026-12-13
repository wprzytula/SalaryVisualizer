//! Samozatrudnienie (jednoosobowa działalność gospodarcza).
//!
//! Uproszczenia: przychód i koszty są stałe w każdym miesiącu, składka zdrowotna
//! jest liczona od dochodu bieżącego miesiąca (w praktyce — poprzedniego, z
//! rozliczeniem rocznym), próg ryczałtowej zdrowotnej ustalany jest od
//! rocznego przychodu (12 × miesięczny) pomniejszonego o składki społeczne,
//! a parametry roku składkowego (luty–styczeń) stosujemy do wszystkich 12 miesięcy.
//! Zaliczki na skali liczone są miesięcznie (kwota zmniejszająca 300 zł/mies.) —
//! przy stałym dochodzie suma roczna jest taka sama jak przy metodzie narastającej.

use crate::breakdown::{Components, ComponentKind as K, MonthBreakdown, Payer, TaxDetails, YearBreakdown};
use crate::money::{Money, Rate};
use crate::params::YearParams;
use crate::pit::{monthly_relief, scale_advance};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TaxForm {
    /// Skala podatkowa 12% / 32%.
    Scale,
    /// Podatek liniowy 19%.
    Linear,
    /// Ryczałt od przychodów ewidencjonowanych z podaną stawką.
    Lump(Rate),
}

/// Stawki ryczałtu dostępne do wyboru.
pub const LUMP_RATES: [Rate; 9] = [
    Rate::pct(17),
    Rate::pct(15),
    Rate::pct(14),
    Rate::pct(12),
    Rate::pct(10),
    Rate::bp(850),
    Rate::bp(550),
    Rate::pct(3),
    Rate::pct(2),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ZusStage {
    /// Ulga na start — tylko składka zdrowotna.
    Start,
    /// Preferencyjne składki (podstawa 30% minimalnego wynagrodzenia).
    Preferential,
    /// Pełny ZUS (podstawa 60% prognozowanego przeciętnego wynagrodzenia).
    Full,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct B2bInput {
    /// Miesięczny przychód (netto z faktur, bez VAT).
    pub revenue: Money,
    /// Miesięczne koszty uzyskania przychodu (nie dotyczą ryczałtu).
    pub costs: Money,
    pub form: TaxForm,
    pub zus: ZusStage,
    /// Dobrowolna składka chorobowa.
    pub sickness: bool,
    pub accident_rate: Rate,
}

impl B2bInput {
    pub fn new(revenue: Money, p: &YearParams) -> Self {
        Self {
            revenue,
            costs: Money::ZERO,
            form: TaxForm::Linear,
            zus: ZusStage::Full,
            sickness: true,
            accident_rate: p.zus.accident_default,
        }
    }
}

#[derive(Default)]
struct Ytd {
    tax_base: Money,
    health_deducted: Money,
}

pub fn compute_year(input: &B2bInput, p: &YearParams) -> YearBreakdown {
    let mut ytd = Ytd::default();
    let months = (0..12).map(|_| compute_month(input, p, &mut ytd)).collect();
    YearBreakdown { months }
}

fn compute_month(i: &B2bInput, p: &YearParams, ytd: &mut Ytd) -> MonthBreakdown {
    let b = &p.b2b;
    let mut d = TaxDetails::default();
    let revenue = i.revenue;
    let costs = match i.form {
        TaxForm::Lump(_) => Money::ZERO,
        _ => i.costs,
    };

    // --- Składki społeczne ---
    let base = match i.zus {
        ZusStage::Start => Money::ZERO,
        ZusStage::Preferential => b.preferential_base,
        ZusStage::Full => b.full_base,
    };
    let pension = base.mul_rate(b.pension);
    let disability = base.mul_rate(b.disability);
    let sickness = if i.sickness { base.mul_rate(p.zus.sickness) } else { Money::ZERO };
    let accident = base.mul_rate(i.accident_rate);
    let labor = if i.zus == ZusStage::Full { base.mul_rate(p.zus.labor_fund) } else { Money::ZERO };
    // Składki społeczne odliczane od dochodu (skala, liniowy) lub przychodu (ryczałt).
    let social_deductible = pension + disability + sickness + accident;
    // Fundusz Pracy za siebie: koszt uzyskania przychodu na skali i liniowym; na ryczałcie bez odliczenia.
    let labor_cost = match i.form {
        TaxForm::Lump(_) => Money::ZERO,
        _ => labor,
    };

    // --- Składka zdrowotna (skala/liniowy: od dochodu pomniejszonego o składki społeczne) ---
    let income = revenue - costs - labor_cost - social_deductible;
    let health_min = b.health_min_base.mul_rate(p.zus.health);
    let health = match i.form {
        TaxForm::Scale => income.clamp_non_negative().mul_rate(p.zus.health).max(health_min),
        TaxForm::Linear => income.clamp_non_negative().mul_rate(b.health_linear_rate).max(health_min),
        TaxForm::Lump(_) => {
            // Próg ustalany od rocznego przychodu pomniejszonego o zapłacone składki społeczne
            // (art. 81 ust. 2e–2f ustawy o świadczeniach opieki zdrowotnej).
            let annual = (revenue - social_deductible).mul_frac(12, 1);
            let tier = if annual <= b.health_lump_thresholds[0] {
                0
            } else if annual <= b.health_lump_thresholds[1] {
                1
            } else {
                2
            };
            b.health_lump_bases[tier].mul_rate(p.zus.health)
        }
    };

    // --- PIT ---
    d.revenue = revenue;
    d.social_deducted = social_deductible;
    let pit = match i.form {
        TaxForm::Scale => {
            let base = income.clamp_non_negative().round_zl();
            d.tax_base = base;
            let adv = scale_advance(&p.pit, ytd.tax_base, base, monthly_relief(&p.pit));
            ytd.tax_base += base;
            d.tax_before_relief = adv.tax_before_relief;
            d.relief = adv.relief;
            d.second_bracket = adv.second_bracket;
            adv.advance
        }
        TaxForm::Linear => {
            let room = (b.health_linear_deduction_limit - ytd.health_deducted).clamp_non_negative();
            let ded = health.min(room).min(income.clamp_non_negative());
            ytd.health_deducted += ded;
            d.health_deducted = ded;
            let base = (income - ded).clamp_non_negative().round_zl();
            d.tax_base = base;
            let tax = base.mul_rate(p.pit.linear_rate);
            d.tax_before_relief = tax;
            tax.round_zl()
        }
        TaxForm::Lump(rate) => {
            let ded = health.mul_rate(b.health_lump_deduction);
            d.health_deducted = ded;
            let base = (revenue - social_deductible - ded).clamp_non_negative().round_zl();
            d.tax_base = base;
            let tax = base.mul_rate(rate);
            d.tax_before_relief = tax;
            tax.round_zl()
        }
    };

    let net = revenue - i.costs - social_deductible - labor - health - pit;

    let mut c = Components::default();
    let w = Payer::Worker;
    c.push(K::Net, w, net);
    c.push(K::Pension, w, pension);
    c.push(K::Disability, w, disability);
    c.push(K::Sickness, w, sickness);
    c.push(K::Accident, w, accident);
    c.push(K::LaborFund, w, labor);
    c.push(K::Health, w, health);
    c.push(K::Pit, w, pit);
    c.push(K::BusinessCosts, w, i.costs);

    MonthBreakdown { gross: revenue, components: c.0, details: d }
}
