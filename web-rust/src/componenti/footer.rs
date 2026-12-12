use leptos::prelude::*;

use crate::componenti::logo::Logo;
use crate::dati::{EMAIL, NOME};

/* Il piede della pagina, in inchiostro pieno: dopo la carta e il rosso è la
   terza superficie, e serve a dire "qui finisce". */
#[component]
pub fn Footer() -> impl IntoView {
    let anno = js_sys::Date::new_0().get_full_year();

    view! {
        <footer class="pie">
            <div class="pie-alto">
                <div class="pie-marchio">
                    <Logo />
                    /* La stessa frase che chiude le due righe diagonali
                       dell'apertura. */
                    <p class="pie-claim">"Le piccole attività meritano grandi progetti."</p>
                </div>

                <nav class="pie-nav" aria-label="Contatti">
                    <a class="pie-mail" href=format!("mailto:{EMAIL}")>
                        {EMAIL}
                    </a>
                </nav>
            </div>

            <div class="pie-basso">
                <ul class="pie-dati">
                    <li>{NOME}</li>
                    <li>"Italia"</li>
                </ul>

                <p class="pie-nota">
                    "© " {anno} " — " <a href="/privacy">"Privacy"</a>
                </p>
            </div>
        </footer>
    }
}
