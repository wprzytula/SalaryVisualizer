//! Jednolity kształt wyniku dla wszystkich form zatrudnienia.
//!
//! Każdy miesiąc to lista składników (`Component`), które razem sumują się do
//! całkowitego kosztu (UoP/zlecenie: brutto + składki pracodawcy; B2B: przychód).
//! Wykresy czytają wyłącznie tę listę.

use crate::money::Money;

/// Rodzaj składnika wynagrodzenia.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ComponentKind {
    /// Wynagrodzenie netto „na rękę”.
    Net,
    /// Benefity pozapłacowe (karta sportowa, pakiet medyczny…) — świadczenie w naturze.
    Benefits,
    /// Wpłata do PPK.
    Ppk,
    /// Wpłata na IKZE (z wynagrodzenia netto).
    Ikze,
    /// Składka emerytalna.
    Pension,
    /// Składka rentowa.
    Disability,
    /// Składka chorobowa.
    Sickness,
    /// Składka wypadkowa.
    Accident,
    /// Fundusz Pracy (i Fundusz Solidarnościowy).
    LaborFund,
    /// Fundusz Gwarantowanych Świadczeń Pracowniczych.
    Fgsp,
    /// Składka zdrowotna (NFZ).
    Health,
    /// Podatek dochodowy (zaliczka na PIT).
    Pit,
    /// Koszty prowadzenia działalności (B2B).
    BusinessCosts,
}

impl Group {
    pub const ALL: [Group; 6] = [
        Group::Pocket,
        Group::Benefits,
        Group::Pension,
        Group::Savings,
        Group::Tax,
        Group::Costs,
    ];
}

impl ComponentKind {
    /// Kolejność wyświetlania: od „Twoje pieniądze” do „państwo”.
    pub const ALL: [ComponentKind; 13] = [
        ComponentKind::Net,
        ComponentKind::Benefits,
        ComponentKind::Ppk,
        ComponentKind::Ikze,
        ComponentKind::Pension,
        ComponentKind::Disability,
        ComponentKind::Sickness,
        ComponentKind::Accident,
        ComponentKind::LaborFund,
        ComponentKind::Fgsp,
        ComponentKind::Health,
        ComponentKind::Pit,
        ComponentKind::BusinessCosts,
    ];

    pub fn group(self) -> Group {
        use ComponentKind::*;
        match self {
            Net => Group::Pocket,
            Benefits => Group::Benefits,
            Ppk | Ikze => Group::Savings,
            Pension => Group::Pension,
            // Składki, które nie budują Twojego kapitału emerytalnego, traktujemy jak daniny.
            Disability | Sickness | Accident | LaborFund | Fgsp | Health | Pit => Group::Tax,
            BusinessCosts => Group::Costs,
        }
    }
}

/// Grupa składników — do agregowania na wykresach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    /// Na rękę.
    Pocket,
    /// Benefity w naturze.
    Benefits,
    /// Emerytura — III filar (PPK, IKZE).
    Savings,
    /// Emerytura — I filar (ZUS, konto/subkonto).
    Pension,
    /// Daniny: PIT, zdrowotna i składki ZUS poza emerytalną (rentowa, chorobowa, wypadkowa, FP, FGŚP).
    Tax,
    /// Koszty działalności.
    Costs,
}

/// Kto ponosi składnik.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Payer {
    /// Pracownik / zleceniobiorca / przedsiębiorca (potrącane z brutto lub przychodu).
    Worker,
    /// Pracodawca / zleceniodawca (ponad brutto).
    Employer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Component {
    pub kind: ComponentKind,
    pub payer: Payer,
    pub amount: Money,
}

/// Szczegóły podatkowe miesiąca — do tabeli i objaśnień.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaxDetails {
    /// Przychód podatkowy (UoP: brutto + benefity + PPK pracodawcy).
    pub revenue: Money,
    /// Przychód zwolniony z PIT (ulga dla młodych).
    pub exempt_revenue: Money,
    /// Koszty uzyskania przychodu — zwykłe (ryczałtowe lub 20%).
    pub kup_standard: Money,
    /// Koszty autorskie 50%.
    pub kup_creative: Money,
    /// Odliczone składki społeczne.
    pub social_deducted: Money,
    /// Odliczona składka zdrowotna (B2B liniowy/ryczałt).
    pub health_deducted: Money,
    /// Odliczone wpłaty na IKZE.
    pub ikze_deducted: Money,
    /// Podstawa opodatkowania (zaokrąglona do zł).
    pub tax_base: Money,
    /// Podatek przed kwotą zmniejszającą.
    pub tax_before_relief: Money,
    /// Zastosowana kwota zmniejszająca podatek.
    pub relief: Money,
    /// Czy w tym miesiącu (choć częściowo) zastosowano stawkę 32%.
    pub second_bracket: bool,
    /// Czy w tym miesiącu podstawa składek emerytalno-rentowych została ograniczona (30-krotność).
    pub zus_capped: bool,
    /// Czy w tym miesiącu koszty autorskie zostały ograniczone rocznym limitem.
    pub creative_capped: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonthBreakdown {
    /// Brutto (UoP/zlecenie) lub przychód netto z faktur (B2B).
    pub gross: Money,
    pub components: Vec<Component>,
    pub details: TaxDetails,
}

impl MonthBreakdown {
    pub fn amount(&self, kind: ComponentKind) -> Money {
        self.components.iter().filter(|c| c.kind == kind).map(|c| c.amount).sum()
    }

    pub fn amount_by(&self, kind: ComponentKind, payer: Payer) -> Money {
        self.components
            .iter()
            .filter(|c| c.kind == kind && c.payer == payer)
            .map(|c| c.amount)
            .sum()
    }

    pub fn net(&self) -> Money {
        self.amount(ComponentKind::Net)
    }

    /// Całkowity koszt (suma wszystkich składników).
    pub fn total_cost(&self) -> Money {
        self.components.iter().map(|c| c.amount).sum()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct YearBreakdown {
    pub months: Vec<MonthBreakdown>,
}

impl YearBreakdown {
    pub fn gross(&self) -> Money {
        self.months.iter().map(|m| m.gross).sum()
    }

    pub fn net(&self) -> Money {
        self.months.iter().map(|m| m.net()).sum()
    }

    pub fn total_cost(&self) -> Money {
        self.months.iter().map(|m| m.total_cost()).sum()
    }

    pub fn amount(&self, kind: ComponentKind) -> Money {
        self.months.iter().map(|m| m.amount(kind)).sum()
    }

    /// Roczna suma składników z danej grupy.
    pub fn group(&self, group: Group) -> Money {
        self.months.iter().flat_map(|m| &m.components).filter(|c| c.kind.group() == group).map(|c| c.amount).sum()
    }

    /// Roczne sumy składników, pogrupowane po (rodzaj, płatnik), w stałej kolejności, bez zer.
    pub fn totals(&self) -> Vec<Component> {
        let mut out = Vec::new();
        for kind in ComponentKind::ALL {
            for payer in [Payer::Worker, Payer::Employer] {
                let amount: Money = self.months.iter().map(|m| m.amount_by(kind, payer)).sum();
                if amount != Money::ZERO {
                    out.push(Component { kind, payer, amount });
                }
            }
        }
        out
    }

    pub fn details_sum(&self) -> TaxDetails {
        let mut d = TaxDetails::default();
        for m in &self.months {
            let x = &m.details;
            d.revenue += x.revenue;
            d.exempt_revenue += x.exempt_revenue;
            d.kup_standard += x.kup_standard;
            d.kup_creative += x.kup_creative;
            d.social_deducted += x.social_deducted;
            d.health_deducted += x.health_deducted;
            d.ikze_deducted += x.ikze_deducted;
            d.tax_base += x.tax_base;
            d.tax_before_relief += x.tax_before_relief;
            d.relief += x.relief;
            d.second_bracket |= x.second_bracket;
            d.zus_capped |= x.zus_capped;
            d.creative_capped |= x.creative_capped;
        }
        d
    }
}

/// Pomocnik do budowania listy składników (pomija zera).
#[derive(Default)]
pub(crate) struct Components(pub Vec<Component>);

impl Components {
    pub fn push(&mut self, kind: ComponentKind, payer: Payer, amount: Money) {
        if amount != Money::ZERO {
            self.0.push(Component { kind, payer, amount });
        }
    }
}
