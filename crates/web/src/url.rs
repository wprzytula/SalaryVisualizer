//! Zapis stanu w adresie (#…), żeby scenariusz można było udostępnić linkiem.
//! Wszystko zostaje w przeglądarce — bez serwera.

use salary_core::b2b::{TaxForm, ZusStage};
use salary_core::compare::CompareBasis;
use salary_core::{IkzeLimit, Money, Rate, TaxYear};

use crate::state::{Inputs, Mode};

fn zl(m: Money) -> String {
    let g = m.as_grosze();
    if g % 100 == 0 { (g / 100).to_string() } else { format!("{:.2}", g as f64 / 100.0) }
}
fn b(v: bool) -> &'static str {
    if v { "1" } else { "0" }
}

pub fn to_hash(i: &Inputs) -> String {
    let mode = match i.mode {
        Mode::Uop => "uop",
        Mode::Zlecenie => "zl",
        Mode::B2b => "b2b",
        Mode::Compare => "cmp",
    };
    let form = match i.b2b.form {
        TaxForm::Scale => "s".to_string(),
        TaxForm::Linear => "l".to_string(),
        TaxForm::Lump(r) => format!("r{}", r.0),
    };
    let zus = match i.b2b.zus {
        ZusStage::Start => "s",
        ZusStage::Preferential => "p",
        ZusStage::Full => "f",
    };
    let e = &i.emp;
    [
        format!("y={}", i.year.number()),
        format!("m={mode}"),
        format!("g={}", zl(e.gross)),
        format!("cs={}", e.creative_share.0),
        format!("kup={}", b(i.creative_on)),
        format!("ben={}", b(i.benefits_on)),
        format!("pit2={}", b(e.pit2)),
        format!("dj={}", b(e.commuting)),
        format!("u26={}", b(e.under26)),
        format!("st={}", b(e.student)),
        format!("ch={}", b(e.sickness_voluntary)),
        format!("ppk={}", b(e.ppk)),
        format!("pw={}", e.ppk_worker.0),
        format!("pe={}", e.ppk_employer.0),
        format!("wyp={}", e.accident_rate.0),
        format!("r={}", zl(i.b2b.revenue)),
        format!("k={}", zl(i.b2b.costs)),
        format!("f={form}"),
        format!("zus={zus}"),
        format!("bch={}", b(i.b2b.sickness)),
        format!("pto={}", i.pto_days),
        format!("off={}", i.b2b_days_off),
        format!("lr={}", i.compare_lump_rate.0),
        format!("grp={}", b(i.grouped)),
        format!("rok={}", b(i.yearly)),
        format!("zlh={}", b(i.zl_hourly)),
        format!("zlr={}", zl(i.zl_rate)),
        format!("b2h={}", b(i.b2b_hourly)),
        format!("b2r={}", zl(i.b2b_rate)),
        format!("hrs={}", i.hours),
        format!("py={}", i.proj_years),
        format!("pr={}", i.proj_return.0),
        format!("pz={}", i.proj_zus.0),
        format!("pp={}", i.proj_payout),
        format!("cb={}", if i.compare_basis == CompareBasis::SameNet { "n" } else { "k" }),
        format!("bn={}", zl(e.benefits)),
        format!("bd={}", zl(e.benefit_copay)),
        format!("ikze={}", b(i.ikze.enabled)),
        format!("ik={}", zl(i.ikze.yearly)),
        format!("il={}", if i.ikze.limit == IkzeLimit::Business { "b" } else { "s" }),
    ]
    .join("&")
}

pub fn from_hash(hash: &str) -> Inputs {
    let mut i = Inputs::default();
    let (mut kup, mut ben) = (None, None);
    for pair in hash.trim_start_matches('#').split('&') {
        let Some((k, v)) = pair.split_once('=') else { continue };
        let money = || v.parse::<f64>().ok().map(|x| Money::grosze((x * 100.0).round() as i64));
        let rate = || v.parse::<u32>().ok().map(Rate);
        let flag = || v == "1";
        match k {
            "y" => {
                if let Some(y) = TaxYear::ALL.into_iter().find(|y| y.number().to_string() == v) {
                    i.year = y;
                }
            }
            "m" => {
                i.mode = match v {
                    "zl" => Mode::Zlecenie,
                    "b2b" => Mode::B2b,
                    "cmp" => Mode::Compare,
                    _ => Mode::Uop,
                }
            }
            "g" => i.emp.gross = money().unwrap_or(i.emp.gross),
            "cs" => i.emp.creative_share = rate().unwrap_or_default().min(Rate::FULL),
            "pit2" => i.emp.pit2 = flag(),
            "dj" => i.emp.commuting = flag(),
            "u26" => i.emp.under26 = flag(),
            "st" => i.emp.student = flag(),
            "ch" => i.emp.sickness_voluntary = flag(),
            "ppk" => i.emp.ppk = flag(),
            "pw" => i.emp.ppk_worker = rate().unwrap_or(i.emp.ppk_worker),
            "pe" => i.emp.ppk_employer = rate().unwrap_or(i.emp.ppk_employer),
            "wyp" => i.emp.accident_rate = rate().unwrap_or(i.emp.accident_rate),
            "r" => i.b2b.revenue = money().unwrap_or(i.b2b.revenue),
            "k" => i.b2b.costs = money().unwrap_or(i.b2b.costs),
            "f" => {
                i.b2b.form = match v {
                    "s" => TaxForm::Scale,
                    "l" => TaxForm::Linear,
                    _ => v
                        .strip_prefix('r')
                        .and_then(|x| x.parse().ok())
                        .map(|bp| TaxForm::Lump(Rate(bp)))
                        .unwrap_or(i.b2b.form),
                }
            }
            "zus" => {
                i.b2b.zus = match v {
                    "s" => ZusStage::Start,
                    "p" => ZusStage::Preferential,
                    _ => ZusStage::Full,
                }
            }
            "bch" => i.b2b.sickness = flag(),
            "pto" => i.pto_days = v.parse().unwrap_or(i.pto_days),
            "off" => i.b2b_days_off = v.parse().unwrap_or(i.b2b_days_off),
            "lr" => i.compare_lump_rate = rate().unwrap_or(i.compare_lump_rate),
            "grp" => i.grouped = flag(),
            "kup" => kup = Some(flag()),
            "ben" => ben = Some(flag()),
            "rok" => i.yearly = flag(),
            "zlh" => i.zl_hourly = flag(),
            "zlr" => i.zl_rate = money().unwrap_or(i.zl_rate).clamp_non_negative(),
            "b2h" => i.b2b_hourly = flag(),
            "b2r" => i.b2b_rate = money().unwrap_or(i.b2b_rate).clamp_non_negative(),
            "cb" => i.compare_basis = if v == "n" { CompareBasis::SameNet } else { CompareBasis::SameCost },
            "py" => i.proj_years = v.parse().unwrap_or(i.proj_years).clamp(1, 50),
            "pr" => i.proj_return = rate().unwrap_or(i.proj_return).min(Rate::pct(15)),
            "pz" => i.proj_zus = rate().unwrap_or(i.proj_zus).min(Rate::pct(10)),
            "pp" => i.proj_payout = v.parse().unwrap_or(i.proj_payout).clamp(1, 40),
            "hrs" => i.hours = v.parse().unwrap_or(i.hours).min(744),
            "bn" => i.emp.benefits = money().unwrap_or_default().clamp_non_negative(),
            "bd" => i.emp.benefit_copay = money().unwrap_or_default().clamp_non_negative(),
            "ikze" => i.ikze.enabled = flag(),
            "ik" => i.ikze.yearly = money().unwrap_or(i.ikze.yearly).clamp_non_negative(),
            "il" => i.ikze.limit = if v == "b" { IkzeLimit::Business } else { IkzeLimit::Standard },
            _ => {}
        }
    }
    // Starsze linki nie mają przełączników — wnioskujemy z kwot.
    i.creative_on = kup.unwrap_or(i.emp.creative_share > Rate::ZERO);
    i.benefits_on = ben.unwrap_or(i.emp.benefits > Money::ZERO || i.emp.benefit_copay > Money::ZERO);
    i
}

/// Scenariusz A i opcjonalny B; w adresie oddzielone znakiem „~”.
pub fn read() -> (Inputs, Option<Inputs>) {
    let hash = web_sys::window().and_then(|w| w.location().hash().ok()).unwrap_or_default();
    let hash = hash.trim_start_matches('#');
    match hash.split_once('~') {
        Some((a, b)) => (from_hash(a), Some(from_hash(b))),
        None => (from_hash(hash), None),
    }
}

pub fn write(a: &Inputs, b: Option<&Inputs>) {
    let mut h = format!("#{}", to_hash(a));
    if let Some(b) = b {
        h.push('~');
        h.push_str(&to_hash(b));
    }
    if let Some(w) = web_sys::window() {
        if let Ok(hist) = w.history() {
            let _ = hist.replace_state_with_url(&wasm_bindgen_null(), "", Some(&h));
        }
    }
}

fn wasm_bindgen_null() -> leptos::wasm_bindgen::JsValue {
    leptos::wasm_bindgen::JsValue::NULL
}
