use leptos::prelude::*;

use crate::componenti::testo_riempimento::TestoRiempimento;
use crate::dati::{BASE_PATH, PRIMO_MESSAGGIO, WHATSAPP};
use crate::utility::documento;

/* Quanto dura il viaggio verso i contatti. Fisso e non proporzionale alla
   distanza: la sezione è lontana, e una durata proporzionale la renderebbe
   eterna. */
const DURATA: f64 = 1100.0;

/* I due modi per farsi sentire, sotto il marchio: "Contatti" porta al modulo
   per chi vuole spiegare con calma, WhatsApp apre una chat per chi ha una
   domanda sola e la vuole fare subito.

   Non spariscono allo scroll: volano nella barra insieme al logo, e da lì
   restano a disposizione per tutta la pagina. Stanno sempre in riga, e in
   apertura "contatti" è spostata sotto "whatsapp" con una traslazione:
   `flex-direction` non si può interpolare, e cambiandolo le voci
   saltavano da una forma all'altra di colpo. */
#[component]
pub fn SottoLogo() -> impl IntoView {
    let blocco = NodeRef::<leptos::html::Div>::new();
    let prima_voce = NodeRef::<leptos::html::A>::new();

    Effect::new(move |_| {
        let (Some(box_voce), Some(voce)) = (blocco.get(), prima_voce.get()) else {
            return;
        };
        /* Quanto è larga la parola "whatsapp" il CSS non può saperlo:
           gliela misura il codice, e la passa come variabile. */
        let misura = move || {
            let r = voce.get_bounding_client_rect();
            let stile = web_sys::HtmlElement::style(&box_voce);
            let _ = stile.set_property("--wa-w", &format!("{}px", r.width()));
            let _ = stile.set_property("--voce-h", &format!("{}px", r.height()));
        };
        misura();
        crate::utility::su_evento("resize", misura);
    });

    let vai_ai_contatti = move |ev: web_sys::MouseEvent| {
        ev.prevent_default();
        /* Fuori dalla pagina che ha la sezione, si lascia fare al browser:
           segue il collegamento e atterra sui contatti. */
        if documento().get_element_by_id("contatti").is_none() {
            let _ = crate::utility::finestra()
                .location()
                .set_href(&format!("{BASE_PATH}/#contatti"));
            return;
        }
        crate::utility::scorri_all_elemento("contatti", DURATA);
    };

    let whatsapp = (!WHATSAPP.is_empty()).then(|| {
        view! {
            <a
                class="sotto-voce sotto-voce--wa"
                node_ref=prima_voce
                href=format!(
                    "https://wa.me/{}?text={}",
                    WHATSAPP,
                    url_escape(PRIMO_MESSAGGIO),
                )
                target="_blank"
                rel="noopener noreferrer"
            >
                // Il marchio WhatsApp è disegnato qui: un'immagine esterna
                // sarebbe una richiesta in più per una figura di due colori.
                <svg class="sotto-wa" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                    <path d="M17.47 14.38c-.3-.15-1.76-.87-2.03-.97-.27-.1-.47-.15-.67.15-.2.3-.77.97-.94 1.17-.17.2-.35.22-.65.07-.3-.15-1.25-.46-2.39-1.47-.88-.79-1.48-1.76-1.65-2.06-.17-.3-.02-.46.13-.61.13-.13.3-.35.45-.52.15-.17.2-.3.3-.5.1-.2.05-.37-.02-.52-.07-.15-.67-1.61-.92-2.21-.24-.58-.49-.5-.67-.51h-.57c-.2 0-.52.07-.79.37-.27.3-1.04 1.02-1.04 2.48s1.06 2.88 1.21 3.08c.15.2 2.1 3.2 5.08 4.49.71.3 1.26.49 1.69.63.71.22 1.36.19 1.87.12.57-.09 1.76-.72 2-1.41.25-.7.25-1.29.17-1.41-.07-.13-.27-.2-.57-.35z"></path>
                    <path d="M12.04 2C6.58 2 2.13 6.45 2.13 11.91c0 1.75.46 3.45 1.32 4.95L2 22l5.25-1.38c1.45.79 3.08 1.21 4.79 1.21h.01c5.46 0 9.91-4.45 9.91-9.91 0-2.65-1.03-5.14-2.9-7.01A9.82 9.82 0 0 0 12.04 2zm0 18.13h-.01c-1.52 0-3.02-.41-4.32-1.18l-.31-.18-3.21.84.86-3.13-.2-.32a8.22 8.22 0 0 1-1.26-4.39c0-4.54 3.7-8.24 8.25-8.24 2.2 0 4.27.86 5.83 2.42a8.19 8.19 0 0 1 2.41 5.83c0 4.54-3.7 8.24-8.24 8.24z"></path>
                </svg>
                "WhatsApp"
            </a>
        }
    });

    let scivola = !WHATSAPP.is_empty();

    view! {
        <div class="sotto-logo" node_ref=blocco>
            {whatsapp}

            <a
                class=if scivola {
                    "sotto-voce testo-riempimento-hover sotto-voce--scivola"
                } else {
                    "sotto-voce testo-riempimento-hover"
                }
                href="#contatti"
                aria-label="Contatti"
                style="--testo-colore-base: var(--ink); --testo-colore-hover: var(--red);"
                on:click=vai_ai_contatti
            >
                <TestoRiempimento testo="Contatti".to_string() />
            </a>
        </div>
    }
}

/* I caratteri non ammessi in un indirizzo diventano la loro forma a
   percentuale, come fa `encodeURIComponent`. */
fn url_escape(testo: &str) -> String {
    let mut fuori = String::new();
    for byte in testo.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~'
            | b'*' | b'\'' | b'(' | b')' => fuori.push(byte as char),
            _ => fuori.push_str(&format!("%{byte:02X}")),
        }
    }
    fuori
}
