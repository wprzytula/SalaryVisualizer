mod app;
mod export;
mod components;
mod i18n;
mod state;
mod theme;
mod url;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
