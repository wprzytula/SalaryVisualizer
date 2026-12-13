//! Kolory składników — spójne na wszystkich wykresach.
//! Ciemniejszy odcień: pracownik; jaśniejszy: pracodawca.

use salary_core::{ComponentKind as K, Group, Payer};

pub fn color(kind: K, payer: Payer) -> &'static str {
    let worker = payer == Payer::Worker;
    match kind {
        K::Net => "#2e9d5b",
        K::Benefits => if worker { "#7fae2e" } else { "#b8d67a" },
        K::Ikze => "#0b7285",
        K::Ppk => if worker { "#17a2b8" } else { "#7fd3e0" },
        K::Pension => if worker { "#3366cc" } else { "#8fadeb" },
        K::Disability => if worker { "#7b52c7" } else { "#b9a1e6" },
        K::Sickness => "#c46bb0",
        K::Accident => "#e8a33d",
        K::LaborFund => "#a0826d",
        K::Fgsp => "#b8b0a8",
        K::Health => "#e05f5f",
        K::Pit => "#a8323e",
        K::BusinessCosts => "#6c757d",
    }
}

pub fn group_color(g: Group) -> &'static str {
    match g {
        Group::Pocket => "#2e9d5b",
        Group::Benefits => "#9cc45a",
        Group::Savings => "#17a2b8",
        Group::Pension => "#3366cc",
        Group::Insurance => "#9b7fd6",
        Group::Tax => "#c0444f",
        Group::Costs => "#6c757d",
    }
}
