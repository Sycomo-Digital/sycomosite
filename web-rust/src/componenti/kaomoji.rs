use leptos::prelude::*;

use crate::utility::{anima, documento, finestra, su_evento};

/* Le faccine, sempre le stesse dieci, ripetute fino a riempire il nastro. */
const FACCE: [&str; 10] = [
    "( •_• )",
    "( ◡‿◡ )",
    "( ≧◡≦ )",
    "( ˘⌣˘ )",
    "( ¬‿¬ )",
    "( ^‿^ )",
    "( •̀ ω •́ )",
    "( ◕‿◕ )",
    "( ˙꒳​˙ )",
    "( ´ ▽ ` )",
];

/* Tre nastri, tutti con la stessa inclinazione, a velocità e verso diversi:
   la crescita grafica dà l'idea che ruotino attorno alla pagina. */
struct Traccia {
    durata: &'static str,
    animazione: &'static str,
    scarto: usize,
}

const TRACCE: [Traccia; 3] = [
    Traccia { durata: "720s", animazione: "animate-marquee-forward", scarto: 0 },
    Traccia { durata: "760s", animazione: "animate-marquee-reverse", scarto: 3 },
    Traccia { durata: "800s", animazione: "animate-marquee-forward", scarto: 6 },
];

/* Il livello è visibile solo sui schermi larghi: sul telefono non c'è. */
const VISIBILE: &str = "(width > 860px)";

#[derive(Clone, Copy, PartialEq)]
struct Geometria {
    larghezza_vista: f64,
    altezza_vista: f64,
    larghezza_nastro: f64,
    passo: f64,
    pronto: bool,
}

impl Default for Geometria {
    fn default() -> Self {
        /* Valori di partenza calcolati su uno schermo grande: servono solo a
           disegnare il primo fotogramma, prima che la misura vera arrivi. */
        let larghezza: f64 = 1920.0;
        let altezza: f64 = 7000.0;
        let diagonale = (larghezza * larghezza + altezza * altezza).sqrt();
        Self {
            larghezza_vista: larghezza,
            altezza_vista: altezza,
            larghezza_nastro: (diagonale * 2.5).max(35000.0),
            passo: 180.0,
            pronto: false,
        }
    }
}

/* Lo sfondo diagonale di faccine. Non è un ornamento fermo: i tre nastri
   scorrono lentamente, e quando una faccina attraversa un testo si
   scurisce e sfuma, così il simbolo non sporca la lettura. */
#[component]
pub fn DiagonalKaomojiBackground() -> impl IntoView {
    let geometria = RwSignal::new(Geometria::default());
    let livello = NodeRef::<leptos::html::Div>::new();

    /* La diagonale attraversa la pagina intera: dal bordo alto quasi al
       centro, fino all'angolo basso opposto. La misura dipende dall'altezza
       reale del contenuto, che cambia con l'impaginazione. */
    Effect::new(move |_| {
        if !visibile() {
            return;
        }
        let misura = move || {
            let larghezza = documento()
                .document_element()
                .map(|e| e.client_width())
                .unwrap_or(0) as f64;
            let altezza_finestra = finestra()
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(950.0);
            let padre = documento()
                .query_selector(".kaomoji-background")
                .ok()
                .flatten()
                .and_then(|e| e.parent_element());
            let altezza_pagina = padre
                .map(|p| p.client_height() as f64)
                .unwrap_or(0.0)
                .max(altezza_finestra);
            let diagonale =
                (larghezza * larghezza + altezza_pagina * altezza_pagina).sqrt();
            let passo = if larghezza < 768.0 { 140.0 } else { 180.0 };

            geometria.update(|g| {
                if (g.larghezza_vista - larghezza).abs() < 1.0
                    && (g.altezza_vista - altezza_pagina).abs() < 2.0
                    && (g.passo - passo).abs() < 1.0
                    && g.pronto
                {
                    return;
                }
                *g = Geometria {
                    larghezza_vista: larghezza,
                    altezza_vista: altezza_pagina,
                    larghezza_nastro: (diagonale * 2.5).max(35000.0),
                    passo,
                    pronto: true,
                };
            });
        };
        misura();
        su_evento("resize", misura);
    });

    /* Quando una sezione rossa sale dal basso, i nastri vengono compensati
       per restare fermi sullo schermo: altrimenti scivolerebbero via mentre
       la sezione li copre. */
    Effect::new(move |_| {
        if !visibile() {
            return;
        }
        let aggiorna = {
            let livello = livello.clone();
            move || {
                let altezza_finestra = finestra()
                    .inner_height()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                let mut compensa = 0.0;
                for selettore in [".rosso", ".faq"] {
                    if let Ok(Some(elemento)) = documento().query_selector(selettore) {
                        let tetto = elemento.get_bounding_client_rect().top();
                        if tetto < altezza_finestra && tetto > 0.0 {
                            compensa += altezza_finestra - tetto;
                        } else if tetto <= 0.0 {
                            compensa += altezza_finestra;
                        }
                    }
                }
                if let Some(livello) = livello.get() {
                    let _ = web_sys::HtmlElement::style(&livello).set_property(
                        "transform",
                        &format!("translate3d(0, {compensa}px, 0)"),
                    );
                }
            }
        };
        aggiorna();
        /* Lo scorrimento arriva a raffica: il calcolo si fa una volta per
           fotogramma, non una volta per evento. */
        let in_coda = std::rc::Rc::new(std::cell::Cell::new(false));
        let programma = {
            let aggiorna = aggiorna.clone();
            let in_coda = in_coda.clone();
            move || {
                if in_coda.replace(true) {
                    return;
                }
                let (in_coda, aggiorna) = (in_coda.clone(), aggiorna.clone());
                anima(move || {
                    in_coda.set(false);
                    aggiorna();
                    false
                });
            }
        };
        su_evento("scroll", programma.clone());
        su_evento("resize", programma);
    });

    view! {
        <div
            class="kaomoji-background absolute inset-x-0 top-0 z-0 overflow-hidden pointer-events-none select-none"
            style=move || {
                let g = geometria.get();
                format!(
                    "height: {}px; opacity: {}; overflow-anchor: none;",
                    if g.pronto { g.altezza_vista } else { 0.0 },
                    if g.pronto { 1 } else { 0 },
                )
            }
            aria-hidden="true"
        >
            <div class="absolute inset-0" node_ref=livello>
                {(0..TRACCE.len())
                    .map(|indice| {
                        view! {
                            <div
                                class="absolute pointer-events-none select-none flex items-center font-mono font-bold whitespace-nowrap overflow-visible h-28 lg:h-36 text-6xl lg:text-8xl text-[#e12c1a]"
                                style=move || stile_traccia(indice, geometria.get())
                            >
                                <div
                                    class=format!(
                                        "flex w-max shrink-0 items-center whitespace-nowrap will-change-transform {}",
                                        TRACCE[indice].animazione,
                                    )
                                    style=format!("animation-duration: {}", TRACCE[indice].durata)
                                >
                                    {nastro(TRACCE[indice].scarto)}
                                    {nastro(TRACCE[indice].scarto)}
                                </div>
                            </div>
                        }
                    })
                    .collect_view()}
            </div>
        </div>
    }
}

/* Un giro completo del nastro: le dieci faccine ripetute, ognuna seguita dal
   punto di separazione. */
fn nastro(scarto: usize) -> impl IntoView {
    let facce = facce_scalate(scarto);
    let facce_b = facce.clone();
    view! {
        <span class="inline-flex shrink-0 items-center px-4">
            {facce
                .into_iter()
                .map(|faccia| {
                    view! {
                        <span class="kaomoji-glyph">
                            <span data-kaomoji class="kaomoji-face">
                                {faccia}
                            </span>
                            <span data-kaomoji class="kaomoji-separator">
                                "•"
                            </span>
                        </span>
                    }
                })
                .collect_view()}
        </span>
        <span class="inline-flex shrink-0 items-center px-4">
            {facce_b
                .into_iter()
                .map(|faccia| {
                    view! {
                        <span class="kaomoji-glyph">
                            <span data-kaomoji class="kaomoji-face">
                                {faccia}
                            </span>
                            <span data-kaomoji class="kaomoji-separator">
                                "•"
                            </span>
                        </span>
                    }
                })
                .collect_view()}
        </span>
    }
}

/* Diciotto giri di faccine, sfalsati: due nastri vicini non mostrano mai la
   stessa faccina nello stesso punto. */
fn facce_scalate(scarto: usize) -> Vec<&'static str> {
    let mut elenco = Vec::with_capacity(FACCE.len() * 18);
    for _ in 0..18 {
        for passo in 0..FACCE.len() {
            elenco.push(FACCE[(passo + scarto) % FACCE.len()]);
        }
    }
    elenco
}

/* Posizione e inclinazione di una traccia: tutte parallele, spostate solo
   lungo la perpendicolare della diagonale, così restano equidistanti. */
fn stile_traccia(indice: usize, g: Geometria) -> String {
    let x_tetto = g.larghezza_vista * 0.98;
    let x_fondo = g.larghezza_vista * 0.02;
    let delta_x = x_tetto - x_fondo;
    let altezza = g.altezza_vista.max(1000.0);

    let centro_x = (x_tetto + x_fondo) / 2.0;
    let centro_y = altezza / 2.0;

    let angolo = (-altezza).atan2(delta_x);
    let gradi = angolo * (180.0 / std::f64::consts::PI);

    let normale_x = -angolo.sin();
    let normale_y = angolo.cos();
    let scarto = (indice as f64 - 1.0) * g.passo;

    format!(
        "left: {}px; top: {}px; width: {}px; transform: translate(-50%, -50%) rotate({gradi}deg); transform-origin: center center;",
        centro_x + scarto * normale_x,
        centro_y + scarto * normale_y,
        g.larghezza_nastro,
    )
}

fn visibile() -> bool {
    finestra()
        .match_media(VISIBILE)
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false)
}
