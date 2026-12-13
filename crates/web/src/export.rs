//! Pobieranie plików bez serwera: CSV z tabel i SVG z wykresów.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use salary_core::Money;

/// Zapisuje treść jako plik (Blob + tymczasowy link).
pub fn download(filename: &str, mime: &str, content: &str) {
    let parts = js_sys_array(content);
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts) else { return };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else { return };
    if let Ok(a) = document().create_element("a") {
        if let Ok(a) = a.dyn_into::<web_sys::HtmlAnchorElement>() {
            a.set_href(&url);
            a.set_download(filename);
            a.click();
        }
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}

fn js_sys_array(s: &str) -> leptos::wasm_bindgen::JsValue {
    let arr = web_sys::js_sys::Array::new();
    arr.push(&leptos::wasm_bindgen::JsValue::from_str(s));
    arr.into()
}

/// Kwota w formacie dla polskiego Excela: przecinek dziesiętny, bez separatora tysięcy.
pub fn csv_money(m: Money) -> String {
    let g = m.as_grosze();
    let sign = if g < 0 { "-" } else { "" };
    let g = g.abs();
    format!("{sign}{},{:02}", g / 100, g % 100)
}

/// Pole CSV (średnik jako separator) — w cudzysłowie, gdy trzeba.
pub fn csv_field(s: &str) -> String {
    if s.contains([';', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() }
}

/// Wiersze → CSV z BOM (żeby Excel rozpoznał UTF-8).
pub fn to_csv(rows: &[Vec<String>]) -> String {
    let mut out = String::from("\u{feff}");
    for r in rows {
        out.push_str(&r.iter().map(|c| csv_field(c)).collect::<Vec<_>>().join(";"));
        out.push_str("\r\n");
    }
    out
}

/// Właściwości stylu przenoszone do eksportowanego SVG (CSS strony nie jedzie z plikiem).
const STYLE_PROPS: [&str; 13] = [
    "fill",
    "fill-opacity",
    "stroke",
    "stroke-width",
    "stroke-dasharray",
    "stroke-linecap",
    "stroke-linejoin",
    "opacity",
    "font-size",
    "font-weight",
    "font-family",
    "paint-order",
    "text-decoration",
];

/// Serializuje SVG z wbudowanymi stylami wyliczonymi przez przeglądarkę.
pub fn svg_markup(svg: &web_sys::Element) -> Option<String> {
    let clone = svg.clone_node_with_deep(true).ok()?.dyn_into::<web_sys::Element>().ok()?;
    let win = window();
    let originals = svg.query_selector_all("*").ok()?;
    let copies = clone.query_selector_all("*").ok()?;
    for k in 0..originals.length() {
        let (Some(o), Some(c)) = (originals.item(k), copies.item(k)) else { continue };
        let (Ok(o), Ok(c)) = (o.dyn_into::<web_sys::Element>(), c.dyn_into::<web_sys::Element>()) else { continue };
        let Ok(Some(cs)) = win.get_computed_style(&o) else { continue };
        let style: String = STYLE_PROPS
            .iter()
            .filter_map(|p| cs.get_property_value(p).ok().filter(|v| !v.is_empty()).map(|v| format!("{p}:{v};")))
            .collect();
        let _ = c.set_attribute("style", &style);
        let _ = c.remove_attribute("class");
    }
    // Tło karty i wymiary z viewBox, żeby plik wyglądał tak samo poza stroną.
    let bg = win
        .get_computed_style(&svg.closest(".card").ok().flatten().unwrap_or_else(|| svg.clone()))
        .ok()
        .flatten()
        .and_then(|cs| cs.get_property_value("background-color").ok())
        .unwrap_or_else(|| "#ffffff".into());
    let _ = clone.set_attribute("xmlns", "http://www.w3.org/2000/svg");
    let _ = clone.set_attribute("style", &format!("background:{bg};font-family:system-ui,sans-serif"));
    if let Some(vb) = svg.get_attribute("viewBox") {
        let dims: Vec<&str> = vb.split_whitespace().collect();
        if dims.len() == 4 {
            let _ = clone.set_attribute("width", dims[2]);
            let _ = clone.set_attribute("height", dims[3]);
        }
    }
    web_sys::XmlSerializer::new().ok()?.serialize_to_string(&clone).ok()
}

/// Przycisk „⬇ SVG” — eksportuje pierwszy wykres SVG z karty, w której się znajduje.
#[component]
pub fn SvgDownload(name: &'static str) -> impl IntoView {
    let on_click = move |ev: leptos::ev::MouseEvent| {
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let Some(svg) = target.closest(".card").ok().flatten().and_then(|c| c.query_selector("svg.chart").ok().flatten())
        else {
            return;
        };
        if let Some(markup) = svg_markup(&svg) {
            download(&format!("{name}.svg"), "image/svg+xml;charset=utf-8", &markup);
        }
    };
    view! {
        <button class="mini export" title="Pobierz wykres jako SVG" on:click=on_click>
            "⬇ SVG"
        </button>
    }
}

/// Przycisk „⬇ CSV” — wiersze generowane w chwili kliknięcia.
#[component]
pub fn CsvDownload(name: &'static str, rows: Callback<(), Vec<Vec<String>>>) -> impl IntoView {
    view! {
        <button
            class="mini export"
            title="Pobierz tabelę jako CSV (Excel)"
            on:click=move |ev| {
                ev.stop_propagation();
                ev.prevent_default();
                download(&format!("{name}.csv"), "text/csv;charset=utf-8", &to_csv(&rows.run(())));
            }
        >
            "⬇ CSV"
        </button>
    }
}
