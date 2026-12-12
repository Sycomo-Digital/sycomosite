/* Piccoli aiuti per parlare con il browser. Le chiusure agganciate agli
   eventi vivono quanto la pagina, quindi non serve tenerne traccia per
   toglierle: il sito ha un solo documento e non cambia mai pagina. */

use std::cell::{Cell, RefCell};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::window;

pub fn finestra() -> web_sys::Window {
    window().expect("nessuna finestra: non siamo in un browser")
}

pub fn documento() -> web_sys::Document {
    finestra().document().expect("nessun documento")
}

pub fn radice() -> web_sys::HtmlElement {
    documento()
        .document_element()
        .expect("nessun elemento radice")
        .unchecked_into()
}

pub fn su_evento<F>(nome: &str, f: F)
where
    F: Fn() + 'static,
{
    let cb = Closure::<dyn FnMut()>::new(f);
    finestra()
        .add_event_listener_with_callback(nome, cb.as_ref().unchecked_ref())
        .ok();
    cb.forget();
}

/* La rotella va ascoltata per forza non-passiva: il gesto manuale deve poter
   fermare lo scatto secco del browser e sostituirlo con l'inerzia. */
pub fn su_rotella<F>(f: F)
where
    F: Fn(web_sys::WheelEvent) + 'static,
{
    let cb = Closure::<dyn FnMut(web_sys::WheelEvent)>::new(f);
    let opzioni = web_sys::AddEventListenerOptions::new();
    opzioni.set_passive(false);
    finestra()
        .add_event_listener_with_callback_and_add_event_listener_options(
            "wheel",
            cb.as_ref().unchecked_ref(),
            &opzioni,
        )
        .ok();
    cb.forget();
}

pub fn dopo<F>(millisecondi: i32, f: F)
where
    F: Fn() + 'static,
{
    let cb = Closure::<dyn FnMut()>::new(f);
    finestra()
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            millisecondi,
        )
        .ok();
    cb.forget();
}

pub fn emetti(nome: &str) {
    if let Ok(evento) = web_sys::CustomEvent::new(nome) {
        let _ = finestra().dispatch_event(&evento);
    }
}

pub fn meno_movimento() -> bool {
    finestra()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false)
}

pub fn ora() -> f64 {
    finestra()
        .performance()
        .map(|p| p.now())
        .unwrap_or(0.0)
}

pub fn scorri_a(y: f64) {
    finestra().scroll_to_with_x_and_y(0.0, y);
}

pub fn posizione() -> f64 {
    finestra().scroll_y().unwrap_or(0.0)
}

pub fn larghezza_finestra() -> f64 {
    finestra().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0)
}

/* Un solo ciclo di disegno per tutto il sito: le animazioni si iscrivono
   qui e vengono richiamate a ogni fotogramma finché restituiscono `true`.
   Un solo `Closure` riprogrammato, invece di uno per animazione: con
   cinque o sei animazioni in corso il browser faceva fatica a tenere il
   passo proprio per il numero di chiusure vive. */
thread_local! {
    static ANIMAZIONI: RefCell<Vec<Box<dyn FnMut() -> bool>>> = const { RefCell::new(Vec::new()) };
    static IN_CORSA: Cell<bool> = const { Cell::new(false) };
    static CHIUSURA: RefCell<Option<Closure<dyn FnMut(f64)>>> = const { RefCell::new(None) };
}

/* Chiama `f` a ogni fotogramma finché `f` restituisce true. */
pub fn anima<F>(f: F)
where
    F: FnMut() -> bool + 'static,
{
    ANIMAZIONI.with(|a| a.borrow_mut().push(Box::new(f)));
    avvia_ciclo();
}

fn avvia_ciclo() {
    if IN_CORSA.with(|c| c.replace(true)) {
        return;
    }
    CHIUSURA.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            *slot = Some(Closure::new(|_tempo: f64| passo()));
        }
        let chiusura = slot.as_ref().unwrap();
        finestra()
            .request_animation_frame(chiusura.as_ref().unchecked_ref())
            .ok();
    });
}

fn passo() {
    /* Le animazioni si tolgono dalla coda mentre girano: `f` può iscriverne
       altre (o sé stessa), e modificare la lista mentre la si percorre
       farebbe saltare il ciclo. */
    let vive: Vec<Box<dyn FnMut() -> bool>> =
        ANIMAZIONI.with(|a| a.borrow_mut().drain(..).collect());
    let superstiti: Vec<Box<dyn FnMut() -> bool>> = vive
        .into_iter()
        .filter_map(|mut f| if f() { Some(f) } else { None })
        .collect();
    let resta = !superstiti.is_empty();
    ANIMAZIONI.with(|a| a.borrow_mut().extend(superstiti));

    if !resta {
        IN_CORSA.with(|c| c.set(false));
        return;
    }
    CHIUSURA.with(|slot| {
        if let Some(chiusura) = slot.borrow().as_ref() {
            finestra()
                .request_animation_frame(chiusura.as_ref().unchecked_ref())
                .ok();
        }
    });
}

/* Scorrimento morbido fino a un elemento: parte veloce e si posa piano. */
pub fn scorri_all_elemento(id: &str, durata: f64) {
    let Some(elemento) = documento().get_element_by_id(id) else {
        return;
    };
    let da = posizione();
    let a = da + elemento.get_bounding_client_rect().top();

    if meno_movimento() {
        scorri_a(a);
        return;
    }

    let inizio = ora();
    anima(move || {
        let t = ((ora() - inizio) / durata).min(1.0);
        let curva = 1.0 - (1.0 - t).powf(5.0);
        scorri_a(da + (a - da) * curva);
        t < 1.0
    });
}
