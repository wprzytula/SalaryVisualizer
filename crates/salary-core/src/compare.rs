//! Porównanie form zatrudnienia przy tym samym koszcie pracodawcy/klienta
//! w przeliczeniu na dzień faktycznej pracy.
//!
//! Założenie: pracodawca płaci roczny koszt UoP `T` za `W − P` dni pracy
//! (W — dni robocze w roku, P — płatny urlop). Ta sama stawka za dzień pracy
//! obowiązuje przy zleceniu i B2B, ale tam dni wolne (D) są niepłatne,
//! więc roczny koszt wynosi `T × (W − D) / (W − P)`.

use crate::b2b::{self, B2bInput, TaxForm};
use crate::employment::{self, EmploymentContract, EmploymentInput};
use crate::money::Money;
use crate::params::YearParams;
use crate::YearBreakdown;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Uop,
    Zlecenie,
    B2b(TaxForm),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompareRow {
    pub variant: Variant,
    pub year: YearBreakdown,
    /// Dni faktycznie przepracowane w roku.
    pub worked_days: u32,
}

impl CompareRow {
    /// Netto za dzień faktycznej pracy.
    pub fn net_per_worked_day(&self) -> Money {
        self.year.net().mul_frac(1, self.worked_days.max(1) as i64)
    }
}

pub struct CompareInput<'a> {
    /// Ustawienia UoP (brutto, PPK, koszty autorskie…). Dla zlecenia używane te same.
    pub employment: &'a EmploymentInput,
    /// Ustawienia B2B (koszty, etap ZUS, chorobowe); przychód i forma są nadpisywane.
    pub b2b: &'a B2bInput,
    /// Płatny urlop na UoP.
    pub pto_days: u32,
    /// Niepłatne dni wolne na zleceniu/B2B.
    pub days_off: u32,
    /// Formy opodatkowania B2B do pokazania.
    pub b2b_forms: &'a [TaxForm],
}

pub fn compare(c: &CompareInput, p: &YearParams) -> Vec<CompareRow> {
    let w = p.working_days;
    let uop_in = EmploymentInput { contract: EmploymentContract::Uop, ..c.employment.clone() };
    let uop = employment::compute_year(&uop_in, p);
    let uop_worked = w.saturating_sub(c.pto_days);
    let other_worked = w.saturating_sub(c.days_off);
    let annual_cost = uop.total_cost().mul_frac(other_worked as i64, uop_worked.max(1) as i64);
    let monthly_cost = annual_cost.mul_frac(1, 12);

    let mut rows = vec![CompareRow { variant: Variant::Uop, year: uop, worked_days: uop_worked }];

    // Zlecenie: szukamy brutto, przy którym roczny koszt zleceniodawcy jest taki sam.
    let zl_template = EmploymentInput { contract: EmploymentContract::Zlecenie, ..c.employment.clone() };
    let zl_gross = solve_gross(annual_cost, monthly_cost, |g| {
        let i = EmploymentInput { gross: g, ..zl_template.clone() };
        employment::compute_year(&i, p).total_cost()
    });
    let zl = employment::compute_year(&EmploymentInput { gross: zl_gross, ..zl_template }, p);
    rows.push(CompareRow { variant: Variant::Zlecenie, year: zl, worked_days: other_worked });

    for &form in c.b2b_forms {
        let i = B2bInput { revenue: monthly_cost, form, ..c.b2b.clone() };
        rows.push(CompareRow { variant: Variant::B2b(form), year: b2b::compute_year(&i, p), worked_days: other_worked });
    }
    rows
}

/// Najmniejsze brutto z przedziału `[0, max_gross]`, dla którego `cost(brutto) ≥ target`
/// (koszt rośnie z brutto).
fn solve_gross(target: Money, max_gross: Money, cost: impl Fn(Money) -> Money) -> Money {
    let (mut lo, mut hi) = (0i64, max_gross.as_grosze().max(0));
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if cost(Money::grosze(mid)) >= target {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    Money::grosze(lo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Rate, TaxYear};

    #[test]
    fn same_days_off_means_same_cost() {
        let p = TaxYear::Y2026.params();
        let e = EmploymentInput::new(EmploymentContract::Uop, Money::zl(10_000), p);
        let b = B2bInput::new(Money::ZERO, p);
        let forms = [TaxForm::Scale, TaxForm::Linear, TaxForm::Lump(Rate::pct(12))];
        let rows = compare(&CompareInput { employment: &e, b2b: &b, pto_days: 26, days_off: 26, b2b_forms: &forms }, p);
        let uop_cost = rows[0].year.total_cost();
        for r in &rows[1..] {
            let diff = (r.year.total_cost() - uop_cost).as_grosze().abs();
            assert!(diff <= 12 * 2, "{:?}: {} vs {}", r.variant, r.year.total_cost(), uop_cost);
        }
        // B2B na liniowym przy 12 tys. kosztu daje więcej netto niż UoP
        assert!(rows[3].year.net() > rows[0].year.net());
    }

    #[test]
    fn unpaid_days_reduce_b2b_revenue() {
        let p = TaxYear::Y2026.params();
        let e = EmploymentInput::new(EmploymentContract::Uop, Money::zl(10_000), p);
        let b = B2bInput::new(Money::ZERO, p);
        let forms = [TaxForm::Linear];
        let base = compare(&CompareInput { employment: &e, b2b: &b, pto_days: 26, days_off: 26, b2b_forms: &forms }, p);
        let fewer = compare(&CompareInput { employment: &e, b2b: &b, pto_days: 26, days_off: 46, b2b_forms: &forms }, p);
        assert!(fewer[2].year.gross() < base[2].year.gross());
    }
}
