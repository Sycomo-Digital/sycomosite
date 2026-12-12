mod app;
mod componenti;
mod dati;
mod utility;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
