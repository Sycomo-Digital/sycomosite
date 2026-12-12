use leptos::prelude::*;
use wasm_bindgen::prelude::*;

use crate::utility::documento;

/* Le lastre di vetro si muovono sempre, anche fuori schermo, e il telefono
   scalda per niente. Qui ogni gruppo viene fermato quando la sua scena esce
   dal campo visivo, e rimesso in moto allo stesso fotogramma delle altre
   quando rientra: così le copie non si sfasano fra loro. */
#[component]
pub fn PausaMassa() -> impl IntoView {
    Effect::new(|_| {
        let Ok(nodi) = documento().query_selector_all(".massa") else {
            return;
        };
        let gruppi: Vec<web_sys::HtmlElement> = (0..nodi.length())
            .filter_map(|i| nodi.get(i))
            .filter_map(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
            .collect();
        if gruppi.is_empty() {
            return;
        }

        let hero = documento().query_selector(".uso").ok().flatten();
        let mut scene: Vec<(web_sys::Element, web_sys::HtmlElement)> = Vec::new();
        for gruppo in &gruppi {
            let scena = gruppo
                .closest(".rosso, .faq")
                .ok()
                .flatten()
                .or_else(|| hero.clone());
            if let Some(scena) = scena {
                scene.push((scena, gruppo.clone()));
            }
            let _ = gruppo.class_list().add_1("massa--ferma");
        }

        /* Il moto non sta nelle singole lastre: ogni scena ha la stessa
           animazione sul proprio contenitore, e le lastre leggono solo le
           variabili comuni. La sincronizzazione guarda quell'elemento, che
           sta SOPRA il gruppo. */
        let motore = |gruppo: &web_sys::HtmlElement| {
            gruppo
                .closest(".hero-art--red, .rosso-blend--servizi, .faq-blend")
                .ok()
                .flatten()
        };

        let gruppi_riferimento = gruppi.clone();
        let scene_per_callback = scene.clone();
        let callback = Closure::<dyn FnMut(js_sys::Array, web_sys::IntersectionObserver)>::new(
            move |voci: js_sys::Array, _osservatore: web_sys::IntersectionObserver| {
                let riferimento = gruppi_riferimento
                    .iter()
                    .find(|g| !g.class_list().contains("massa--ferma"))
                    .or_else(|| gruppi_riferimento.first());
                let inizio = riferimento
                    .and_then(|g| motore(g))
                    .and_then(|m| istante_animazione(&m));

                for voce in voci.iter() {
                    let Ok(voce) = voce.dyn_into::<web_sys::IntersectionObserverEntry>() else {
                        continue;
                    };
                    let target = voce.target();
                    let Some((_, gruppo)) = scene_per_callback
                        .iter()
                        .find(|(scena, _)| scena.is_same_node(Some(&target)))
                    else {
                        continue;
                    };
                    let visibile = voce.is_intersecting();
                    let _ = gruppo.class_list().toggle_with_force("massa--ferma", !visibile);
                    if visibile {
                        if let (Some(motore), Some(inizio)) =
                            (motore(gruppo), inizio)
                        {
                            allinea_animazioni(&motore, inizio);
                        }
                    }
                }
            },
        );

        /* Duecento pixel di margine: la scena riparte un attimo prima di
           entrare davvero, così non si vede il primo fotogramma fermo. */
        let opzioni = web_sys::IntersectionObserverInit::new();
        opzioni.set_root_margin("200px 0px");
        if let Ok(osservatore) =
            web_sys::IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &opzioni)
        {
            for (scena, _) in &scene {
                osservatore.observe(scena);
            }
            /* L'osservatore vive quanto la pagina: se lo si lasciasse
               cadere, smetterebbe di osservare. */
            std::mem::forget(osservatore);
        }
        callback.forget();
    });

    ()
}

/* L'istante in cui l'animazione della scena è partita, in millisecondi
   dall'apertura della pagina. */
fn istante_animazione(scena: &web_sys::Element) -> Option<f64> {
    let animazioni = animazioni_di(scena);
    let moto = animazioni.first()?.clone();
    let valore = js_sys::Reflect::get(&moto, &JsValue::from_str("startTime")).ok()?;
    if let Some(istante) = valore.as_f64() {
        return Some(istante);
    }
    let corrente = js_sys::Reflect::get(&moto, &JsValue::from_str("currentTime"))
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    Some(crate::utility::ora() - corrente)
}

/* Rimette tutte le animazioni della scena sullo stesso istante: senza,
   ogni copia rientrerebbe da dove si era fermata e le lastre si
   sfaserebbero. */
fn allinea_animazioni(scena: &web_sys::Element, inizio: f64) {
    for animazione in animazioni_di(scena) {
        let stato = js_sys::Reflect::get(&animazione, &JsValue::from_str("playState"))
            .ok()
            .and_then(|v| v.as_string())
            .unwrap_or_default();
        if stato == "running" {
            let _ = js_sys::Reflect::set(
                &animazione,
                &JsValue::from_str("startTime"),
                &JsValue::from_f64(inizio),
            );
        }
    }
}

fn animazioni_di(scena: &web_sys::Element) -> Vec<JsValue> {
    let nodo: JsValue = scena.clone().unchecked_into();
    let Ok(funzione) = js_sys::Reflect::get(&nodo, &JsValue::from_str("getAnimations"))
        .and_then(|f| f.dyn_into::<js_sys::Function>())
    else {
        return Vec::new();
    };
    let Ok(elenco) = funzione.call0(&nodo) else {
        return Vec::new();
    };
    let elenco: js_sys::Array = elenco.unchecked_into();
    elenco.iter().collect()
}
