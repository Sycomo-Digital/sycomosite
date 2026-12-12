use std::cell::Cell;
use std::rc::Rc;

use leptos::prelude::*;

use crate::utility::{dopo, documento, larghezza_finestra, meno_movimento, posizione, su_evento};

/* Coordinato con il sipario (.intro dura 1100ms): il titolo parte solo dopo
   che il liquido ha finito di scendere. */
const DELAY_INGRESSO_MS: i32 = 1180;

/* Un vero scorrimento dell'utente sblocca l'apertura prima del tempo. */
const APRE_SCROLL: f64 = 10.0;

/* Regia dell'ingresso: porta il logo nella testata (--p da 0 a 1), accende
   la barra di carta e svela il testo introduttivo. Una volta aperto, il
   logo resta ancorato alla testata e il rimbalzo elastico del telefono non
   lo rimanda più indietro. */
#[component]
pub fn ScrollDirector() -> impl IntoView {
    Effect::new(|_| {
        let radice = crate::utility::radice();
        let stile = web_sys::HtmlElement::style(&radice);

        /* Il logo si rimpicciolisce con `scale`: di quanto dipende dalla
           misura base del clamp, quindi la quota si calcola qui, una volta
           per larghezza di finestra. */
        let aggiorna_rimpicciolimento = {
            let stile = stile.clone();
            move || {
                let base = (larghezza_finestra() * 0.19).clamp(84.0, 300.0);
                let _ = stile.set_property(
                    "--logo-rimpicciolisci",
                    &format!("{:.5}", 1.0 - 30.0 / base),
                );
            }
        };
        aggiorna_rimpicciolimento();
        su_evento("resize", aggiorna_rimpicciolimento);

        if radice.class_list().contains("figs-on")
            || stile.get_property_value("--p").unwrap_or_default() == "1"
        {
            let _ = stile.set_property("--p", "1");
            let _ = radice.class_list().add_1("figs-on");
            return;
        }

        let aperto = Rc::new(Cell::new(false));
        let apri: Rc<dyn Fn(bool)> = {
            let aperto = aperto.clone();
            Rc::new(move |immediato: bool| {
                if aperto.replace(true) {
                    return;
                }
                let elemento = crate::utility::radice();
                let stile = web_sys::HtmlElement::style(&elemento);
                if immediato || meno_movimento() {
                    let _ = stile.set_property("transition", "none");
                    let _ = stile.set_property("--p", "1");
                    let _ = elemento.class_list().add_1("figs-on");
                    /* Forza un fotogramma con il passaggio spento: senza,
                       il browser fonderebbe le due scritture in una sola e
                       l'apertura resterebbe animata. */
                    let _ = elemento.offset_height();
                    let _ = stile.remove_property("transition");
                } else {
                    let _ = stile.set_property("--p", "1");
                    let _ = elemento.class_list().add_1("figs-on");
                }
            })
        };

        let avvia = {
            let apri = apri.clone();
            move || {
                if meno_movimento() || posizione() > APRE_SCROLL {
                    apri(true);
                    return;
                }

                let apri_evento = apri.clone();
                su_evento("sycomo:intro-done", move || apri_evento(false));

                let apri_dopo = apri.clone();
                dopo(DELAY_INGRESSO_MS, move || apri_dopo(false));

                let apri_scroll = apri.clone();
                su_evento("scroll", move || {
                    if posizione() > APRE_SCROLL {
                        apri_scroll(false);
                    }
                });
            }
        };

        /* Le animazioni partono quando immagini e caratteri sono pronti:
           così tutte le copie delle lastre cominciano dallo stesso
           fotogramma. */
        if documento().ready_state() == "complete" {
            avvia();
        } else {
            su_evento("load", avvia);
        }
    });

    ()
}
