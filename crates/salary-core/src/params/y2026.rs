//! Parametry na rok 2026.
//!
//! Źródła (zweryfikowane 2026-12-13):
//! - płaca minimalna 4 806 zł: Rozp. RM z 11.09.2025 (Dz.U. 2025 poz. 1242)
//! - prognozowane przeciętne wynagrodzenie 9 420 zł, 30-krotność 282 600 zł: M.P. 2025 poz. 1206
//!   https://ksiegowosc.infor.pl/zus-kadry/skladki/7490189
//! - stawki ZUS: https://www.zus.pl/baza-wiedzy/skladki-wskazniki-odsetki/skladki/wysokosc-skladek-na-ubezpieczenia-spoleczne
//! - skala PIT, kwota zmniejszająca, ryczałt: https://podatki.gov.pl/podatki-firmowe/pit/stawki-i-limity
//! - KUP 250/300 zł, limit kosztów autorskich 120 000 zł: https://poradnikhr.pl/blog/koszty-uzyskania-przychodu-pracownika-2026
//! - ulga dla młodych 85 528 zł: https://www.podatki.gov.pl/ulgi-i-odliczenia/ulga-dla-mlodych-pit-dla-osob-do-26-lat
//! - zdrowotna B2B: minimalna podstawa = 100% płacy minimalnej (od II 2026; reforma zawetowana),
//!   limit odliczenia na liniowym 14 100 zł, ryczałt: przeciętne wynagrodzenie Q4 2025 = 9 228,64 zł
//!   https://www.infakt.pl/blog/nowy-limit-odliczenia-skladki-zdrowotnej-w-2026-roku/

use super::*;

pub static PARAMS: YearParams = YearParams {
    year: 2026,
    min_wage: Money::zl(4806),
    avg_wage_forecast: Money::zl(9420),
    zus_annual_cap: Money::zl(282_600),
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
        full_base: Money::zl(5652),
        preferential_base: Money::zl_gr(1441, 80),
        pension: Rate::bp(1952),
        disability: Rate::pct(8),
        health_min_base: Money::zl(4806),
        health_linear_rate: Rate::bp(490),
        health_linear_deduction_limit: Money::zl(14_100),
        health_lump_bases: [Money::zl_gr(5537, 18), Money::zl_gr(9228, 64), Money::zl_gr(16_611, 55)],
        health_lump_thresholds: [Money::zl(60_000), Money::zl(300_000)],
        health_lump_deduction: Rate::pct(50),
    },
};
