//! Krzywa: przeciętne netto miesięcznie w funkcji brutto/przychodu, z krańcową
//! „stopą zatrzymania” (ile z dodatkowej złotówki kosztu trafia na rękę).

use leptos::prelude::*;

use super::monthly::{fmt_axis, nice_max};

const W: f64 = 960.0;
const H: f64 = 320.0;
const LEFT: f64 = 56.0;
const RIGHT: f64 = 44.0;
const BOTTOM: f64 = 34.0;
const TOP: f64 = 10.0;

#[derive(Clone, Debug, PartialEq)]
pub struct CurvePoint {
    /// Brutto / przychód miesięcznie.
    pub x: f64,
    /// Przeciętne netto miesięcznie.
    pub net: f64,
    /// Przeciętny koszt całkowity miesięcznie.
    pub cost: f64,
}

#[component]
pub fn NetCurve(
    #[prop(into)] points: Signal<Vec<CurvePoint>>,
    #[prop(into)] current_x: Signal<f64>,
    x_label: &'static str,
) -> impl IntoView {
    view! {
        <svg class="curve" viewBox=format!("0 0 {W} {H}") role="img">
            {move || {
                let pts = points.get();
                if pts.len() < 2 {
                    return view! {}.into_any();
                }
                let max_x = pts.last().unwrap().x;
                let max_y = nice_max(pts.iter().map(|p| p.cost.max(p.net)).fold(0.0, f64::max));
                let pw = W - LEFT - RIGHT;
                let ph = H - TOP - BOTTOM;
                let sx = move |v: f64| LEFT + v / max_x * pw;
                let sy = move |v: f64| TOP + ph - v.max(0.0) / max_y * ph;
                let sr = move |r: f64| TOP + ph - r * ph;
                let line = |f: &dyn Fn(&CurvePoint) -> f64| {
                    pts.iter()
                        .enumerate()
                        .map(|(k, p)| format!("{}{:.2},{:.2}", if k == 0 { "M" } else { "L" }, sx(p.x), sy(f(p))))
                        .collect::<String>()
                };
                let net_d = line(&|p| p.net);
                let cost_d = line(&|p| p.cost);
                let marginal_d = pts
                    .windows(2)
                    .enumerate()
                    .filter_map(|(k, w)| {
                        let dc = w[1].cost - w[0].cost;
                        (dc > 0.0).then(|| {
                            let r = ((w[1].net - w[0].net) / dc).clamp(0.0, 1.0);
                            let xm = (w[0].x + w[1].x) / 2.0;
                            format!("{}{:.2},{:.2}", if k == 0 { "M" } else { "L" }, sx(xm), sr(r))
                        })
                    })
                    .collect::<String>();
                let cx = current_x.get().min(max_x);
                let grid = (0..=4)
                    .map(|k| {
                        let v = max_y * k as f64 / 4.0;
                        let yy = sy(v);
                        view! {
                            <line x1=LEFT x2=W - RIGHT y1=yy y2=yy class="grid" />
                            <text x=LEFT - 6.0 y=yy + 4.0 text-anchor="end" class="axis">
                                {fmt_axis(v)}
                            </text>
                            <text x=W - RIGHT + 6.0 y=yy + 4.0 class="axis axis-r">
                                {format!("{}%", k * 25)}
                            </text>
                        }
                    })
                    .collect_view();
                let xticks = (0..=5)
                    .map(|k| {
                        let v = max_x * k as f64 / 5.0;
                        view! {
                            <text x=sx(v) y=H - BOTTOM + 16.0 text-anchor="middle" class="axis">
                                {fmt_axis(v)}
                            </text>
                        }
                    })
                    .collect_view();
                view! {
                    {grid}
                    {xticks}
                    <text x=LEFT + pw / 2.0 y=H - 2.0 text-anchor="middle" class="axis">
                        {x_label}
                    </text>
                    <path d=cost_d class="line cost" />
                    <path d=net_d class="line net" />
                    <path d=marginal_d class="line marginal" />
                    <line x1=sx(cx) x2=sx(cx) y1=TOP y2=TOP + ph class="cursor" />
                }
                    .into_any()
            }}
        </svg>
        <ul class="legend inline">
            <li>
                <i class="swatch-line cost"></i>
                "Koszt całkowity (śr. mies.)"
            </li>
            <li>
                <i class="swatch-line net"></i>
                "Na rękę (śr. mies.)"
            </li>
            <li>
                <i class="swatch-line marginal"></i>
                "Ile z dodatkowej złotówki kosztu trafia na rękę (prawa oś)"
            </li>
        </ul>
    }
}
