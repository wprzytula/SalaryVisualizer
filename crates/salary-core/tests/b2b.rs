//! Przypadki referencyjne — B2B (2026).

use salary_core::b2b::{B2bInput, TaxForm, ZusStage, compute_year};
use salary_core::{ComponentKind as K, Money, Rate, TaxYear};

fn b2b(revenue: i64, form: TaxForm, zus: ZusStage) -> B2bInput {
    let mut i = B2bInput::new(Money::zl(revenue), TaxYear::Y2026.params());
    i.form = form;
    i.zus = zus;
    i
}

#[test]
fn full_zus_amounts_2026() {
    let y = compute_year(&b2b(20_000, TaxForm::Linear, ZusStage::Full), TaxYear::Y2026.params());
    let m = &y.months[0];
    assert_eq!(m.amount(K::Pension), Money::zl_gr(1103, 27));
    assert_eq!(m.amount(K::Disability), Money::zl_gr(452, 16));
    assert_eq!(m.amount(K::Sickness), Money::zl_gr(138, 47));
    assert_eq!(m.amount(K::Accident), Money::zl_gr(94, 39));
    assert_eq!(m.amount(K::LaborFund), Money::zl_gr(138, 47));
}

#[test]
fn linear_20k() {
    let y = compute_year(&b2b(20_000, TaxForm::Linear, ZusStage::Full), TaxYear::Y2026.params());
    let m = &y.months[0];
    // dochód 20 000 − 138,47 (FP jako koszt) − 1 788,29 = 18 073,24; zdrowotna 4,9% = 885,59
    assert_eq!(m.amount(K::Health), Money::zl_gr(885, 59));
    // podstawa 17 187,65 → 17 188; 19% = 3 265,72 → 3 266
    assert_eq!(m.amount(K::Pit), Money::zl(3266));
    assert_eq!(m.net(), Money::zl_gr(13_921, 65));
    assert_eq!(m.total_cost(), Money::zl(20_000));
}

#[test]
fn linear_health_deduction_limit() {
    let y = compute_year(&b2b(40_000, TaxForm::Linear, ZusStage::Full), TaxYear::Y2026.params());
    assert_eq!(y.details_sum().health_deducted, Money::zl(14_100));
}

#[test]
fn lump_12_percent_20k() {
    let y = compute_year(&b2b(20_000, TaxForm::Lump(Rate::pct(12)), ZusStage::Full), TaxYear::Y2026.params());
    let m = &y.months[0];
    // 240 tys. rocznie → środkowy próg: 830,58
    assert_eq!(m.amount(K::Health), Money::zl_gr(830, 58));
    // podstawa 20 000 − 1 788,29 − 415,29 = 17 796,42 → 17 796; 12% → 2 136
    assert_eq!(m.amount(K::Pit), Money::zl(2136));
    assert_eq!(m.net(), Money::zl_gr(15_106, 66));
}

#[test]
fn scale_preferential_10k() {
    let y = compute_year(&b2b(10_000, TaxForm::Scale, ZusStage::Preferential), TaxYear::Y2026.params());
    let m = &y.months[0];
    assert_eq!(m.amount(K::LaborFund), Money::ZERO);
    // społeczne 456,18; zdrowotna 9% × 9 543,82 = 858,94; podstawa 9 544; 1 145,28 − 300 → 845
    assert_eq!(m.amount(K::Health), Money::zl_gr(858, 94));
    assert_eq!(m.amount(K::Pit), Money::zl(845));
    assert_eq!(m.net(), Money::zl_gr(7839, 88));
}

#[test]
fn start_relief_minimum_health() {
    let y = compute_year(&b2b(3_000, TaxForm::Linear, ZusStage::Start), TaxYear::Y2026.params());
    // minimalna zdrowotna 2026: 9% × 4 806 = 432,54
    assert_eq!(y.months[0].amount(K::Health), Money::zl_gr(432, 54));
}

#[test]
fn lump_health_tier_uses_revenue_minus_social() {
    let p = TaxYear::Y2026.params();
    // 5 500 × 12 = 66 000, ale po odjęciu składek społecznych (21 459,48) = 44 540,52 → najniższy próg
    let y = compute_year(&b2b(5_500, TaxForm::Lump(Rate::pct(12)), ZusStage::Full), p);
    assert_eq!(y.months[0].amount(K::Health), Money::zl_gr(498, 35));
    // 26 000 × 12 = 312 000; po składkach 290 540,52 → środkowy próg
    let y = compute_year(&b2b(26_000, TaxForm::Lump(Rate::pct(12)), ZusStage::Full), p);
    assert_eq!(y.months[0].amount(K::Health), Money::zl_gr(830, 58));
}

#[test]
fn lump_ikze_deducted_from_revenue() {
    use salary_core::{IkzeInput, IkzeLimit};
    let p = TaxYear::Y2026.params();
    let plain = compute_year(&b2b(20_000, TaxForm::Lump(Rate::pct(12)), ZusStage::Full), p);
    let mut i = b2b(20_000, TaxForm::Lump(Rate::pct(12)), ZusStage::Full);
    i.ikze = IkzeInput { enabled: true, yearly: Money::zl(16_956), limit: IkzeLimit::Business };
    let y = compute_year(&i, p);
    // 1 413 zł/mies. × 12% = 169,56 mniej podatku miesięcznie (± zaokrąglenie do zł)
    let saved = plain.amount(K::Pit) - y.amount(K::Pit);
    assert!((saved - Money::zl_gr(2034, 72)).as_grosze().abs() <= 12 * 100, "{saved}");
    assert_eq!(y.amount(K::Health), plain.amount(K::Health));
    assert_eq!(y.total_cost(), plain.total_cost());
}

#[test]
fn ikze_never_makes_b2b_net_negative() {
    use salary_core::{IkzeInput, IkzeLimit};
    let p = TaxYear::Y2026.params();
    for revenue in [0, 2_000, 5_000, 40_000] {
        for form in [TaxForm::Scale, TaxForm::Linear, TaxForm::Lump(Rate::pct(12))] {
            let mut i = b2b(revenue, form, ZusStage::Full);
            i.ikze = IkzeInput { enabled: true, yearly: Money::zl(1_000_000), limit: IkzeLimit::Business };
            for m in &compute_year(&i, p).months {
                // Przy bardzo niskim przychodzie netto bywa ujemne już przez sam ZUS — pomijamy.
                if revenue >= 5_000 {
                    assert!(m.net() >= Money::ZERO, "{form:?} {revenue}: {}", m.net());
                }
            }
        }
    }
}
