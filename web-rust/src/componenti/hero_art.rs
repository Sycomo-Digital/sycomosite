use leptos::prelude::*;
use wasm_bindgen::prelude::*;

/* La massa di vetro rossa: cinque lastre che scorrono lentamente dietro la
   prima schermata. Le sezioni rosse hanno le loro copie bianche isolate,
   così ogni gruppo viene ritagliato nel proprio contesto senza doppioni. */
struct Lastra {
    id: &'static str,
    vetro: bool,
}

const LASTRE: [Lastra; 5] = [
    Lastra { id: "ml-fondo", vetro: false },
    Lastra { id: "ml-ancora", vetro: false },
    Lastra { id: "ml-quadro", vetro: true },
    Lastra { id: "ml-tondo", vetro: true },
    Lastra { id: "ml-scheggia", vetro: true },
];

/* La massa da sola, con il suo ritaglio. Le sezioni rosse la usano bianca,
   isolata nel proprio contesto: così il titolo in `difference` fonde con le
   lastre e non con lo sfondo rosso. */
#[component]
pub fn MassaVetro(#[prop(optional)] bianca: bool) -> impl IntoView {
    let classe = if bianca {
        "hero-art"
    } else {
        "hero-art hero-art--red"
    };

    let figura = view! {
        <div class=classe aria-hidden="true">
            <div class="massa">
                {LASTRE
                    .iter()
                    .map(|lastra| {
                        let classe = format!(
                            "ml {}{}{}",
                            lastra.id,
                            if lastra.vetro { " ml-vetro" } else { "" },
                            if bianca { " sml" } else { "" },
                        );
                        view! { <span class=classe></span> }
                    })
                    .collect_view()}
            </div>
        </div>
    };

    if bianca {
        view! { <div class="taglio-sezione">{figura}</div> }.into_any()
    } else {
        figura.into_any()
    }
}

#[component]
pub fn HeroArt() -> impl IntoView {
    Effect::new(|_| {
        /* La massa si misura sullo spazio libero sotto la frase: quando il
           testo occupa più altezza, la figura si riduce per fermarsi
           esattamente al suo bordo inferiore. */
        let aggiorna = || {
            let Some(frase) = crate::utility::documento()
                .query_selector(".uso-testo")
                .ok()
                .flatten()
                .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
            else {
                return;
            };
            let Some(sezione) = frase
                .closest(".uso")
                .ok()
                .flatten()
                .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
            else {
                return;
            };

            let mut fondo = 0.0;
            let mut corrente: Option<web_sys::HtmlElement> = Some(frase.clone());
            let mut arrivato = false;
            while let Some(nodo) = corrente.clone() {
                if nodo == sezione {
                    arrivato = true;
                    break;
                }
                fondo += nodo.offset_top() as f64;
                corrente = nodo.offset_parent().and_then(|p| p.dyn_into().ok());
            }
            if !arrivato {
                fondo = frase.get_bounding_client_rect().bottom()
                    - sezione.get_bounding_client_rect().top();
            } else {
                fondo += frase.offset_height() as f64;
            }

            let libero = (sezione.client_height() as f64 - fondo).max(0.0);
            let altezza = libero * 1.2;
            let larghezza = altezza / 0.82; // proporzione 100 / 82
            let oltre = altezza - libero;
            let stile = web_sys::HtmlElement::style(&crate::utility::radice());
            let _ = stile.set_property("--massa-w", &format!("{larghezza}px"));
            let _ = stile.set_property("--massa-bottom", &format!("{}px", -oltre));
        };

        aggiorna();
        crate::utility::su_evento("resize", aggiorna);
        if let Ok(Some(massa)) = crate::utility::documento().query_selector(".uso-testo") {
            if let Ok(osservatore) = web_sys::ResizeObserver::new(
                Closure::<dyn FnMut()>::new(aggiorna).into_js_value().unchecked_ref(),
            ) {
                osservatore.observe(&massa);
                /* L'osservatore vive quanto la pagina. */
                std::mem::forget(osservatore);
            }
        }
    });

    view! { <MassaVetro /> }
}
