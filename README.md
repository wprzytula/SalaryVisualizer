# SalaryVisualizer

Kalkulator i wizualizacja składników wynagrodzenia (UoP, zlecenie, B2B) — aplikacja
w całości po stronie przeglądarki (Rust + Leptos → WASM), bez żadnych zapytań sieciowych.

## Uruchomienie

```sh
rustup target add wasm32-unknown-unknown   # jednorazowo
cargo install trunk                        # jednorazowo
cd crates/web && trunk serve --open        # http://127.0.0.1:8080
```

Build produkcyjny: `cd crates/web && trunk build --release` → `crates/web/dist/`
(serwuj przez HTTP, np. `python -m http.server -d dist` — przeglądarki nie ładują WASM z `file://`).

Testy silnika: `cargo test -p salary-core`.
