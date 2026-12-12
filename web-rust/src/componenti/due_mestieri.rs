use leptos::prelude::*;

use crate::componenti::hero_art::MassaVetro;

/* Una voce di lavoro: il nome e la riga che la spiega. */
#[derive(Clone)]
pub struct VoceMestiere {
    pub nome: String,
    pub testo: String,
}

/* Un mestiere: la scheda che si apre nella sezione rossa. */
#[derive(Clone)]
pub struct Mestiere {
    pub id: &'static str,
    pub nome: String,
    pub guida: String,
    pub prezzo: Option<String>,
    pub voci: Vec<VoceMestiere>,
}

/* I tre servizi digitali della prima pagina. Con tre schede la sezione mostra
   tutte le colonne affiancate, senza tasti da scegliere. */
pub fn mestieri_digitali() -> Vec<Mestiere> {
    vec![
        Mestiere {
            id: "presenza",
            nome: "Presenza & velocità".to_string(),
            prezzo: Some("290 €".to_string()),
            guida: "Un sito personalizzato da 1–3 pagine, progettato prima di tutto per il telefono, con contatto WhatsApp diretto e profilo Google Maps. Ideale per studi medici, professionisti e attività locali.".to_string(),
            voci: Vec::new(),
        },
        Mestiere {
            id: "prenotazioni",
            nome: "Sito, prenotazioni e menù".to_string(),
            prezzo: Some("550 €".to_string()),
            guida: "Prenotazioni sul sito senza commissioni, menù QR o preventivatore. Per ristoranti, centri estetici, dentisti e serramentisti.".to_string(),
            voci: Vec::new(),
        },
        Mestiere {
            id: "gestionale",
            nome: "Gestionale su misura".to_string(),
            prezzo: Some("950 €".to_string()),
            guida: "Un pannello privato per anagrafiche, scadenze e commesse, con esportazione PDF e notifiche automatiche. Per agenzie, cantine, officine e studi tecnici.".to_string(),
            voci: Vec::new(),
        },
    ]
}

/* La sezione rossa con i servizi. Le lastre bianche e il titolo stanno in un
   gruppo isolato: il titolo in `difference` fonde solo con le lastre, mai con
   lo sfondo rosso, che altrimenti virarebbe all'azzurro. */
#[component]
pub fn DueMestieri(
    #[prop(into, default = "Cosa facciamo".to_string())] titolo: String,
    #[prop(optional)] mestieri: Option<Vec<Mestiere>>,
) -> impl IntoView {
    let mestieri = mestieri.unwrap_or_else(mestieri_digitali);
    let alternato = mestieri.len() > 2;
    let attivo = RwSignal::new(mestieri[0].id.to_string());
    let gruppo = "servizi-mestieri";

    let lettere = titolo.chars().count();
    let max_parola = titolo
        .split_whitespace()
        .map(|p| p.chars().count())
        .max()
        .unwrap_or(1);
    let stile_titolo = format!("--srv-n: {lettere}; --srv-max: {max_parola};");

    let secondo_id = mestieri.get(1).map(|m| m.id.to_string());
    let posizione = move || {
        if secondo_id
            .as_deref()
            .map(|id| attivo.get() == id)
            .unwrap_or(false)
        {
            "secondo"
        } else {
            "primo"
        }
    };

    let schede: Vec<AnyView> = mestieri
        .iter()
        .enumerate()
        .map(|(indice, mestiere)| {
            let id = mestiere.id;
            let id_pannello = format!("{gruppo}-{id}-pannello");
            let id_tasto = format!("{gruppo}-{id}");
            let nome_pannello = mestiere.nome.clone();
            let guida = mestiere.guida.clone();
            let voci = mestiere
                .voci
                .iter()
                .map(|voce| {
                    view! {
                        <li class="duo-voce">
                            <h4>{voce.nome.clone()}</h4>
                            <p>{voce.testo.clone()}</p>
                        </li>
                    }
                })
                .collect_view();

            view! {
                <div
                    class="duo-col"
                    data-col=id
                    data-idx=indice.to_string()
                    id=id_pannello
                    role="tabpanel"
                    aria-labelledby=id_tasto
                >
                    <h3 class="duo-nome">{nome_pannello}</h3>
                    <p class="duo-guida">{guida}</p>
                    <ul class="duo-voci">{voci}</ul>
                </div>
            }
            .into_any()
        })
        .collect();

    let tasti: Vec<AnyView> = mestieri
        .iter()
        .map(|mestiere| {
            let id = mestiere.id;
            let nome = mestiere.nome.clone();
            view! {
                <button
                    type="button"
                    role="tab"
                    id=format!("{gruppo}-{id}")
                    aria-selected=move || (attivo.get() == id).to_string()
                    aria-controls=format!("{gruppo}-{id}-pannello")
                    class="duo-tasto"
                    on:click=move |_| attivo.set(id.to_string())
                >
                    {nome}
                </button>
            }
            .into_any()
        })
        .collect();

    let servizi: Vec<AnyView> = mestieri
        .iter()
        .map(|servizio| {
            let prezzo = servizio.prezzo.clone().map(|valore| {
                view! {
                    <p class="duo-servizio__prezzo">
                        <span class="sr-only">"Prezzo: "</span>
                        <span class="duo-servizio__prezzo-da" aria-hidden="true">
                            "da"
                        </span>
                        <span class="duo-servizio__prezzo-valore">{valore}</span>
                    </p>
                }
            });

            view! {
                <article class="duo-servizio">
                    <div class="duo-servizio__contenuto">
                        <div class="duo-servizio__testo">
                            <h3>{servizio.nome.clone()}</h3>
                            <p>{servizio.guida.clone()}</p>
                        </div>
                        {prezzo}
                    </div>
                </article>
            }
            .into_any()
        })
        .collect();

    let id_iniziale = mestieri[0].id.to_string();
    let _ = id_iniziale;

    view! {
        <div
            id="servizi"
            class="rosso"
            data-attivo=move || attivo.get()
            data-pos=posizione
            data-aggancio
        >
            <span class="rosso-sensore" aria-hidden="true"></span>

            <div class="rosso-blend rosso-blend--servizi">
                <MassaVetro bianca=true />

                <h2 class="srv-titolo" style=stile_titolo>
                    {titolo.clone()}
                    <span class="srv-dot" aria-hidden="true"></span>
                </h2>

                <section class="srv-apre" aria-label=titolo.clone()></section>

                <section class=if alternato { "duo duo--alternato" } else { "duo" } aria-label="I nostri servizi">
                    {if alternato {
                        view! { <div class="duo-servizi">{servizi}</div> }.into_any()
                    } else {
                        view! {
                            <div class="duo-scelta" role="tablist" aria-label="Cosa vi serve">
                                <span class="duo-cursore" aria-hidden="true"></span>
                                {tasti}
                            </div>
                            <div class="duo-griglia">{schede}</div>
                        }
                        .into_any()
                    }}
                </section>
            </div>

            <span class="rosso-sensore rosso-sensore--fine" aria-hidden="true"></span>
        </div>
    }
}
