//! Umowa o pracę i umowa zlecenie — wspólny silnik, liczony miesiąc po miesiącu.

use crate::breakdown::{Components, ComponentKind as K, MonthBreakdown, Payer, TaxDetails, YearBreakdown};
use crate::money::{Money, Rate};
use crate::params::YearParams;
use crate::pit::{monthly_relief, scale_advance};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EmploymentContract {
    /// Umowa o pracę.
    Uop,
    /// Umowa zlecenie.
    Zlecenie,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmploymentInput {
    pub contract: EmploymentContract,
    /// Wynagrodzenie brutto miesięcznie.
    pub gross: Money,
    /// UoP: podwyższone KUP dla dojeżdżających.
    pub commuting: bool,
    /// Złożony PIT-2 (kwota zmniejszająca podatek u płatnika).
    pub pit2: bool,
    /// Ulga dla młodych (do 26 lat) — zwolnienie z PIT do limitu.
    pub under26: bool,
    /// Zlecenie: student/uczeń do 26 lat — brak składek ZUS i NFZ.
    pub student: bool,
    /// Zlecenie: dobrowolna składka chorobowa (UoP — zawsze obowiązkowa).
    pub sickness_voluntary: bool,
    /// Udział wynagrodzenia objęty kosztami autorskimi 50% (0–100%).
    pub creative_share: Rate,
    pub ppk: bool,
    pub ppk_worker: Rate,
    pub ppk_employer: Rate,
    pub accident_rate: Rate,
}

impl EmploymentInput {
    pub fn new(contract: EmploymentContract, gross: Money, p: &YearParams) -> Self {
        Self {
            contract,
            gross,
            commuting: false,
            pit2: true,
            under26: false,
            student: false,
            sickness_voluntary: true,
            creative_share: Rate::ZERO,
            ppk: true,
            ppk_worker: p.ppk.worker_default,
            ppk_employer: p.ppk.employer_default,
            accident_rate: p.zus.accident_default,
        }
    }

    fn zus_exempt(&self) -> bool {
        self.contract == EmploymentContract::Zlecenie && self.student
    }

    fn has_sickness(&self) -> bool {
        match self.contract {
            EmploymentContract::Uop => true,
            EmploymentContract::Zlecenie => self.sickness_voluntary,
        }
    }
}

/// Stan narastający od początku roku.
#[derive(Default)]
struct Ytd {
    zus_base: Money,
    tax_base: Money,
    creative_kup: Money,
    exempt_revenue: Money,
}

pub fn compute_year(input: &EmploymentInput, p: &YearParams) -> YearBreakdown {
    let mut ytd = Ytd::default();
    let months = (0..12).map(|_| compute_month(input, p, input.gross, &mut ytd)).collect();
    YearBreakdown { months }
}

fn compute_month(i: &EmploymentInput, p: &YearParams, gross: Money, ytd: &mut Ytd) -> MonthBreakdown {
    let z = &p.zus;
    let mut c = Components::default();
    let mut d = TaxDetails::default();
    let insured = !i.zus_exempt();

    // --- Składki społeczne (podstawa emerytalno-rentowa ograniczona 30-krotnością) ---
    let (pension_base, capped) = if insured {
        let room = (p.zus_annual_cap - ytd.zus_base).clamp_non_negative();
        let b = gross.min(room);
        ytd.zus_base += b;
        (b, b < gross)
    } else {
        (Money::ZERO, false)
    };
    d.zus_capped = capped;
    let w_pension = pension_base.mul_rate(z.pension_each);
    let w_disability = pension_base.mul_rate(z.disability_worker);
    let w_sickness = if insured && i.has_sickness() { gross.mul_rate(z.sickness) } else { Money::ZERO };
    let social = w_pension + w_disability + w_sickness;

    let e_pension = pension_base.mul_rate(z.pension_each);
    let e_disability = pension_base.mul_rate(z.disability_employer);
    let e_accident = if insured { gross.mul_rate(i.accident_rate) } else { Money::ZERO };
    // FP i FGŚP nie są należne, gdy podstawa jest niższa od minimalnego wynagrodzenia
    // (FP: art. 104 ust. 1 ustawy o promocji zatrudnienia). Przy zleceniu FGŚP nalicza się
    // tylko od umów z osobami objętymi ub. emerytalnym — tu: gdy ubezpieczony.
    let e_labor = if insured && gross >= p.min_wage { gross.mul_rate(z.labor_fund) } else { Money::ZERO };
    let e_fgsp = if insured { gross.mul_rate(z.fgsp) } else { Money::ZERO };

    // --- PPK (podstawa: brutto; tylko dla osób objętych ub. emerytalnym) ---
    let ppk_on = i.ppk && insured;
    let w_ppk = if ppk_on { gross.mul_rate(i.ppk_worker) } else { Money::ZERO };
    let e_ppk = if ppk_on { gross.mul_rate(i.ppk_employer) } else { Money::ZERO };

    // --- Zdrowotna: 9% od (brutto − składki społeczne pracownika) ---
    let health = if insured { (gross - social).mul_rate(z.health) } else { Money::ZERO };

    // --- PIT ---
    // Przychód: brutto + wpłata pracodawcy do PPK (art. 12 ust. 1 ustawy o PIT).
    let revenue = gross + e_ppk;
    d.revenue = revenue;
    let exempt = if i.under26 || i.zus_exempt() {
        revenue.min((p.pit.young_limit - ytd.exempt_revenue).clamp_non_negative())
    } else {
        Money::ZERO
    };
    ytd.exempt_revenue += exempt;
    d.exempt_revenue = exempt;
    let taxable = revenue - exempt;

    let pit = if taxable > Money::ZERO {
        // Część przychodu i składek przypadająca na przychód opodatkowany (proporcja),
        // bo składki i koszty związane z przychodem zwolnionym nie są odliczane.
        let frac = |m: Money| m.mul_frac(taxable.as_grosze(), revenue.as_grosze());
        let gross_t = frac(gross);
        let social_t = frac(social);

        // Koszty autorskie (art. 22 ust. 9 pkt 3): 50% × (przychód twórczy − przypadające
        // na niego składki społeczne). Roczny limit 120 000 zł obejmuje łącznie koszty 50%
        // i przychody zwolnione w uldze dla młodych (art. 22 ust. 9aa).
        let creative_rev = gross_t.mul_rate(i.creative_share);
        let creative_social = social_t.mul_rate(i.creative_share);
        let creative_income = (creative_rev - creative_social).clamp_non_negative();
        let creative_kup_full = creative_income.mul_rate(p.pit.kup_creative_rate);
        let room = (p.pit.kup_creative_limit - ytd.creative_kup - ytd.exempt_revenue).clamp_non_negative();
        let kup_creative = creative_kup_full.min(room);
        ytd.creative_kup += kup_creative;
        d.creative_capped = kup_creative < creative_kup_full;

        // Zwykłe koszty (250/300 zł przy UoP, 20% przy zleceniu) dla części nietwórczej — łączenie
        // z kosztami 50% w jednym miesiącu jest standardową praktyką. Po wyczerpaniu limitu
        // przyjmujemy (zgodnie z przeważającą praktyką) zwykłe koszty także dla nadwyżki twórczej;
        // przy częściowym wyczerpaniu nadwyżkę liczymy proporcjonalnie.
        let creative_uncovered = if creative_kup_full > Money::ZERO {
            creative_income.mul_frac((creative_kup_full - kup_creative).as_grosze(), creative_kup_full.as_grosze())
        } else {
            Money::ZERO
        };
        let non_creative_income = (taxable - creative_rev) - (social_t - creative_social) + creative_uncovered;
        let kup_standard = match i.contract {
            EmploymentContract::Uop => {
                let lump = if i.commuting { p.pit.kup_monthly_commuting } else { p.pit.kup_monthly };
                if non_creative_income > Money::ZERO { lump.min(non_creative_income) } else { Money::ZERO }
            }
            EmploymentContract::Zlecenie => non_creative_income.clamp_non_negative().mul_rate(p.pit.kup_contract_rate),
        };

        d.kup_creative = kup_creative;
        d.kup_standard = kup_standard;
        d.social_deducted = social_t;
        let base = (taxable - kup_creative - kup_standard - social_t).clamp_non_negative().round_zl();
        d.tax_base = base;

        // Uproszczenie: przy zleceniu płatnik pobiera zaliczki zawsze wg 12% (art. 41 ust. 1),
        // a 32% dopłaca się w zeznaniu rocznym. Liczymy progresywnie od razu, żeby suma
        // roczna (i porównania) odzwierciedlały faktyczny podatek za rok.
        let relief = if i.pit2 { monthly_relief(&p.pit) } else { Money::ZERO };
        let adv = scale_advance(&p.pit, ytd.tax_base, base, relief);
        ytd.tax_base += base;
        d.tax_before_relief = adv.tax_before_relief;
        d.relief = adv.relief;
        d.second_bracket = adv.second_bracket;
        adv.advance
    } else {
        Money::ZERO
    };

    let net = gross - social - health - pit - w_ppk;

    use Payer::*;
    c.push(K::Net, Worker, net);
    c.push(K::Ppk, Worker, w_ppk);
    c.push(K::Ppk, Employer, e_ppk);
    c.push(K::Pension, Worker, w_pension);
    c.push(K::Pension, Employer, e_pension);
    c.push(K::Disability, Worker, w_disability);
    c.push(K::Disability, Employer, e_disability);
    c.push(K::Sickness, Worker, w_sickness);
    c.push(K::Accident, Employer, e_accident);
    c.push(K::LaborFund, Employer, e_labor);
    c.push(K::Fgsp, Employer, e_fgsp);
    c.push(K::Health, Worker, health);
    c.push(K::Pit, Worker, pit);

    MonthBreakdown { gross, components: c.0, details: d }
}
