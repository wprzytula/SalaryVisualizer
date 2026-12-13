//! Przypadki referencyjne — UoP i zlecenie. Wartości policzone ręcznie
//! (krok po kroku w komentarzach) i porównane z kalkulatorami publicznymi.

use salary_core::employment::{EmploymentContract::*, EmploymentInput, compute_year};
use salary_core::{ComponentKind as K, Money, Payer, Rate, TaxYear};

fn uop(gross: i64, year: TaxYear) -> EmploymentInput {
    let mut i = EmploymentInput::new(Uop, Money::zl(gross), year.params());
    i.ppk = false;
    i
}

#[test]
fn uop_10k_january_no_ppk() {
    let y = compute_year(&uop(10_000, TaxYear::Y2026), TaxYear::Y2026.params());
    let m = &y.months[0];
    // ZUS pracownika: 976,00 + 150,00 + 245,00 = 1 371,00
    assert_eq!(m.amount_by(K::Pension, Payer::Worker), Money::zl(976));
    assert_eq!(m.amount_by(K::Disability, Payer::Worker), Money::zl(150));
    assert_eq!(m.amount_by(K::Sickness, Payer::Worker), Money::zl(245));
    // Zdrowotna: 9% × 8 629,00 = 776,61
    assert_eq!(m.amount(K::Health), Money::zl_gr(776, 61));
    // Podstawa: 10 000 − 250 − 1 371 = 8 379; podatek 12% = 1 005,48 − 300 = 705,48 → 705
    assert_eq!(m.details.tax_base, Money::zl(8379));
    assert_eq!(m.amount(K::Pit), Money::zl(705));
    assert_eq!(m.net(), Money::zl_gr(7147, 39));
    // Pracodawca: 976 + 650 + 167 + 245 + 10 = 2 048 → koszt 12 048
    assert_eq!(m.total_cost(), Money::zl(12_048));
}

#[test]
fn components_sum_to_total_cost() {
    for gross in [4806, 10_000, 25_000, 40_000] {
        for share in [0, 80, 100] {
            for contract in [Uop, Zlecenie] {
                let p = TaxYear::Y2026.params();
                let mut i = EmploymentInput::new(contract, Money::zl(gross), p);
                i.creative_share = Rate::pct(share);
                let y = compute_year(&i, p);
                for m in &y.months {
                    let employer: Money = m
                        .components
                        .iter()
                        .filter(|c| c.payer == Payer::Employer)
                        .map(|c| c.amount)
                        .sum();
                    assert_eq!(m.total_cost(), m.gross + employer);
                }
            }
        }
    }
}

fn sum_by(y: &salary_core::YearBreakdown, kind: K, payer: Payer) -> Vec<Money> {
    y.months.iter().map(|m| m.amount_by(kind, payer)).collect()
}

#[test]
fn uop_40k_hits_30x_cap_in_august() {
    let p = TaxYear::Y2026.params();
    let y = compute_year(&uop(40_000, TaxYear::Y2026), p);
    let pension = sum_by(&y, K::Pension, Payer::Worker);
    // 7 × 40 000 = 280 000; w sierpniu zostaje 2 600 zł podstawy (limit 282 600)
    assert_eq!(pension[6], Money::zl(3904));
    assert_eq!(pension[7], Money::zl_gr(253, 76));
    assert_eq!(pension[8], Money::ZERO);
    assert!(y.months[7].details.zus_capped && !y.months[6].details.zus_capped);
    // Chorobowa — bez limitu
    assert_eq!(y.months[11].amount(K::Sickness), Money::zl(980));
    // Netto rośnie po przekroczeniu limitu
    assert!(y.months[8].net() > y.months[6].net() || y.months[8].details.second_bracket);
}

#[test]
fn uop_second_bracket_kicks_in() {
    let p = TaxYear::Y2026.params();
    let y = compute_year(&uop(15_000, TaxYear::Y2026), p);
    // podstawa mies.: 15 000 − 250 − 2 056,50 = 12 693,50 → 12 694; 9 × 12 694 = 114 246 < 120 000 < 10 × …
    assert_eq!(y.months[0].details.tax_base, Money::zl(12_694));
    assert!(!y.months[8].details.second_bracket);
    assert!(y.months[9].details.second_bracket);
    // październik: 5 754 zł po 12%, 6 940 zł po 32% → 690,48 + 2 220,80 − 300 = 2 611,28 → 2 611
    assert_eq!(y.months[9].amount(K::Pit), Money::zl(2611));
    // listopad: całość po 32% → 4 062,08 − 300 → 3 762
    assert_eq!(y.months[10].amount(K::Pit), Money::zl(3762));
}

#[test]
fn uop_creative_100_percent() {
    let p = TaxYear::Y2026.params();
    let mut i = uop(10_000, TaxYear::Y2026);
    i.creative_share = Rate::pct(100);
    let m = &compute_year(&i, p).months[0];
    // 50% × (10 000 − 1 371) = 4 314,50; brak zwykłych KUP
    assert_eq!(m.details.kup_creative, Money::zl_gr(4314, 50));
    assert_eq!(m.details.kup_standard, Money::ZERO);
    // podstawa 4 314,50 → 4 315; 517,80 − 300 → 218
    assert_eq!(m.amount(K::Pit), Money::zl(218));
}

#[test]
fn uop_creative_80_percent_combines_with_standard_kup() {
    let p = TaxYear::Y2026.params();
    let mut i = uop(10_000, TaxYear::Y2026);
    i.creative_share = Rate::pct(80);
    let m = &compute_year(&i, p).months[0];
    // twórcze: 8 000 − 1 096,80 = 6 903,20 → 50% = 3 451,60; reszta: 250 zł
    assert_eq!(m.details.kup_creative, Money::zl_gr(3451, 60));
    assert_eq!(m.details.kup_standard, Money::zl(250));
    // podstawa: 10 000 − 3 451,60 − 250 − 1 371 = 4 927,40 → 4 927; 591,24 − 300 → 291
    assert_eq!(m.amount(K::Pit), Money::zl(291));
}

#[test]
fn uop_creative_limit_120k() {
    let p = TaxYear::Y2026.params();
    let mut i = uop(30_000, TaxYear::Y2026);
    i.creative_share = Rate::pct(100);
    let y = compute_year(&i, p);
    let kup = sum_by_details(&y, |d| d.kup_creative);
    // 50% × (30 000 − 4 113) = 12 943,50 mies.; po 9 mies. 116 491,50; w październiku reszta 3 508,50
    assert_eq!(kup[0], Money::zl_gr(12_943, 50));
    assert_eq!(kup[9], Money::zl_gr(3508, 50));
    assert_eq!(kup[10], Money::ZERO);
    assert!(!y.months[8].details.creative_capped && y.months[9].details.creative_capped);
    assert_eq!(y.details_sum().kup_creative, Money::zl(120_000));
    // po wyczerpaniu limitu — zwykłe KUP 250 zł
    assert_eq!(y.months[10].details.kup_standard, Money::zl(250));
    assert_eq!(y.months[9].details.kup_standard, Money::zl(250));
    assert_eq!(y.months[8].details.kup_standard, Money::ZERO);
}

#[test]
fn creative_limit_shared_with_young_relief() {
    let p = TaxYear::Y2026.params();
    let mut i = uop(20_000, TaxYear::Y2026);
    i.creative_share = Rate::pct(100);
    i.under26 = true;
    let d = compute_year(&i, p).details_sum();
    assert_eq!(d.exempt_revenue, Money::zl(85_528));
    assert_eq!(d.kup_creative + d.exempt_revenue, Money::zl(120_000));
}

fn sum_by_details(y: &salary_core::YearBreakdown, f: fn(&salary_core::TaxDetails) -> Money) -> Vec<Money> {
    y.months.iter().map(|m| f(&m.details)).collect()
}

#[test]
fn zlecenie_5k_with_sickness() {
    let p = TaxYear::Y2026.params();
    let mut i = EmploymentInput::new(Zlecenie, Money::zl(5000), p);
    i.ppk = false;
    let m = &compute_year(&i, p).months[0];
    // ZUS: 488 + 75 + 122,50 = 685,50; zdrowotna 9% × 4 314,50 = 388,31
    assert_eq!(m.amount(K::Health), Money::zl_gr(388, 31));
    // KUP 20% × 4 314,50 = 862,90; podstawa 3 451,60 → 3 452; 414,24 − 300 → 114
    assert_eq!(m.details.kup_standard, Money::zl_gr(862, 90));
    assert_eq!(m.amount(K::Pit), Money::zl(114));
    assert_eq!(m.net(), Money::zl_gr(3812, 19));
}

#[test]
fn zlecenie_student_gets_gross() {
    let p = TaxYear::Y2026.params();
    let mut i = EmploymentInput::new(Zlecenie, Money::zl(4000), p);
    i.student = true;
    let y = compute_year(&i, p);
    assert_eq!(y.net(), Money::zl(48_000));
    assert_eq!(y.total_cost(), Money::zl(48_000));
}

#[test]
fn uop_with_ppk_employer_part_taxed() {
    let p = TaxYear::Y2026.params();
    let i = EmploymentInput::new(Uop, Money::zl(10_000), p); // PPK 2% + 1,5%
    let m = &compute_year(&i, p).months[0];
    assert_eq!(m.amount_by(K::Ppk, Payer::Worker), Money::zl(200));
    assert_eq!(m.amount_by(K::Ppk, Payer::Employer), Money::zl(150));
    // podstawa: 10 150 − 250 − 1 371 = 8 529; 1 023,48 − 300 → 723
    assert_eq!(m.amount(K::Pit), Money::zl(723));
    assert_eq!(m.net(), Money::zl_gr(6929, 39));
}

#[test]
fn uop_benefits_are_taxed_but_not_paid_out() {
    let p = TaxYear::Y2026.params();
    let mut i = uop(10_000, TaxYear::Y2026);
    i.benefits = Money::zl(300);
    i.benefit_copay = Money::zl(50);
    let m = &compute_year(&i, p).months[0];
    // Podstawa ZUS 10 300: 1 005,28 + 154,50 + 252,35 = 1 412,13
    assert_eq!(m.amount_by(K::Pension, Payer::Worker), Money::zl_gr(1005, 28));
    // Zdrowotna: 9% × 8 887,87 = 799,91
    assert_eq!(m.amount(K::Health), Money::zl_gr(799, 91));
    // Podstawa PIT: 10 300 − 250 − 1 412,13 = 8 637,87 → 8 638; 1 036,56 − 300 → 737
    assert_eq!(m.details.revenue, Money::zl(10_300));
    assert_eq!(m.amount(K::Pit), Money::zl(737));
    // Netto: 10 000 − 1 412,13 − 799,91 − 737 − 50 (dopłata) = 7 000,96
    assert_eq!(m.net(), Money::zl_gr(7000, 96));
    assert_eq!(m.amount_by(K::Benefits, Payer::Employer), Money::zl(300));
    assert_eq!(m.amount_by(K::Benefits, Payer::Worker), Money::zl(50));
    // Pracodawca: 1 005,28 + 669,50 + 172,01 + 252,35 + 10,30 = 2 109,44; + benefit 300
    assert_eq!(m.total_cost(), Money::zl_gr(12_409, 44));
}

#[test]
fn uop_ikze_full_limit_saves_12_percent() {
    use salary_core::{IkzeInput, IkzeLimit};
    let p = TaxYear::Y2026.params();
    let base = compute_year(&uop(10_000, TaxYear::Y2026), p);
    let mut i = uop(10_000, TaxYear::Y2026);
    i.ikze = IkzeInput { enabled: true, yearly: Money::zl(50_000), limit: IkzeLimit::Standard };
    let y = compute_year(&i, p);
    // Wpłata ograniczona limitem 1,2 × 9 420 = 11 304; ulga ≈ 12% × 11 304 = 1 356,48
    assert_eq!(y.amount(K::Ikze), Money::zl(11_304));
    assert_eq!(y.details_sum().ikze_deducted, Money::zl(11_304));
    let saved = base.amount(K::Pit) - y.amount(K::Pit);
    assert!((saved - Money::zl_gr(1356, 48)).as_grosze().abs() <= 12 * 100, "{saved}");
    // Netto (gotówka) = netto bez IKZE − wpłaty + oszczędność podatku
    assert_eq!(y.net(), base.net() - Money::zl(11_304) + saved);
    assert_eq!(y.total_cost(), base.total_cost());
}

#[test]
fn ikze_never_makes_net_negative_and_components_sum() {
    use salary_core::{IkzeInput, IkzeLimit};
    let p = TaxYear::Y2026.params();
    // (Przy brutto 0 i benefitach netto jest ujemne już przez ZUS od benefitów.)
    for gross in [500, 1500, 4806, 30_000] {
        for contract in [Uop, Zlecenie] {
            let mut i = EmploymentInput::new(contract, Money::zl(gross), p);
            i.benefits = Money::zl(200);
            i.ikze = IkzeInput { enabled: true, yearly: Money::zl(1_000_000), limit: IkzeLimit::Business };
            for m in &compute_year(&i, p).months {
                assert!(m.net() >= Money::ZERO, "{contract:?} {gross}: {}", m.net());
                assert!(m.details.ikze_deducted <= m.amount(K::Ikze));
                let worker: Money = m.components.iter().filter(|c| c.payer == Payer::Worker).map(|c| c.amount).sum();
                assert_eq!(worker, m.gross, "{contract:?} {gross}");
            }
        }
    }
}
