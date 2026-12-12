use leptos::prelude::*;

/* Logo Sycomo Digital: "sycomo" in Geist, il quadratino rosso del marchio,
   la riga sotto in Manrope. Tutte le misure interne sono in `em`, quindi il
   blocco si scala con il solo font-size del contenitore. */
#[component]
pub fn Logo(
    #[prop(optional, into)] class: String,
    #[prop(into, default = "Digital".to_string())] sub: String,
) -> impl IntoView {
    let etichetta = format!("Sycomo {sub}");
    view! {
        <span
            class=format!("logo-lockup {class}")
            role="img"
            aria-label=etichetta
        >
            <span class="logo-word" aria-hidden="true">
                "sycomo"
                <span class="logo-dot"></span>
            </span>
            <span class="logo-sub" aria-hidden="true">{sub}</span>
        </span>
    }
}
