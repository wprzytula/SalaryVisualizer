//! Stan aplikacji: jeden sygnał z wejściami + wyniki wyliczane z niego (memo).

use salary_core::b2b::{self, B2bInput};
use salary_core::employment::{self, EmploymentContract, EmploymentInput};
use salary_core::compare::{self, CompareInput, CompareRow};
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
            // Kwota ponad limitem = „wpłacam maksimum” (silnik ogranicza do limitu).
            ikze: IkzeInput { enabled: false, yearly: Money::zl(1_000_000), limit: IkzeLimit::Standard },
        }
    }
}

impl Inputs {
    pub fn employment(&self, contract: EmploymentContract) -> EmploymentInput {
        EmploymentInput { contract, ikze: self.ikze, ..self.emp.clone() }
    }

    pub fn b2b(&self) -> B2bInput {
        B2bInput { ikze: self.ikze, ..self.b2b.clone() }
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
            },
            self.year.params(),
        )
    }

    pub fn is_b2b(&self) -> bool {
        self.mode == Mode::B2b
    }
}
