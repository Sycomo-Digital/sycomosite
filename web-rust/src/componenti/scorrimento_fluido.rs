use leptos::prelude::*;
use wasm_bindgen::prelude::*;

use crate::utility::{anima, documento, finestra, meno_movimento, posizione, scorri_a, su_evento, su_rotella};

/* Quanta parte della distanza si copre a ogni fotogramma. Più è basso, più
   lungo è il rallentamento: 0.075 fa durare la frenata circa mezzo secondo,
   abbastanza da vederla senza che la pagina sembri inseguire il gesto in
   ritardo. */
const AVVICINAMENTO: f64 = 0.075;

/* Scorrimento con inerzia. La rotella manda scatti secchi: qui gli scatti
   si raccolgono in una posizione di arrivo, e a ogni fotogramma la pagina
   ci si avvicina di una frazione — parte subito, accelera e rallenta
   arrivando, come un oggetto pesante che si ferma per attrito.

   La pagina viene mossa davvero (scrollTo), non traslata: così le
   animazioni agganciate allo scorrimento continuano a funzionare.

   Restano fuori il dito, che ha già la sua inerzia, e chi ha chiesto meno
   movimento. */
#[component]
pub fn ScorrimentoFluido() -> impl IntoView {
    Effect::new(|_| {
        let tocco = finestra()
            .match_media("(pointer: coarse)")
            .ok()
            .flatten()
            .map(|m| m.matches())
            .unwrap_or(false);
        let inerzia = !meno_movimento() && !tocco;

        /* La posizione si tiene qui, con i decimali, e non si rilegge da
           scrollY: il browser la arrotonda al pixel, e sul finale il
           movimento si pianterebbe a qualche decina di pixel dalla meta. */
        let arrivo = std::rc::Rc::new(std::cell::Cell::new(posizione()));
        let corrente = std::rc::Rc::new(std::cell::Cell::new(posizione()));
        let massimo = std::rc::Rc::new(std::cell::Cell::new(0.0f64));
        let in_corsa = std::rc::Rc::new(std::cell::Cell::new(false));
        let nostro = std::rc::Rc::new(std::cell::Cell::new(false));

        let avvia: std::rc::Rc<dyn Fn()> = {
            let (arrivo, corrente, in_corsa, nostro) =
                (arrivo.clone(), corrente.clone(), in_corsa.clone(), nostro.clone());
            std::rc::Rc::new(move || {
                if in_corsa.replace(true) {
                    return;
                }
                /* Le celle si clonano a ogni giro: `anima` vuole la sua
                   copia, mentre il ciclo continua a leggere le stesse. */
                let (arrivo, corrente, in_corsa, nostro) = (
                    arrivo.clone(),
                    corrente.clone(),
                    in_corsa.clone(),
                    nostro.clone(),
                );
                anima(move || {
                    corrente.set(corrente.get() + (arrivo.get() - corrente.get()) * AVVICINAMENTO);
                    /* Sotto il mezzo pixel si chiude: continuare terrebbe
                       vivo un ciclo per un movimento che nessuno vede. */
                    let finita = (arrivo.get() - corrente.get()).abs() < 0.5;
                    if finita {
                        corrente.set(arrivo.get());
                    }
                    nostro.set(true);
                    scorri_a(corrente.get());
                    nostro.set(false);
                    if finita {
                        in_corsa.set(false);
                    }
                    !finita
                });
            })
        };

        /* Se la pagina si muove per altre vie — barra di scorrimento,
           frecce, Home/Fine — la posizione di arrivo va riallineata, o al
           gesto successivo tornerebbe indietro di scatto. */
        let riallinea = {
            let (arrivo, corrente, massimo, in_corsa, nostro) = (
                arrivo.clone(),
                corrente.clone(),
                massimo.clone(),
                in_corsa.clone(),
                nostro.clone(),
            );
            move || {
                if posizione() > massimo.get() + 1.0 {
                    arrivo.set(massimo.get());
                    corrente.set(massimo.get());
                    scorri_a(massimo.get());
                    return;
                }
                if !nostro.get() && !in_corsa.get() {
                    arrivo.set(posizione());
                    corrente.set(posizione());
                }
            }
        };

        let aggiorna_limite = {
            let (arrivo, corrente, massimo) =
                (arrivo.clone(), corrente.clone(), massimo.clone());
            let riallinea = riallinea.clone();
            move || {
                let altezza = finestra()
                    .inner_height()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                let fondo = crate::utility::radice().scroll_height() as f64;
                let limite = (fondo - altezza).max(0.0);
                massimo.set(limite);
                arrivo.set(arrivo.get().min(limite));
                corrente.set(corrente.get().min(limite));
                riallinea();
            }
        };

        if inerzia {
            let (arrivo, massimo) = (arrivo.clone(), massimo.clone());
            let avvia_rotella = avvia.clone();
            su_rotella(move |ev: web_sys::WheelEvent| {
                // chi tiene premuto ctrl sta ingrandendo, non scorrendo
                if ev.ctrl_key() {
                    return;
                }
                // dentro un riquadro che scorre per conto suo non si interferisce
                let dentro = ev
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                    .and_then(|e| e.closest("[data-scorre-da-solo]").ok().flatten())
                    .is_some();
                if dentro {
                    return;
                }
                ev.prevent_default();
                arrivo.set((arrivo.get() + ev.delta_y()).clamp(0.0, massimo.get()));
                avvia_rotella();
            });
        }

        su_evento("scroll", riallinea);
        su_evento("resize", aggiorna_limite.clone());

        /* Il limite cambia con l'impaginazione (anche aprendo una domanda),
           non con la rotella: nessuna lettura di layout a ogni scatto. */
        if let Ok(osservatore) = web_sys::ResizeObserver::new(
            Closure::<dyn FnMut()>::new(aggiorna_limite.clone())
                .into_js_value()
                .unchecked_ref(),
        ) {
            osservatore.observe(&crate::utility::radice());
            if let Ok(Some(corpo)) = documento().query_selector("body") {
                osservatore.observe(&corpo);
            }
            /* L'osservatore vive quanto la pagina. */
            std::mem::forget(osservatore);
        }
        aggiorna_limite();
    });

    ()
}
