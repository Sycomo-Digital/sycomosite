use leptos::prelude::*;

use crate::utility::{documento, dopo, meno_movimento, su_evento};

const FRECCIA: &str = "M16.1716 10.9999L10.8076 5.63589L12.2218 4.22168L20 11.9999L12.2218 19.778L10.8076 18.3638L16.1716 12.9999H4V10.9999H16.1716Z";

/* Il tasto con la freccia che porta a una sezione della pagina. Il tasto ha
   un cerchio che si allarga sotto il puntatore: due copie della freccia,
   una che entra e una che esce, così il passaggio non si vede. */
#[component]
fn HeroAction(
    #[prop(into)] href: String,
    #[prop(into)] label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let vai = {
        let href = href.clone();
        move |ev: web_sys::MouseEvent| {
            /* Con un tasto modificatore premuto l'utente vuole aprire in una
               scheda nuova: si lascia fare al browser. */
            if ev.button() != 0 || ev.meta_key() || ev.ctrl_key() || ev.shift_key() || ev.alt_key()
            {
                return;
            }
            let id = href.trim_start_matches('#').to_string();
            if documento().get_element_by_id(&id).is_none() {
                return;
            }
            ev.prevent_default();
            crate::utility::scorri_all_elemento(&id, 950.0);
        }
    };

    view! {
        <a class=format!("hero-action {class}") href=href on:click=vai>
            <span class="hero-action__arrow hero-action__arrow--enter">
                <svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
                    <path d=FRECCIA></path>
                </svg>
            </span>
            <span class="hero-action__text">{label}</span>
            <span class="hero-action__circle" aria-hidden="true"></span>
            <span class="hero-action__arrow hero-action__arrow--exit">
                <svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
                    <path d=FRECCIA></path>
                </svg>
            </span>
        </a>
    }
}

/* La frase d'apertura. Titolo e testo non compaiono insieme: ogni parola ha
   il suo ritardo, quindi la frase si compone da sinistra a destra appena il
   sipario ha finito di scendere. */
#[component]
pub fn CheComputer(
    #[prop(optional, into, default = "Un PC per ogni vostra esigenza".to_string())] titolo: String,
    #[prop(optional, into)] casi: Vec<String>,
    #[prop(optional, into, default = "? Qualunque utilizzo! ".to_string())] chiusura: String,
    #[prop(optional, into, default = "Al prezzo migliore".to_string())] accento: String,
    #[prop(optional, into)] class: String,
    #[prop(optional)] mostra_azioni: bool,
) -> impl IntoView {
    let casi = if casi.is_empty() {
        vec!["gaming".to_string(), "lavoro".to_string(), "studio".to_string()]
    } else {
        casi
    };

    let conta_parole = |t: &str| t.split_whitespace().count();
    let parole_titolo: Vec<String> = titolo.split_whitespace().map(str::to_string).collect();
    let fine_titolo = (parole_titolo.len().saturating_sub(1) * 45 + 70) as i64;
    let ritardo_testo = fine_titolo + 25;

    let totale_parole: usize = casi.iter().map(|c| conta_parole(c)).sum::<usize>()
        + conta_parole(&chiusura)
        + conta_parole(&accento);
    let fine_testo = ritardo_testo + (totale_parole.saturating_sub(1) * 40) as i64 + 70;
    let ritardo_azioni = fine_titolo.max(fine_testo) + 80;

    /* Titolo e testo si compongono appena il sito è aperto: l'evento del
       sipario fa partire tutto, il timer è la rete di sicurezza per i
       browser che non lo consegnano. */
    let entrato = RwSignal::new(false);
    Effect::new(move |_| {
        if meno_movimento() {
            return;
        }
        let apri = move || entrato.set(true);
        su_evento("sycomo:intro-done", apri);
        dopo(1300, apri);
    });

    /* Quando la prima sezione rossa copre la prima schermata, la frase si
       nasconde: sotto non serve più a niente e disturberebbe le sezioni
       che scorrono sopra. */
    let oltre = RwSignal::new(false);
    Effect::new(move |_| {
        let controlla = move || {
            let rosso = documento()
                .query_selector(".rosso")
                .ok()
                .flatten()
                .map(|e| e.get_bounding_client_rect().top());
            if let Some(tetto) = rosso {
                oltre.set(tetto <= 0.0);
            }
        };
        controlla();
        su_evento("scroll", controlla);
    });

    /* La parola più lunga dà al titolo la misura della sua colonna. */
    let lettere_titolo = titolo.chars().count();
    let lettere_parola = parole_titolo
        .iter()
        .map(|p| p.chars().count())
        .max()
        .unwrap_or(1);
    let stile_titolo = format!("--dom-n: {lettere_titolo}; --dom-max: {lettere_parola};");

    let mut indice = 0usize;
    let mut testo: Vec<AnyView> = Vec::new();
    for (posizione_caso, caso) in casi.iter().enumerate() {
        let parole = pezzi_parole(caso, true, posizione_caso > 0, &mut indice, ritardo_testo);
        testo.push(
            view! { <span class="uso-testo-caso">{parole.into_iter().collect_view()}</span> }
                .into_any(),
        );
    }
    let coda = pezzi_parole(&chiusura, false, false, &mut indice, ritardo_testo);
    testo.push(coda.into_iter().collect_view().into_any());
    let accento_parole = pezzi_parole(&accento, false, false, &mut indice, ritardo_testo);
    testo.push(view! { <em>{accento_parole.into_iter().collect_view()}</em> }.into_any());

    let classi = move || {
        format!(
            "uso{} {}{}",
            if class.is_empty() { String::new() } else { format!(" {class}") },
            if entrato.get() { "uso--entrato" } else { "" },
            if oltre.get() { " invisible pointer-events-none" } else { "" },
        )
    };

    view! {
        <section class=classi aria-labelledby="uso-t">
            <div class="uso-riga uso-riga--titolo">
                <h1 id="uso-t" class="uso-domanda uso-domanda--parole pl-3 sm:pl-6 lg:pl-10" style=stile_titolo>
                    {parole_titolo
                        .iter()
                        .enumerate()
                        .map(|(posizione, parola)| {
                            let stile = format!("--ritardo-parola: {}ms;", posizione * 45);
                            let seguito = if posizione + 1 < parole_titolo.len() { " " } else { "" };
                            view! {
                                <span class="uso-parola" style=stile>{parola.clone()}</span>
                                {seguito}
                            }
                        })
                        .collect_view()}
                    <span
                        class="uso-dot"
                        aria-hidden="true"
                        style=format!("transition-delay: {}ms;", parole_titolo.len().saturating_sub(1) * 45)
                    ></span>
                </h1>
            </div>

            <div class="uso-riga uso-riga--testo">
                <p class="uso-testo uso-testo--parole pl-3 sm:pl-6 lg:pl-10">
                    {testo.into_iter().collect_view()}
                </p>
            </div>

            {mostra_azioni
                .then(|| {
                    view! {
                        <div class="uso-azioni" style=format!("--ritardo-azioni: {ritardo_azioni}ms;")>
                            <HeroAction href="#servizi" label="Servizi" />
                            <HeroAction
                                class="hero-action--lavori-desktop"
                                href="#lavori-desktop"
                                label="I nostri lavori"
                            />
                            <HeroAction
                                class="hero-action--lavori-mobile"
                                href="#lavori-mobile"
                                label="I nostri lavori"
                            />
                        </div>
                    }
                })}
        </section>
    }
}

/* Scompone un pezzo di frase in parole. Ogni parola diventa uno span con il
   suo ritardo; gli spazi restano testo normale, così la frase continua a
   mandare a capo dove deve. */
fn pezzi_parole(
    testo: &str,
    forte: bool,
    con_barra: bool,
    indice: &mut usize,
    ritardo: i64,
) -> Vec<AnyView> {
    let prima = *indice;
    let mut viste = Vec::new();
    /* Gli spazi ai due capi fanno parte della frase: senza, i pezzi si
       incollerebbero ("misura,senza"). */
    if testo.starts_with(char::is_whitespace) {
        viste.push(" ".into_any());
    }
    for (posizione, pezzo) in testo.split_whitespace().enumerate() {
        if posizione > 0 {
            viste.push(" ".into_any());
        }
        let qui = *indice;
        *indice += 1;

        let mut dentro: Vec<AnyView> = Vec::new();
        if con_barra && qui == prima {
            dentro.push(view! { <span class="uso-barra">"/"</span> }.into_any());
        }
        dentro.push(if forte {
            view! { <strong>{pezzo.to_string()}</strong> }.into_any()
        } else {
            pezzo.to_string().into_any()
        });

        viste.push(
            view! {
                <span
                    class="uso-parola-testo"
                    style=format!("--ritardo-testo: {}ms;", ritardo + qui as i64 * 40)
                >
                    {dentro.into_iter().collect_view()}
                </span>
            }
            .into_any(),
        );
    }
    if testo.ends_with(char::is_whitespace) {
        viste.push(" ".into_any());
    }
    viste
}
