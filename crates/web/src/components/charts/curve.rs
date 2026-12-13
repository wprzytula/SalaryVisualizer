//! Krzywa: przeciętne netto miesięcznie w funkcji brutto/przychodu, z krańcową
//! „stopą zatrzymania” (ile z dodatkowej złotówki kosztu trafia na rękę)
//! i efektywną stopą danin (PIT + NFZ + ZUS poza emerytalną) w koszcie.

use leptos::prelude::*;

use super::fmt_pct;
use super::monthly::{fmt_axis, nice_max};
use crate::components::tooltip::use_tooltip;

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
    /// Przeciętne daniny miesięcznie (grupa „Daniny”).
    pub tax: f64,
}

impl CurvePoint {
    fn effective(&self) -> f64 {
        if self.cost > 0.0 { (self.tax / self.cost).clamp(0.0, 1.0) } else { 0.0 }
    }
}

/// Krańcowa część kosztu trafiająca na rękę między punktami `a` i `b`.
fn marginal(a: &CurvePoint, b: &CurvePoint) -> Option<f64> {
    let dc = b.cost - a.cost;
    (dc > 0.0).then(|| ((b.net - a.net) / dc).clamp(0.0, 1.0))
}

fn zl(v: f64) -> String {
    salary_core::Money::grosze((v * 100.0).round() as i64).fmt_pl_zl()
}

#[component]
pub fn NetCurve(
    #[prop(into)] points: Signal<Vec<CurvePoint>>,
    #[prop(into)] current_x: Signal<f64>,
    x_label: &'static str,
) -> impl IntoView {
    let tip = use_tooltip();
    let svg_ref = NodeRef::<leptos::svg::Svg>::new();
    let hover = RwSignal::new(None::<usize>);

    let on_move = move |ev: leptos::ev::MouseEvent| {
        let Some(svg) = svg_ref.get() else { return };
        let rect = svg.get_bounding_client_rect();
        if rect.width() <= 0.0 {
            return;
        }
        let x_svg = (ev.client_x() as f64 - rect.left()) / rect.width() * W;
        points.with_untracked(|pts| {
            let Some(last) = pts.last() else { return };
            let v = ((x_svg - LEFT) / (W - LEFT - RIGHT)).clamp(0.0, 1.0) * last.x;
            let k = pts
                .iter()
                .enumerate()
                .min_by(|a, b| (a.1.x - v).abs().total_cmp(&(b.1.x - v).abs()))
                .map(|(k, _)| k)
                .unwrap_or(0);
            hover.set(Some(k));
            let p = &pts[k];
            let mut lines = vec![
                format!("{x_label}: {} zł", zl(p.x)),
                format!("Na rękę: {} zł", zl(p.net)),
                format!("Koszt całkowity: {} zł", zl(p.cost)),
                format!("Daniny: {} kosztu ({} zł)", fmt_pct(p.effective() * 100.0), zl(p.tax)),
            ];
            let m = if k + 1 < pts.len() { marginal(p, &pts[k + 1]) } else { marginal(&pts[k - 1], p) };
            if let Some(m) = m {
                lines.push(format!("Z dodatkowej złotówki na rękę: {}", fmt_pct(m * 100.0)));
            }
            tip.show(&ev, lines);
        });
    };

    view! {
        <svg
            class="curve chart"
            viewBox=format!("0 0 {W} {H}")
            role="img"
            node_ref=svg_ref
            on:mousemove=on_move
            on:mouseleave=move |_| {
                hover.set(None);
                tip.hide();
            }
        >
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
                let path = |coords: Vec<(f64, f64)>| {
                    coords
                        .iter()
                        .enumerate()
                        .map(|(k, (x, y))| format!("{}{:.2},{:.2}", if k == 0 { "M" } else { "L" }, x, y))
                        .collect::<String>()
                };
                let net_d = path(pts.iter().map(|p| (sx(p.x), sy(p.net))).collect());
                let cost_d = path(pts.iter().map(|p| (sx(p.x), sy(p.cost))).collect());
                let eff_d = path(pts.iter().filter(|p| p.cost > 0.0).map(|p| (sx(p.x), sr(p.effective()))).collect());
                let marginal_d = path(
                    pts.windows(2)
                        .filter_map(|w| marginal(&w[0], &w[1]).map(|r| (sx((w[0].x + w[1].x) / 2.0), sr(r))))
                        .collect(),
                );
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
                let hovered = hover.get().and_then(|k| pts.get(k).cloned()).map(|p| {
                    view! {
                        <line x1=sx(p.x) x2=sx(p.x) y1=TOP y2=TOP + ph class="hover-line" />
                        <circle cx=sx(p.x) cy=sy(p.net) r="4" class="dot net" />
                        <circle cx=sx(p.x) cy=sy(p.cost) r="4" class="dot cost" />
                        <circle cx=sx(p.x) cy=sr(p.effective()) r="4" class="dot effective" />
                    }
                });
                view! {
                    {grid}
                    {xticks}
                    <text x=LEFT + pw / 2.0 y=H - 2.0 text-anchor="middle" class="axis">
                        {x_label}
                    </text>
                    <path d=cost_d class="line cost" />
                    <path d=net_d class="line net" />
                    <path d=eff_d class="line effective" />
                    <path d=marginal_d class="line marginal" />
                    <line x1=sx(cx) x2=sx(cx) y1=TOP y2=TOP + ph class="cursor" />
                    {hovered}
                    <rect x=LEFT y=TOP width=pw height=ph class="hit" />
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
                <i class="swatch-line effective"></i>
                "Efektywne daniny: PIT + NFZ + ZUS poza emerytalną, % kosztu (prawa oś)"
            </li>
            <li>
                <i class="swatch-line marginal"></i>
                "Ile z dodatkowej złotówki kosztu trafia na rękę (prawa oś)"
            </li>
        </ul>
    }
}
