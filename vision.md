# SalaryVisualizer

## Goal

Vibe code a web application that lets you calculate and visualize all the parts of salary, in the Polish Labour Law.
Inspiration: https://ladnepodatki.pl. This website has several limitation wrt its configuration, and does not allow quick and visual view of the salary changes.
By "visual", I mean a possibility to have sliders (gross salary, PPK percentages on both sides) and choosable options (number of PTO days — 20 or 26 depending on number of years worked), and the application immediately would reflect the changes in a bar, divided into parts (net salary — "na rękę", ZUS pension savings, PIT, other ZUS daniny, PPK, etc.).

### Visualisation

Various kinds of visualisation would be great, including pie charts, bar charts, etc. Feel free to add your own ideas.

### Language
All UI elements shall be in Polish. Addition of other languages is a stretch goal for the future.

### Supported modes
Umowa zlecenie, umowa o pracę, samozatrudnienie (B2B) — are all desired options to be eligible.
Also, comparing between them would be great.
In general, get inspired by the ladnepodatki site.

## Technology
I suggest a frontend-only application, one without any web requests performed, so that [the absolutely annoying browser build-in security measure whose name I forgot] won't destroy our lives.
Rust via WASM seems to be a good choice.

## Work plan
The project will likely be both iterative and incremental. Don't overengineer. Details can be improved later. Just focus on correct big design decisions.
