//! Silnik obliczeń wynagrodzeń wg polskiego prawa pracy i podatkowego.
//! Czysty Rust, bez zależności webowych — testowany natywnie.

pub mod b2b;
pub mod breakdown;
pub mod compare;
pub mod employment;
pub mod ikze;
pub mod money;
pub mod params;
pub mod pit;

pub use breakdown::{Component, ComponentKind, Group, MonthBreakdown, Payer, TaxDetails, YearBreakdown};
pub use ikze::{IkzeInput, IkzeLimit};
pub use money::{Money, Rate};
pub use params::{TaxYear, YearParams};
