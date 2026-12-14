//! Panel ustawień — zależny od trybu (UoP / zlecenie / B2B / porównanie).

use leptos::prelude::*;
use salary_core::b2b::{LUMP_RATES, TaxForm, ZusStage};
use salary_core::{IkzeLimit, Money, Rate, TaxYear};

use super::controls::{Choice, Slider, Toggle};
use crate::i18n::pl;
use crate::state::{Inputs, Mode};

fn money_to_f64(m: Money) -> f64 {
    m.as_f64_zl()
}
fn f64_to_money(v: f64) -> Money {
    Money::grosze((v * 100.0).round() as i64)
}
fn rate_to_pct(r: Rate) -> f64 {
    r.0 as f64 / 100.0
}
fn pct_to_rate(v: f64) -> Rate {
    Rate((v * 100.0).round().max(0.0) as u32)
}

/// Sygnał tylko-do-odczytu z pola stanu.
fn field<T>(inputs: RwSignal<Inputs>, get: impl Fn(&Inputs) -> T + Send + Sync + 'static) -> Signal<T>
where
    T: Clone + Send + Sync + 'static,
{
    Signal::derive(move || inputs.with(|i| get(i)))
}

/// Callback zapisujący wartość do stanu.
fn setter<T: 'static>(inputs: RwSignal<Inputs>, set: impl Fn(&mut Inputs, T) + Send + Sync + 'static) -> Callback<T>
where
    T: Send + Sync,
{
    Callback::new(move |v: T| inputs.update(|i| set(i, v)))
}

#[component]
pub fn InputsPanel() -> impl IntoView {
    let inputs = expect_context::<RwSignal<Inputs>>();
    let mode = field(inputs, |i| i.mode);

    view! {
        <aside class="panel inputs">
            <super::scenarios::ScenarioSwitch />
            <Choice
                label="Rok podatkowy"
                options=TaxYear::ALL.iter().map(|y| (*y, y.number().to_string())).collect()
                value=field(inputs, |i| i.year)
                on_change=setter(inputs, |i, y| i.year = y)
            />
            {move || match mode.get() {
                Mode::Uop => view! { <EmploymentControls zlecenie=false /> }.into_any(),
                Mode::Zlecenie => view! { <EmploymentControls zlecenie=true /> }.into_any(),
                Mode::B2b => view! { <B2bControls /> }.into_any(),
                Mode::Compare => view! { <CompareControls /> }.into_any(),
            }}
        </aside>
    }
}

#[component]
fn EmploymentControls(zlecenie: bool) -> impl IntoView {
    let inputs = expect_context::<RwSignal<Inputs>>();
    let ppk_off = field(inputs, |i| !i.emp.ppk || (i.mode == Mode::Zlecenie && i.emp.student));
    let student = field(inputs, |i| i.emp.student);
    view! {
        <section>
            <h3>"Wynagrodzenie"</h3>
            {if zlecenie {
                view! { <PayInput b2b=false /> }.into_any()
            } else {
                view! {
                    <Slider
                        label="Brutto miesięcznie"
                        value=field(inputs, |i| money_to_f64(i.emp.gross))
                        on_change=setter(inputs, |i, v| i.emp.gross = f64_to_money(v))
                        min=0.0
                        max=60_000.0
                        step=100.0
                    />
                }
                    .into_any()
            }}
            <CreativeControls />
        </section>
        <section>
            <h3>"Podatek"</h3>
            <Toggle
                label="PIT-2 (kwota zmniejszająca 300 zł/mies.)"
                value=field(inputs, |i| i.emp.pit2)
                on_change=setter(inputs, |i, v| i.emp.pit2 = v)
            />
            {(!zlecenie)
                .then(|| {
                    view! {
                        <Toggle
                            label="Dojazd z innej miejscowości (KUP 300 zł)"
                            value=field(inputs, |i| i.emp.commuting)
                            on_change=setter(inputs, |i, v| i.emp.commuting = v)
                        />
                    }
                })}
            <Toggle
                label="Ulga dla młodych (do 26 lat)"
                value=field(inputs, |i| i.emp.under26)
                on_change=setter(inputs, |i, v| i.emp.under26 = v)
                hint="Zwolnienie z PIT przychodów do 85 528 zł rocznie."
            />
        </section>
        {zlecenie
            .then(|| {
                view! {
                    <section>
                        <h3>"Zlecenie"</h3>
                        <Toggle
                            label="Student / uczeń do 26 lat (bez ZUS i PIT)"
                            value=student
                            on_change=setter(inputs, |i, v| i.emp.student = v)
                        />
                        <Toggle
                            label="Dobrowolna składka chorobowa"
                            value=field(inputs, |i| i.emp.sickness_voluntary)
                            on_change=setter(inputs, |i, v| i.emp.sickness_voluntary = v)
                            disabled=student
                        />
                    </section>
                }
            })}
        <section>
            <h3>"Benefity od pracodawcy"</h3>
            <Toggle
                label="Mam benefity od pracodawcy"
                value=field(inputs, |i| i.benefits_on)
                on_change=setter(inputs, |i, v| i.benefits_on = v)
                hint="Karta sportowa, pakiet medyczny itp. — opodatkowane i oskładkowane, choć nie dostajesz ich w gotówce."
            />
            <Show when=move || inputs.with(|i| i.benefits_on)>
            <Slider
                label="Wartość benefitów miesięcznie"
                value=field(inputs, |i| money_to_f64(i.emp.benefits))
                on_change=setter(inputs, |i, v| i.emp.benefits = f64_to_money(v))
                min=0.0
                max=3_000.0
                step=10.0
                hint="Kwota z paska płacowej (przychód z benefitu): cena, jaką płaci pracodawca, z VAT, bez Twojej dopłaty. Nie dostajesz jej w gotówce, ale płacisz od niej ZUS, składkę zdrowotną i podatek."
            />
            <Slider
                label="Twoja dopłata do benefitów"
                value=field(inputs, |i| money_to_f64(i.emp.benefit_copay))
                on_change=setter(inputs, |i, v| i.emp.benefit_copay = f64_to_money(v))
                min=0.0
                max=1_000.0
                step=10.0
                hint="Potrącana z wynagrodzenia netto."
            />
            </Show>
        </section>
        <IkzeControls />
        <section>
            <h3>"PPK"</h3>
            <Toggle
                label="Uczestniczę w PPK"
                value=field(inputs, |i| i.emp.ppk)
                on_change=setter(inputs, |i, v| i.emp.ppk = v)
                disabled=student
            />
            <Show when=move || !ppk_off.get()>
            <Slider
                label="Wpłata pracownika"
                value=field(inputs, |i| rate_to_pct(i.emp.ppk_worker))
                on_change=setter(inputs, |i, v| i.emp.ppk_worker = pct_to_rate(v))
                min=0.5
                max=4.0
                step=0.5
                unit="%"
                disabled=ppk_off
            />
            <Slider
                label="Wpłata pracodawcy"
                value=field(inputs, |i| rate_to_pct(i.emp.ppk_employer))
                on_change=setter(inputs, |i, v| i.emp.ppk_employer = pct_to_rate(v))
                min=1.5
                max=4.0
                step=0.5
                unit="%"
                disabled=ppk_off
                hint="Wpłata pracodawcy jest przychodem pracownika — zwiększa podatek."
            />
            </Show>
        </section>
        <section>
            <h3>"Pracodawca"</h3>
            <Slider
                label="Składka wypadkowa"
                value=field(inputs, |i| rate_to_pct(i.emp.accident_rate))
                on_change=setter(inputs, |i, v| i.emp.accident_rate = pct_to_rate(v))
                min=0.67
                max=3.33
                step=0.01
                unit="%"
            />
        </section>
    }
}

#[component]
fn B2bControls() -> impl IntoView {
    let inputs = expect_context::<RwSignal<Inputs>>();
    let is_lump = field(inputs, |i| matches!(i.b2b.form, TaxForm::Lump(_)));
    let form_kind = field(inputs, |i| match i.b2b.form {
        TaxForm::Lump(_) => 2u8,
        TaxForm::Linear => 1,
        TaxForm::Scale => 0,
    });
    view! {
        <section>
            <h3>"Działalność"</h3>
            <PayInput b2b=true />
            <Slider
                label="Koszty miesięcznie"
                value=field(inputs, |i| money_to_f64(i.b2b.costs))
                on_change=setter(inputs, |i, v| i.b2b.costs = f64_to_money(v))
                min=0.0
                max=20_000.0
                step=50.0
                hint="Przy ryczałcie koszty nie obniżają podatku, ale nadal je ponosisz."
            />
        </section>
        <section>
            <h3>"Forma opodatkowania"</h3>
            <Choice
                label=""
                options=vec![(0u8, "Skala".into()), (1, "Liniowy".into()), (2, "Ryczałt".into())]
                value=form_kind
                on_change=setter(
                    inputs,
                    |i, k| {
                        i.b2b.form = match k {
                            0 => TaxForm::Scale,
                            1 => TaxForm::Linear,
                            _ => TaxForm::Lump(Rate::pct(12)),
                        }
                    },
                )
            />
            <Show when=move || is_lump.get()>
                <label class="control select">
                    <span class="label">"Stawka ryczałtu"</span>
                    <select on:change=move |ev| {
                        let idx: usize = event_target_value(&ev).parse().unwrap_or(3);
                        inputs.update(|i| i.b2b.form = TaxForm::Lump(LUMP_RATES[idx]));
                    }>
                        {LUMP_RATES
                            .iter()
                            .enumerate()
                            .map(|(idx, r)| {
                                let r = *r;
                                view! {
                                    <option
                                        value=idx.to_string()
                                        selected=move || inputs.with(|i| i.b2b.form == TaxForm::Lump(r))
                                    >
                                        {r.fmt_pl()}
                                    </option>
                                }
                            })
                            .collect_view()}
                    </select>
                </label>
            </Show>
        </section>
        <section>
            <h3>"ZUS"</h3>
            <Choice
                label=""
                options=[ZusStage::Start, ZusStage::Preferential, ZusStage::Full]
                    .into_iter()
                    .map(|s| (s, pl::zus_stage(s).to_string()))
                    .collect()
                value=field(inputs, |i| i.b2b.zus)
                on_change=setter(inputs, |i, s| i.b2b.zus = s)
            />
            <Toggle
                label="Dobrowolna składka chorobowa"
                value=field(inputs, |i| i.b2b.sickness)
                on_change=setter(inputs, |i, v| i.b2b.sickness = v)
            />
        </section>
        <IkzeControls />
    }
}

/// Stawka miesięczna albo godzinowa (zlecenie: brutto; B2B: netto z faktury).
#[component]
fn PayInput(b2b: bool) -> impl IntoView {
    let inputs = expect_context::<RwSignal<Inputs>>();
    let hourly = field(inputs, move |i| if b2b { i.b2b_hourly } else { i.zl_hourly });
    let monthly_view = move || {
        if b2b {
            view! {
                <Slider
                    label="Przychód miesięcznie (netto z faktur)"
                    value=field(inputs, |i| money_to_f64(i.b2b.revenue))
                    on_change=setter(inputs, |i, v| i.b2b.revenue = f64_to_money(v))
                    min=0.0
                    max=80_000.0
                    step=100.0
                />
            }
                .into_any()
        } else {
            view! {
                <Slider
                    label="Brutto miesięcznie"
                    value=field(inputs, |i| money_to_f64(i.emp.gross))
                    on_change=setter(inputs, |i, v| i.emp.gross = f64_to_money(v))
                    min=0.0
                    max=60_000.0
                    step=100.0
                />
            }
                .into_any()
        }
    };
    let hourly_view = move || {
        view! {
            <Slider
                label=if b2b { "Stawka za godzinę (netto z faktury)" } else { "Stawka brutto za godzinę" }
                value=field(inputs, move |i| money_to_f64(if b2b { i.b2b_rate } else { i.zl_rate }))
                on_change=setter(
                    inputs,
                    move |i, v| {
                        let m = f64_to_money(v);
                        if b2b { i.b2b_rate = m } else { i.zl_rate = m }
                    },
                )
                min=0.0
                max=if b2b { 500.0 } else { 300.0 }
                step=1.0
                unit="zł/h"
            />
            <Slider
                label="Godzin w miesiącu"
                value=field(inputs, |i| i.hours as f64)
                on_change=setter(inputs, |i, v: f64| i.hours = v.round().clamp(0.0, 744.0) as u32)
                min=0.0
                max=250.0
                step=1.0
                unit="h"
                hint="Pełny etat to średnio ok. 168 h miesięcznie."
            />
            <p class="derived">
                {move || {
                    inputs
                        .with(|i| {
                            let (m, what) = if b2b {
                                (i.b2b().revenue, "przychodu")
                            } else {
                                (i.employment(salary_core::employment::EmploymentContract::Zlecenie).gross, "brutto")
                            };
                            format!("= {} zł {what} miesięcznie", m.fmt_pl())
                        })
                }}
            </p>
        }
    };
    view! {
        <Choice
            label="Stawka"
            options=vec![(false, "Miesięczna".to_string()), (true, "Godzinowa".to_string())]
            value=hourly
            on_change=setter(
                inputs,
                move |i, v| {
                    if b2b { i.b2b_hourly = v } else { i.zl_hourly = v }
                },
            )
        />
        {move || if hourly.get() { hourly_view().into_any() } else { monthly_view() }}
    }
}

/// IKZE — wspólne dla wszystkich trybów.
#[component]
fn IkzeControls() -> impl IntoView {
    let inputs = expect_context::<RwSignal<Inputs>>();
    let off = field(inputs, |i| !i.ikze.enabled);
    let limit = Memo::new(move |_| inputs.with(|i| i.ikze_limit()));
    let label = move |l: IkzeLimit| {
        let p = inputs.with(|i| i.year.params());
        match l {
            IkzeLimit::Standard => format!("1,2× ({} zł)", l.amount(p).fmt_pl_zl()),
            IkzeLimit::Business => format!("1,8× ({} zł)", l.amount(p).fmt_pl_zl()),
        }
    };
    view! {
        <section>
            <h3>"IKZE"</h3>
            <Toggle
                label="Wpłacam na IKZE"
                value=field(inputs, |i| i.ikze.enabled)
                on_change=setter(inputs, |i, v| i.ikze.enabled = v)
                hint="Wpłaty odliczasz od dochodu (na ryczałcie — od przychodu), więc płacisz niższy podatek. W praktyce ulga wraca jako zwrot w zeznaniu rocznym; tu rozkładamy ją na miesiące."
            />
            <Show when=move || !off.get()>
            {move || {
                view! {
                    <Choice
                        label="Roczny limit wpłat"
                        options=IkzeLimit::ALL.iter().map(|l| (*l, label(*l))).collect()
                        value=field(inputs, |i| i.ikze.limit)
                        on_change=setter(inputs, |i, l| i.ikze.limit = l)
                    />
                }
            }}
            <small class="hint ikze-hint">
                "1,8× przysługuje osobom prowadzącym działalność gospodarczą (także obok etatu)."
            </small>
            {move || {
                let max = limit.get().as_f64_zl();
                view! {
                    <Slider
                        label="Wpłata roczna"
                        value=field(inputs, |i| i.ikze.yearly.min(i.ikze_limit()).as_f64_zl())
                        on_change=setter(inputs, |i, v| i.ikze.yearly = f64_to_money(v))
                        min=0.0
                        max=max
                        step=1.0
                        disabled=off
                    />
                }
            }}
            <div class="ikze-quick">
                <button
                    class="mini"
                    prop:disabled=off
                    on:click=move |_| inputs.update(|i| i.ikze.yearly = Money::zl(1_000_000))
                >
                    "Maksymalnie"
                </button>
                <span class="hint">
                    {move || {
                        inputs
                            .with(|i| {
                                let y = i.ikze.yearly.min(i.ikze_limit());
                                format!("≈ {} zł miesięcznie", y.mul_frac(1, 12).fmt_pl_zl())
                            })
                    }}
                </span>
            </div>
            </Show>
        </section>
    }
}

/// Koszty autorskie 50%: przełącznik i — gdy włączony — udział pracy twórczej.
#[component]
fn CreativeControls() -> impl IntoView {
    let inputs = expect_context::<RwSignal<Inputs>>();
    view! {
        <Toggle
            label="Koszty autorskie 50% — praca twórcza"
            value=field(inputs, |i| i.creative_on)
            on_change=setter(
                inputs,
                |i, v| {
                    i.creative_on = v;
                    if v && i.emp.creative_share == Rate::ZERO {
                        i.emp.creative_share = Rate::FULL;
                    }
                },
            )
            hint="Wynagrodzenie za przeniesienie praw autorskich (np. programowanie, projektowanie)."
        />
        <Show when=move || inputs.with(|i| i.creative_on)>
            <Slider
                label="Udział pracy twórczej"
                value=field(inputs, |i| rate_to_pct(i.emp.creative_share))
                on_change=setter(inputs, |i, v| i.emp.creative_share = pct_to_rate(v))
                min=0.0
                max=100.0
                step=5.0
                unit="%"
                hint="Część wynagrodzenia objęta kosztami 50%. Roczny limit kosztów: 120 000 zł."
            />
        </Show>
    }
}

#[component]
fn CompareControls() -> impl IntoView {
    let inputs = expect_context::<RwSignal<Inputs>>();
    view! {
        <section>
            <h3>"Porównanie"</h3>
            <Choice
                label="Porównaj przy"
                options=vec![
                    (salary_core::compare::CompareBasis::SameCost, "tym samym koszcie".to_string()),
                    (salary_core::compare::CompareBasis::SameNet, "tym samym netto".to_string()),
                ]
                value=field(inputs, |i| i.compare_basis)
                on_change=setter(inputs, |i, b| i.compare_basis = b)
            />
            <Slider
                label="Brutto na umowie o pracę"
                value=field(inputs, |i| money_to_f64(i.emp.gross))
                on_change=setter(inputs, |i, v| i.emp.gross = f64_to_money(v))
                min=0.0
                max=60_000.0
                step=100.0
            />
            <Choice
                label="Wymiar urlopu (UoP)"
                options=vec![(20u32, "20 dni".into()), (26, "26 dni".into())]
                value=field(inputs, |i| i.pto_days)
                on_change=setter(inputs, |i, d| i.pto_days = d)
            />
            <Slider
                label="B2B: niepłatne dni wolne w roku"
                value=field(inputs, |i| i.b2b_days_off as f64)
                on_change=setter(inputs, |i, v: f64| i.b2b_days_off = v.round().max(0.0) as u32)
                min=0.0
                max=60.0
                step=1.0
                unit="dni"
                hint="Urlop i choroba, za które na B2B nie wystawisz faktury."
            />
            <CreativeControls />
        </section>
        <section>
            <h3>"B2B"</h3>
            <Slider
                label="Koszty firmy miesięcznie"
                value=field(inputs, |i| money_to_f64(i.b2b.costs))
                on_change=setter(inputs, |i, v| i.b2b.costs = f64_to_money(v))
                min=0.0
                max=20_000.0
                step=50.0
            />
            <label class="control select">
                <span class="label">"Stawka ryczałtu do porównania"</span>
                <select on:change=move |ev| {
                    let idx: usize = event_target_value(&ev).parse().unwrap_or(3);
                    inputs.update(|i| i.compare_lump_rate = LUMP_RATES[idx]);
                }>
                    {LUMP_RATES
                        .iter()
                        .enumerate()
                        .map(|(idx, r)| {
                            let r = *r;
                            view! {
                                <option
                                    value=idx.to_string()
                                    selected=move || inputs.with(|i| i.compare_lump_rate == r)
                                >
                                    {r.fmt_pl()}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
            </label>
            <Choice
                label="Etap ZUS"
                options=[ZusStage::Start, ZusStage::Preferential, ZusStage::Full]
                    .into_iter()
                    .map(|s| (s, pl::zus_stage(s).to_string()))
                    .collect()
                value=field(inputs, |i| i.b2b.zus)
                on_change=setter(inputs, |i, s| i.b2b.zus = s)
            />
            <Toggle
                label="Dobrowolna składka chorobowa"
                value=field(inputs, |i| i.b2b.sickness)
                on_change=setter(inputs, |i, v| i.b2b.sickness = v)
            />
        </section>
        <section>
            <h3>"Pozostałe (UoP i zlecenie)"</h3>
            <Toggle
                label="PIT-2"
                value=field(inputs, |i| i.emp.pit2)
                on_change=setter(inputs, |i, v| i.emp.pit2 = v)
            />
            <Toggle
                label="Uczestniczę w PPK"
                value=field(inputs, |i| i.emp.ppk)
                on_change=setter(inputs, |i, v| i.emp.ppk = v)
            />
            <Toggle
                label="Ulga dla młodych (do 26 lat)"
                value=field(inputs, |i| i.emp.under26)
                on_change=setter(inputs, |i, v| i.emp.under26 = v)
            />
        </section>
        <IkzeControls />
    }
}
