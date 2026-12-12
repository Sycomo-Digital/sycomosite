use leptos::prelude::*;

/* Le lettere di una parola, ognuna con il suo ritardo: al passaggio del
   mouse si riempiono in fila e si svuotano al contrario.

   Il contenitore non è un dettaglio: il collegamento che le ospita è un
   `inline-flex` con uno spazio fra i figli, quindi senza questo span ogni
   lettera sarebbe un figlio a sé e la parola si sfilaccerebbe. */
#[component]
pub fn TestoRiempimento(#[prop(into)] testo: String) -> impl IntoView {
    let lettere: Vec<char> = testo.chars().collect();
    let totale = lettere.len();

    view! {
        <span class="testo-riempimento" aria-hidden="true">
            {lettere
                .into_iter()
                .enumerate()
                .map(|(indice, carattere)| {
                    let stile = format!(
                        "--ritardo-lettera: {}ms; --ritardo-ritorno: {}ms;",
                        indice * 12,
                        (totale - indice - 1) * 12,
                    );
                    view! {
                        <span class="testo-riempimento__lettera" style=stile>
                            {carattere.to_string()}
                        </span>
                    }
                })
                .collect_view()}
        </span>
    }
}
