use leptos::prelude::*;
use wasm_bindgen::prelude::*;

use crate::componenti::hero_art::MassaVetro;
use crate::utility::meno_movimento;

/* Aprire dura un filo più che chiudere: entrando si guarda, uscendo si è già
   passati oltre. La curva è quella del resto del sito. */
const APRE: f64 = 340.0;
const CHIUDE: f64 = 260.0;
const CURVA: &str = "cubic-bezier(0.22, 1, 0.36, 1)";

#[derive(Clone)]
pub struct VoceFaq {
    pub domanda: String,
    pub risposta: String,
}

/* Le domande che ci fanno più spesso sul lavoro digitale. */
pub fn faq_digitali() -> Vec<VoceFaq> {
    vec![
        VoceFaq {
            domanda: "Quanto costa realizzare un sito web o un'app?".to_string(),
            risposta: "Un sito vetrina veloce e scritto su misura parte da 390€ una tantum (oppure 0€ di avvio se inserito nel nostro piano mensile). Una Web App interattiva parte da 950€, mentre un'app mobile completa per iOS e Android pubblicata sugli store parte da 1.800€. Prima di iniziare avete sempre un preventivo fisso, senza sorprese a metà lavoro.".to_string(),
        },
        VoceFaq {
            domanda: "Come funziona il piano mensile 'Zero Pensieri'?".to_string(),
            risposta: "Invece di pagare tutto il sito subito e poi restare da soli, con un canone da 149€/mese avete: creazione del sito inclusa, modifiche illimitate (cambi menù, listini, orari), gestione della scheda Google Maps e assistenza prioritaria sui vostri computer.".to_string(),
        },
        VoceFaq {
            domanda: "Che differenza c'è tra un sito normale, una Web App e un'App Mobile?".to_string(),
            risposta: "Il sito presenta la vostra attività e porta il cliente a contattarvi. Una Web App gira nel browser senza installazione e gestisce funzioni avanzate (es. prenotazioni o ordini). L'app mobile si scarica da App Store e Google Play e permette di inviare notifiche push direttamente sul telefono dei vostri clienti.".to_string(),
        },
        VoceFaq {
            domanda: "Perché scrivete il codice da zero invece di usare WordPress?".to_string(),
            risposta: "Perché i temi pronti sono pesanti, lenti sul telefono e richiedono decine di plugin che col tempo si bloccano o creano problemi di sicurezza. Un sito scritto a mano da noi si apre all'istante, piace di più a Google e dura anni senza invecchiare.".to_string(),
        },
        VoceFaq {
            domanda: "Quanto tempo serve per andare online?".to_string(),
            risposta: "Per un sito vetrina o una landing page bastano dai 7 ai 14 giorni. Veniamo direttamente noi nella vostra sede ad Asti per raccogliere le informazioni e scattare foto o video se vi mancano, così non dovete perdere ore di lavoro.".to_string(),
        },
    ]
}

/* Le domande frequenti. Il segno si apre, la riga si allunga e il testo sale
   da sotto: il corpo è quello che si anima, perché `details` da solo non ha
   un elemento su cui misurare l'altezza. */
#[component]
pub fn Domande(
    #[prop(into, default = "Quello che ci chiedono".to_string())] titolo: String,
    #[prop(optional)] domande: Option<Vec<VoceFaq>>,
) -> impl IntoView {
    let domande = domande.unwrap_or_else(faq_digitali);

    let scatta = move |ev: web_sys::MouseEvent| {
        let Some(bersaglio) = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        else {
            return;
        };
        let Ok(Some(riga)) = bersaglio.closest("details") else {
            return;
        };
        let Ok(Some(corpo)) = riga.query_selector(".faq-corpo") else {
            return;
        };

        /* Chi ha chiesto meno movimento apre e chiude e basta: qui
           l'animazione è proprio ciò che dà fastidio. */
        if meno_movimento() {
            return;
        }
        ev.prevent_default();

        let aperta = js_sys::Reflect::get(&riga, &JsValue::from_str("open"))
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        if aperta {
            let altezza = corpo.scroll_height() as f64;
            if let Some(animazione) = anima(&corpo, 0.0, altezza, CHIUDE, true) {
                /* La riga si chiude solo a fine corsa, o il corpo sparirebbe
                   prima di potersi ritirare. */
                imposta_fine(&animazione, &riga, &corpo);
            } else {
                let _ = js_sys::Reflect::set(&riga, &JsValue::from_str("open"), &JsValue::FALSE);
            }
        } else {
            let _ = js_sys::Reflect::set(&riga, &JsValue::from_str("open"), &JsValue::TRUE);
            let altezza = corpo.scroll_height() as f64;
            anima(&corpo, altezza, 0.0, APRE, false);
        }
    };

    view! {
        <section class="faq relative overflow-hidden" aria-labelledby="faq-t" data-aggancio>
            <div class="faq-blend">
                <MassaVetro bianca=true />

                <div class="faq-contenuto">
                    <h2 id="faq-t" class="faq-titolo">
                        {titolo}
                        <span class="faq-dot" aria-hidden="true"></span>
                    </h2>

                    <div class="faq-elenco">
                        {domande
                            .iter()
                            .map(|voce| {
                                view! {
                                    <details class="faq-voce">
                                        <summary on:click=scatta.clone()>
                                            <span>{voce.domanda.clone()}</span>
                                            <span class="faq-segno" aria-hidden="true"></span>
                                        </summary>
                                        <div class="faq-corpo">
                                            <p>{voce.risposta.clone()}</p>
                                        </div>
                                    </details>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            </div>
        </section>
    }
}

/* L'altezza finale è quella che il corpo avrà, ma durante la corsa la si
   anima da zero: `verso_alto` dice in che senso si muove. */
fn anima(
    corpo: &web_sys::Element,
    da: f64,
    a: f64,
    durata: f64,
    riempi: bool,
) -> Option<JsValue> {
    let chiave = |altezza: f64, opacity: f64| {
        let fotogramma = js_sys::Object::new();
        let _ = js_sys::Reflect::set(
            &fotogramma,
            &JsValue::from_str("height"),
            &JsValue::from_str(&format!("{altezza}px")),
        );
        let _ = js_sys::Reflect::set(
            &fotogramma,
            &JsValue::from_str("opacity"),
            &JsValue::from_f64(opacity),
        );
        fotogramma
    };

    let fotogrammi = js_sys::Array::new();
    fotogrammi.push(&chiave(da, if da > 0.0 { 1.0 } else { 0.0 }));
    fotogrammi.push(&chiave(a, if a > 0.0 { 1.0 } else { 0.0 }));

    let opzioni = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opzioni, &JsValue::from_str("duration"), &JsValue::from_f64(durata));
    let _ = js_sys::Reflect::set(&opzioni, &JsValue::from_str("easing"), &JsValue::from_str(CURVA));
    let _ = js_sys::Reflect::set(
        &opzioni,
        &JsValue::from_str("fill"),
        &JsValue::from_str(if riempi { "forwards" } else { "none" }),
    );

    let nodo: JsValue = corpo.clone().unchecked_into();
    let funzione = js_sys::Reflect::get(&nodo, &JsValue::from_str("animate")).ok()?;
    let funzione: js_sys::Function = funzione.dyn_into().ok()?;
    funzione.call2(&nodo, &fotogrammi, &opzioni).ok()
}

/* A fine chiusura la riga si chiude davvero e l'animazione si annulla, se no
   resterebbe appesa a un'altezza che non esiste più. */
fn imposta_fine(animazione: &JsValue, riga: &web_sys::Element, corpo: &web_sys::Element) {
    let riga = riga.clone();
    let corpo = corpo.clone();
    let chiusura = Closure::<dyn FnMut()>::new(move || {
        let _ = js_sys::Reflect::set(&riga, &JsValue::from_str("open"), &JsValue::FALSE);
        let nodo: JsValue = corpo.clone().unchecked_into();
        if let Ok(funzione) = js_sys::Reflect::get(&nodo, &JsValue::from_str("getAnimations"))
            .and_then(|f| f.dyn_into::<js_sys::Function>())
        {
            if let Ok(elenco) = funzione.call0(&nodo) {
                let elenco: js_sys::Array = elenco.unchecked_into();
                for animazione in elenco.iter() {
                    if let Ok(annulla) =
                        js_sys::Reflect::get(&animazione, &JsValue::from_str("cancel"))
                            .and_then(|f| f.dyn_into::<js_sys::Function>())
                    {
                        let _ = annulla.call0(&animazione);
                    }
                }
            }
        }
    });
    let _ = js_sys::Reflect::set(
        animazione,
        &JsValue::from_str("onfinish"),
        chiusura.as_ref().unchecked_ref(),
    );
    chiusura.forget();
}
