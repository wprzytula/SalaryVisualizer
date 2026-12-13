//! Parametry na rok 2027.
//!
//! Źródła (zweryfikowane 2026-12-13):
//! - płaca minimalna 4 950 zł: Rozp. RM z IX 2026 (Dz.U. 2026 poz. 1213)
//! - prognozowane przeciętne wynagrodzenie 10 033 zł, 30-krotność 300 990 zł: M.P. 2026 poz. 1098
//!   https://www.ifirma.pl/blog/limity-podatkowe-oraz-wskazniki-placowe-w-2027-ile-beda-wynosic/
//! - skala PIT bez zmian: reforma (próg 130 tys., 24%) zawetowana 27.11.2026
//!   https://spectax.pl/aktualnosci/progi-podatkowe-2027-weto/
//! - limit odliczenia zdrowotnej na liniowym 15 100 zł: M.P. 2026 poz. 1163
//! - FP 2,45% (1% + FS 1,45%) wg projektu budżetu; FGŚP 0,10% — założenie (niepotwierdzone).
//! - UWAGA: podstawy ryczałtowej zdrowotnej na 2027 to PROGNOZA (GUS poda Q4 2026 ok. 20.01.2027);
//!   przyjęto przeciętne wynagrodzenie Q4 2026 ≈ 9 828,50 zł (Q4 2025 × 1,065).

use super::*;

pub static PARAMS: YearParams = YearParams {
    year: 2027,
    min_wage: Money::zl(4950),
    avg_wage_forecast: Money::zl(10_033),
    zus_annual_cap: Money::zl(300_990),
    working_days: 251, // wymiar czasu pracy: 261 dni pn–pt − 8 świąt w dni robocze − 2 święta w soboty
    zus: ZusRates {
        pension_each: Rate::bp(976),
        disability_worker: Rate::bp(150),
        disability_employer: Rate::bp(650),
        sickness: Rate::bp(245),
        accident_default: Rate::bp(167),
        labor_fund: Rate::bp(245),
        fgsp: Rate::bp(10),
        health: Rate::pct(9),
    },
    pit: PitParams {
        threshold: Money::zl(120_000),
        rate_low: Rate::pct(12),
        rate_high: Rate::pct(32),
        relief_annual: Money::zl(3600),
        kup_monthly: Money::zl(250),
        kup_monthly_commuting: Money::zl(300),
        kup_contract_rate: Rate::pct(20),
        kup_creative_rate: Rate::pct(50),
        kup_creative_limit: Money::zl(120_000),
        young_limit: Money::zl(85_528),
        linear_rate: Rate::pct(19),
    },
    ppk: PpkParams {
        worker_default: Rate::pct(2),
        worker_min: Rate::bp(50),
        worker_max: Rate::pct(4),
        employer_default: Rate::bp(150),
        employer_max: Rate::pct(4),
    },
    b2b: B2bParams {
        full_base: Money::zl_gr(6019, 80),
        preferential_base: Money::zl(1485),
        pension: Rate::bp(1952),
        disability: Rate::pct(8),
        health_min_base: Money::zl(4950),
        health_linear_rate: Rate::bp(490),
        health_linear_deduction_limit: Money::zl(15_100),
        health_lump_bases: [Money::zl_gr(5897, 10), Money::zl_gr(9828, 50), Money::zl_gr(17_691, 30)],
        health_lump_thresholds: [Money::zl(60_000), Money::zl(300_000)],
        health_lump_deduction: Rate::pct(50),
    },
};
