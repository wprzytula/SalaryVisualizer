//! Stan aplikacji: jeden sygnał z wejściami + wyniki wyliczane z niego (memo).

use salary_core::b2b::{self, B2bInput};
use salary_core::employment::{self, EmploymentContract, EmploymentInput};
use salary_core::compare::{self, CompareBasis, CompareInput, CompareRow};
use salary_core::b2b::TaxForm;
use salary_core::{IkzeInput, IkzeLimit, Money, Rate, TaxYear, YearBreakdown};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Uop,
    Zlecenie,
    B2b,
    Compare,
}

impl Mode {
    pub const ALL: [Mode; 4] = [Mode::Uop, Mode::Zlecenie, Mode::B2b, Mode::Compare];

    pub fn label(self) -> &'static str {
        match self {
            Mode::Uop => "Umowa o pracę",
            Mode::Zlecenie => "Umowa zlecenie",
            Mode::B2b => "B2B (samozatrudnienie)",
            Mode::Compare => "Porównanie",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Inputs {
    pub year: TaxYear,
    pub mode: Mode,
    /// Wspólne ustawienia UoP i zlecenia (pole `contract` ustawiane wg trybu).
    pub emp: EmploymentInput,
    pub b2b: B2bInput,
    /// Dni urlopu wypoczynkowego (20 lub 26).
    pub pto_days: u32,
    /// B2B: dni wolne (niepłatne) w roku — urlop i choroba.
    pub b2b_days_off: u32,
    /// Stawka ryczałtu pokazywana w porównaniu.
    pub compare_lump_rate: Rate,
    /// Widok zgrupowany (kilka kategorii zamiast wszystkich składników).
    pub grouped: bool,
    /// Pasek i pierścień: wartości roczne zamiast przeciętnego miesiąca.
    pub yearly: bool,
    /// Koszty autorskie 50% włączone (udział twórczy w `emp.creative_share`).
    pub creative_on: bool,
    /// Benefity od pracodawcy włączone (kwoty w `emp.benefits`, `emp.benefit_copay`).
    pub benefits_on: bool,
    /// Porównanie przy tym samym koszcie albo tym samym netto.
    pub compare_basis: CompareBasis,
    /// Zlecenie: stawka godzinowa zamiast miesięcznej.
    pub zl_hourly: bool,
    /// Zlecenie: stawka brutto za godzinę.
    pub zl_rate: Money,
    /// B2B: stawka godzinowa zamiast miesięcznej.
    pub b2b_hourly: bool,
    /// B2B: stawka netto (z faktury) za godzinę.
    pub b2b_rate: Money,
    /// Liczba godzin w miesiącu (przy stawce godzinowej).
    pub hours: u32,
    /// Prognoza emerytalna: liczba lat oszczędzania.
    pub proj_years: u32,
    /// Prognoza: realna stopa zwrotu PPK/IKZE (ponad inflację).
    pub proj_return: Rate,
    /// Prognoza: realna waloryzacja składek w ZUS.
    pub proj_zus: Rate,
    /// Prognoza: okres wypłaty (lata).
    pub proj_payout: u32,
    /// IKZE — wspólne dla wszystkich form (żeby porównanie było uczciwe).
    pub ikze: IkzeInput,
}

impl Default for Inputs {
    fn default() -> Self {
        let year = TaxYear::Y2026;
        let p = year.params();
        Self {
            year,
            mode: Mode::Uop,
            emp: EmploymentInput::new(EmploymentContract::Uop, Money::zl(10_000), p),
            b2b: B2bInput::new(Money::zl(15_000), p),
            pto_days: 26,
            b2b_days_off: 26,
            compare_lump_rate: Rate::pct(12),
            grouped: false,
            yearly: false,
            compare_basis: CompareBasis::SameCost,
            creative_on: false,
            benefits_on: false,
            proj_years: 30,
            proj_return: Rate::pct(3),
            proj_zus: Rate::pct(2),
            proj_payout: 20,
            zl_hourly: false,
            zl_rate: Money::zl(60),
            b2b_hourly: false,
            b2b_rate: Money::zl(100),
            hours: 168,
            // Kwota ponad limitem = „wpłacam maksimum” (silnik ogranicza do limitu).
            ikze: IkzeInput { enabled: false, yearly: Money::zl(1_000_000), limit: IkzeLimit::Standard },
        }
    }
}

impl Inputs {
    pub fn employment(&self, contract: EmploymentContract) -> EmploymentInput {
        let gross = if contract == EmploymentContract::Zlecenie && self.zl_hourly {
            self.zl_rate.mul_frac(self.hours as i64, 1)
        } else {
            self.emp.gross
        };
        let mut e = EmploymentInput { contract, gross, ikze: self.ikze, ..self.emp.clone() };
        // Wyłączone opcje nie wpływają na wynik, ale ich ustawienia zostają zapamiętane.
        if !self.creative_on {
            e.creative_share = Rate::ZERO;
        }
        if !self.benefits_on {
            e.benefits = Money::ZERO;
            e.benefit_copay = Money::ZERO;
        }
        e
    }

    pub fn b2b(&self) -> B2bInput {
        let revenue = if self.b2b_hourly { self.b2b_rate.mul_frac(self.hours as i64, 1) } else { self.b2b.revenue };
        B2bInput { revenue, ikze: self.ikze, ..self.b2b.clone() }
    }

    /// Kwota na osi X wykresów: brutto (UoP/zlecenie) lub przychód (B2B) — po uwzględnieniu stawki godzinowej.
    pub fn amount(&self) -> Money {
        match self.mode {
            Mode::B2b => self.b2b().revenue,
            Mode::Zlecenie => self.employment(EmploymentContract::Zlecenie).gross,
            _ => self.emp.gross,
        }
    }

    /// Kopia z podaną kwotą miesięczną (wyłącza stawkę godzinową) — do krzywej.
    pub fn with_amount(&self, m: Money) -> Inputs {
        let mut j = self.clone();
        j.zl_hourly = false;
        j.b2b_hourly = false;
        if j.is_b2b() {
            j.b2b.revenue = m;
        } else {
            j.emp.gross = m;
        }
        j
    }

    pub fn ikze_limit(&self) -> Money {
        self.ikze.limit.amount(self.year.params())
    }

    /// Wynik dla bieżącego trybu (Porównanie → UoP).
    pub fn compute(&self) -> YearBreakdown {
        let p = self.year.params();
        match self.mode {
            Mode::Uop | Mode::Compare => employment::compute_year(&self.employment(EmploymentContract::Uop), p),
            Mode::Zlecenie => employment::compute_year(&self.employment(EmploymentContract::Zlecenie), p),
            Mode::B2b => b2b::compute_year(&self.b2b(), p),
        }
    }

    pub fn compare(&self) -> Vec<CompareRow> {
        let forms = [TaxForm::Scale, TaxForm::Linear, TaxForm::Lump(self.compare_lump_rate)];
        let employment = self.employment(EmploymentContract::Uop);
        let b2b = self.b2b();
        compare::compare(
            &CompareInput {
                employment: &employment,
                b2b: &b2b,
                pto_days: self.pto_days,
                days_off: self.b2b_days_off,
                b2b_forms: &forms,
                basis: self.compare_basis,
            },
            self.year.params(),
        )
    }

    pub fn is_b2b(&self) -> bool {
        self.mode == Mode::B2b
    }
}
