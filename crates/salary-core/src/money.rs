//! Kwoty pieniężne w groszach i stawki procentowe w punktach bazowych.
//!
//! Nigdy nie używamy `f64` do obliczeń — tylko liczby całkowite z jawnym
//! zaokrąglaniem zgodnym z przepisami (do grosza lub do pełnego złotego).

use std::fmt;
use std::iter::Sum;
use std::ops::{Add, AddAssign, Neg, Sub, SubAssign};

/// Kwota w groszach.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money(pub i64);

impl Money {
    pub const ZERO: Money = Money(0);

    pub const fn grosze(g: i64) -> Self {
        Money(g)
    }

    pub const fn zl(z: i64) -> Self {
        Money(z * 100)
    }

    /// `zl_gr(1234, 56)` = 1 234,56 zł.
    pub const fn zl_gr(z: i64, gr: i64) -> Self {
        Money(z * 100 + gr)
    }

    pub fn as_grosze(self) -> i64 {
        self.0
    }

    pub fn as_f64_zl(self) -> f64 {
        self.0 as f64 / 100.0
    }

    /// Mnożenie przez stawkę, zaokrąglenie do grosza (połówki w górę, od zera).
    pub fn mul_rate(self, rate: Rate) -> Money {
        Money(div_round(self.0 as i128 * rate.0 as i128, Rate::DENOM as i128))
    }

    /// Mnożenie przez ułamek `num/den`, zaokrąglenie do grosza.
    pub fn mul_frac(self, num: i64, den: i64) -> Money {
        Money(div_round(self.0 as i128 * num as i128, den as i128))
    }

    /// Zaokrąglenie do pełnych złotych (końcówki ≥ 50 gr w górę) — art. 63 Ordynacji podatkowej.
    pub fn round_zl(self) -> Money {
        Money(div_round(self.0 as i128, 100) * 100)
    }

    pub fn max(self, other: Money) -> Money {
        if self >= other { self } else { other }
    }

    pub fn min(self, other: Money) -> Money {
        if self <= other { self } else { other }
    }

    pub fn clamp_non_negative(self) -> Money {
        self.max(Money::ZERO)
    }

    /// Format "12 345,67" (bez waluty), spacja jako separator tysięcy.
    pub fn fmt_pl(self) -> String {
        let neg = self.0 < 0;
        let abs = self.0.unsigned_abs();
        let zl = abs / 100;
        let gr = abs % 100;
        format!("{}{},{:02}", if neg { "−" } else { "" }, group_thousands(zl), gr)
    }

    /// Format "12 346" — zaokrąglone do złotych, bez groszy.
    pub fn fmt_pl_zl(self) -> String {
        let r = self.round_zl();
        let neg = r.0 < 0;
        format!("{}{}", if neg { "−" } else { "" }, group_thousands(r.0.unsigned_abs() / 100))
    }
}

fn group_thousands(mut n: u64) -> String {
    if n == 0 {
        return "0".into();
    }
    let mut parts = Vec::new();
    while n > 0 {
        parts.push(n % 1000);
        n /= 1000;
    }
    let mut s = parts.pop().unwrap().to_string();
    while let Some(p) = parts.pop() {
        s.push('\u{a0}');
        s.push_str(&format!("{p:03}"));
    }
    s
}

/// Dzielenie z zaokrągleniem połówek od zera.
fn div_round(num: i128, den: i128) -> i64 {
    debug_assert!(den > 0);
    let q = num / den;
    let r = num % den;
    let adj = if 2 * r.abs() >= den { num.signum() } else { 0 };
    (q + adj) as i64
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} zł", self.fmt_pl())
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money {
        Money(self.0 + o.0)
    }
}
impl Sub for Money {
    type Output = Money;
    fn sub(self, o: Money) -> Money {
        Money(self.0 - o.0)
    }
}
impl Neg for Money {
    type Output = Money;
    fn neg(self) -> Money {
        Money(-self.0)
    }
}
impl AddAssign for Money {
    fn add_assign(&mut self, o: Money) {
        self.0 += o.0;
    }
}
impl SubAssign for Money {
    fn sub_assign(&mut self, o: Money) {
        self.0 -= o.0;
    }
}
impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::ZERO, Add::add)
    }
}
impl<'a> Sum<&'a Money> for Money {
    fn sum<I: Iterator<Item = &'a Money>>(iter: I) -> Money {
        iter.copied().sum()
    }
}

/// Stawka procentowa w setnych częściach procenta (punktach bazowych): 9,76% = `Rate(976)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rate(pub u32);

impl Rate {
    pub const DENOM: u32 = 10_000;
    pub const ZERO: Rate = Rate(0);
    pub const FULL: Rate = Rate(10_000);

    /// `Rate::bp(976)` = 9,76%.
    pub const fn bp(bp: u32) -> Self {
        Rate(bp)
    }

    /// `Rate::pct(9)` = 9%.
    pub const fn pct(p: u32) -> Self {
        Rate(p * 100)
    }

    pub fn as_f64(self) -> f64 {
        self.0 as f64 / Self::DENOM as f64
    }

    /// Format "9,76%" (bez zbędnych zer).
    pub fn fmt_pl(self) -> String {
        let whole = self.0 / 100;
        let frac = self.0 % 100;
        if frac == 0 {
            format!("{whole}%")
        } else if frac % 10 == 0 {
            format!("{whole},{}%", frac / 10)
        } else {
            format!("{whole},{frac:02}%")
        }
    }
}

impl Add for Rate {
    type Output = Rate;
    fn add(self, o: Rate) -> Rate {
        Rate(self.0 + o.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_rounding() {
        // 10 000,00 × 9,76% = 976,00
        assert_eq!(Money::zl(10_000).mul_rate(Rate::bp(976)), Money::zl(976));
        // 4 806,00 × 1,5% = 72,09
        assert_eq!(Money::zl(4806).mul_rate(Rate::bp(150)), Money::zl_gr(72, 9));
        // 0,05 × 50% = 0,025 → 0,03 (połówka w górę)
        assert_eq!(Money(5).mul_rate(Rate::pct(50)), Money(3));
        assert_eq!(Money(-5).mul_rate(Rate::pct(50)), Money(-3));
    }

    #[test]
    fn round_zl() {
        assert_eq!(Money::zl_gr(10, 49).round_zl(), Money::zl(10));
        assert_eq!(Money::zl_gr(10, 50).round_zl(), Money::zl(11));
        assert_eq!((-Money::zl_gr(10, 50)).round_zl(), Money::zl(-11));
    }

    #[test]
    fn formatting() {
        assert_eq!(Money::zl_gr(1_234_567, 8).fmt_pl(), "1\u{a0}234\u{a0}567,08");
        assert_eq!(Money::zl_gr(999, 50).fmt_pl_zl(), "1\u{a0}000");
        assert_eq!(Rate::bp(976).fmt_pl(), "9,76%");
        assert_eq!(Rate::bp(850).fmt_pl(), "8,5%");
        assert_eq!(Rate::pct(12).fmt_pl(), "12%");
    }
}
