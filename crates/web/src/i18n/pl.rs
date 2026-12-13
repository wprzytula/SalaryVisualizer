//! Wszystkie teksty interfejsu (po polsku). Kolejne języki — kolejne moduły o tym samym API.

use salary_core::b2b::{TaxForm, ZusStage};
use salary_core::{ComponentKind as K, Group, Payer};

pub fn kind(kind: K) -> &'static str {
    match kind {
        K::Net => "Na rękę",
        K::Benefits => "Benefity",
        K::Ppk => "PPK",
        K::Ikze => "IKZE",
        K::Pension => "Emerytalna",
        K::Disability => "Rentowa",
        K::Sickness => "Chorobowa",
        K::Accident => "Wypadkowa",
        K::LaborFund => "Fundusz Pracy",
        K::Fgsp => "FGŚP",
        K::Health => "Zdrowotna (NFZ)",
        K::Pit => "Podatek PIT",
        K::BusinessCosts => "Koszty firmy",
    }
}

pub fn kind_desc(kind: K) -> &'static str {
    match kind {
        K::Net => "Kwota przelewana na Twoje konto.",
        K::Benefits => "Karta sportowa, opieka medyczna itp. — świadczenie w naturze: opodatkowane i oskładkowane, ale niewypłacane. Część pracownika to jego dopłata potrącana z pensji.",
        K::Ppk => "Pracownicze Plany Kapitałowe — Twoje oszczędności (wpłata podstawowa i dodatkowa).",
        K::Ikze => "Twoja wpłata na Indywidualne Konto Zabezpieczenia Emerytalnego — odliczana od podstawy opodatkowania.",
        K::Pension => "Trafia na Twoje konto w ZUS i zwiększa przyszłą emeryturę.",
        K::Disability => "Ubezpieczenie na wypadek niezdolności do pracy (renta).",
        K::Sickness => "Finansuje zasiłek chorobowy i macierzyński.",
        K::Accident => "Ubezpieczenie od wypadków przy pracy i chorób zawodowych.",
        K::LaborFund => "Fundusz Pracy i Fundusz Solidarnościowy.",
        K::Fgsp => "Fundusz Gwarantowanych Świadczeń Pracowniczych — pensje przy upadłości pracodawcy.",
        K::Health => "Składka na Narodowy Fundusz Zdrowia.",
        K::Pit => "Zaliczka na podatek dochodowy od osób fizycznych.",
        K::BusinessCosts => "Koszty prowadzenia działalności (sprzęt, księgowość itp.).",
    }
}

pub fn payer(p: Payer) -> &'static str {
    match p {
        Payer::Worker => "pracownik",
        Payer::Employer => "pracodawca",
    }
}

/// Etykieta składnika; `with_payer` — dopisuje stronę (pracownik/pracodawca).
pub fn component(k: K, p: Payer, with_payer: bool) -> String {
    if with_payer && k != K::Net && k != K::Ikze && k != K::Pit && k != K::Health && k != K::BusinessCosts {
        format!("{} ({})", kind(k), payer(p))
    } else {
        kind(k).to_string()
    }
}

pub fn group(g: Group) -> &'static str {
    match g {
        Group::Pocket => "Na rękę",
        Group::Benefits => "Benefity",
        Group::Savings => "Emerytura — III filar",
        Group::Pension => "Emerytura — I filar",
        Group::Tax => "Daniny (US, NFZ, ZUS)",
        Group::Costs => "Koszty firmy",
    }
}

pub fn group_desc(g: Group) -> &'static str {
    match g {
        Group::Pocket => "Kwota przelewana na Twoje konto.",
        Group::Benefits => "Benefity pozapłacowe (wartość od pracodawcy i Twoja dopłata).",
        Group::Savings => "Dobrowolne oszczędzanie na emeryturę: PPK (wpłaty pracownika i pracodawcy) i IKZE.",
        Group::Pension => "Składki emerytalne — zapisywane na Twoim koncie w ZUS (system publiczny).",
        Group::Tax => "Pieniądze, które nie wracają do Ciebie jako kapitał: PIT (Urząd Skarbowy), składka zdrowotna (NFZ) oraz składki ZUS inne niż emerytalna — rentowa, chorobowa, wypadkowa, FP i FGŚP.",
        Group::Costs => "Koszty prowadzenia działalności.",
    }
}

pub fn tax_form(f: TaxForm) -> String {
    match f {
        TaxForm::Scale => "Skala podatkowa (12% / 32%)".into(),
        TaxForm::Linear => "Podatek liniowy (19%)".into(),
        TaxForm::Lump(r) => format!("Ryczałt {}", r.fmt_pl()),
    }
}

pub fn zus_stage(s: ZusStage) -> &'static str {
    match s {
        ZusStage::Start => "Ulga na start (tylko zdrowotna)",
        ZusStage::Preferential => "Preferencyjny ZUS",
        ZusStage::Full => "Pełny ZUS",
    }
}

pub const MONTHS: [&str; 12] =
    ["sty", "lut", "mar", "kwi", "maj", "cze", "lip", "sie", "wrz", "paź", "lis", "gru"];

pub const MONTHS_FULL: [&str; 12] = [
    "Styczeń",
    "Luty",
    "Marzec",
    "Kwiecień",
    "Maj",
    "Czerwiec",
    "Lipiec",
    "Sierpień",
    "Wrzesień",
    "Październik",
    "Listopad",
    "Grudzień",
];
