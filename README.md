# SalaryVisualizer

Kalkulator i wizualizacja składników wynagrodzenia wg polskiego prawa (2026 i 2027):
umowa o pracę, umowa zlecenie, B2B (skala / liniowy / ryczałt) oraz porównanie form
przy tym samym koszcie pracodawcy. Aplikacja działa w całości w przeglądarce
(Rust + Leptos → WASM) — nie wysyła żadnych zapytań sieciowych.

Aplikacja: https://wprzytula.github.io/SalaryVisualizer/

Inspiracja: [ladnepodatki.pl](https://ladnepodatki.pl) — tu z większą liczbą opcji
i natychmiastową, wizualną prezentacją zmian.

## Funkcje

- Suwaki i przełączniki z natychmiastowym przeliczaniem: brutto/przychód, koszty autorskie 50%
  (udział pracy twórczej, limit 120 000 zł wspólny z ulgą dla młodych), PPK obu stron, PIT-2,
  KUP dla dojeżdżających, ulga dla młodych, student na zleceniu, etap ZUS i forma opodatkowania B2B.
- Benefity od pracodawcy (wartość i dopłata pracownika) — oskładkowane i opodatkowane, ale niewypłacane.
- IKZE z limitem 1,2× lub 1,8× (działalność gospodarcza) prognozowanego przeciętnego wynagrodzenia;
  odliczenie od dochodu, a na ryczałcie od przychodu.
- Stawka miesięczna lub godzinowa (stawka × liczba godzin) na zleceniu i B2B.
- Wykresy: diagram przepływu pieniędzy (koszt → brutto → Urząd Skarbowy, NFZ, ZUS, GPW, na rękę),
  pasek składników, wykres pierścieniowy, kolumny miesiąc po miesiącu (próg 32%, limit 30-krotności,
  wyczerpanie limitu kosztów autorskich), krzywa netto vs brutto z krańcową „stopą zatrzymania”
  i efektywną stopą danin; widok szczegółowy lub zgrupowany, przeciętny miesiąc lub cały rok;
  dymki z kwotami po najechaniu.
- Grupy: na rękę, benefity, emerytura — I filar (składka emerytalna), emerytura — III filar
  (PPK, IKZE) i daniny (PIT, zdrowotna i składki ZUS, które nie budują kapitału emerytalnego).
- Porównanie form zatrudnienia przy tym samym koszcie za dzień pracy albo przy tym samym rocznym
  netto (ile musi kosztować każda forma); uwzględnia płatny urlop na UoP (20/26 dni) i niepłatne
  dni wolne na zleceniu/B2B; koszt za dzień i za godzinę.
- Dwa scenariusze obok siebie (np. obecna umowa i oferta B2B) z tabelą różnic.
- Prognoza emerytalna: kapitał w I filarze (ZUS) i III filarze (PPK, IKZE) po N latach, w dzisiejszych
  pieniądzach, oraz ile każdy złoty z pensji daje na koncie PPK/IKZE.
- Eksport wykresów do SVG i tabel do CSV; wersja do druku; motyw jasny, ciemny i OLED (czysta czerń).
- Stan zapisany w adresie (`#…`) — scenariusz można udostępnić linkiem.

## Uruchomienie

```sh
rustup target add wasm32-unknown-unknown   # jednorazowo
cargo install trunk                        # jednorazowo
cd crates/web && trunk serve --open        # http://127.0.0.1:8080
```

Build produkcyjny: `cd crates/web && trunk build --release` → `crates/web/dist/`
(serwuj przez HTTP, np. `python -m http.server -d dist` — przeglądarki nie ładują WASM z `file://`).

Testy silnika: `cargo test -p salary-core`.

## Struktura

- `crates/salary-core` — czysty silnik obliczeń (kwoty w groszach, parametry roczne jako dane
  w `src/params/` ze źródłami, testy referencyjne w `tests/`).
- `crates/web` — interfejs Leptos (CSR); teksty w `src/i18n/pl.rs`, wykresy SVG w `src/components/charts/`.

## Uproszczenia

- Stałe wynagrodzenie w każdym miesiącu; PPK pracodawcy jako przychód w tym samym miesiącu.
- Zlecenie: zaliczki liczone progresywnie (w praktyce płatnik pobiera 12%, a różnicę rozlicza się w PIT rocznym).
- B2B: zdrowotna od dochodu bieżącego miesiąca, próg ryczałtowej zdrowotnej od rocznego przychodu
  pomniejszonego o składki społeczne, parametry roku składkowego (luty–styczeń) dla całego roku.
- Benefity: zawsze objęte ZUS (bez zwolnień, np. z ZFŚS).
- IKZE: ulga rozłożona na miesiące wpłat (w praktyce zwrot w zeznaniu rocznym); wpłata najwyżej
  do kwoty dostępnej gotówki.
- Po wyczerpaniu limitu kosztów autorskich stosowane są zwykłe KUP (przeważająca praktyka, kwestia sporna).
- 2027: podstawy ryczałtowej składki zdrowotnej to prognoza (GUS opublikuje dane za Q4 2026 w styczniu 2027).
- Nieuwzględnione: Mały ZUS Plus, IP Box, danina solidarnościowa, wspólne rozliczenie, premie.
