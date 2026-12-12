use leptos::prelude::*;

use crate::componenti::che_computer::CheComputer;
use crate::componenti::domande::Domande;
use crate::componenti::due_mestieri::DueMestieri;
use crate::componenti::footer::Footer;
use crate::componenti::hero_art::HeroArt;
use crate::componenti::intro_curtain::IntroCurtain;
use crate::componenti::kaomoji::DiagonalKaomojiBackground;
use crate::componenti::logo::Logo;
use crate::componenti::pausa_massa::PausaMassa;
use crate::componenti::scorrimento_fluido::ScorrimentoFluido;
use crate::componenti::scroll_director::ScrollDirector;
use crate::componenti::sotto_logo::SottoLogo;

/* Il sito ha lo stesso ordine di pezzi dell'originale: sipario e regia
   fuori dal contenuto, poi le scene fisse dietro (lo sfondo di faccine, la
   massa di vetro, il marchio, i due richiami) e infine il contenuto che
   scorre sopra. */
#[component]
pub fn App() -> impl IntoView {
    view! {
        <IntroCurtain />
        <PausaMassa />
        <ScorrimentoFluido />

        <div class="relative w-full min-h-screen">
            <DiagonalKaomojiBackground />
            <ScrollDirector />

            // barra di carta: si accende mentre il logo ci vola dentro
            <div class="site-header" aria-hidden="true"></div>

            // scene fisse: restano dietro e vengono coperte dal contenuto
            <HeroArt />
            <Logo class="logo-fly" />
            <SottoLogo />

            <main>
                <CheComputer
                    class="uso--centrato"
                    mostra_azioni=true
                    titolo="Siti e app costruiti da zero"
                    casi=vec![
                        "siti web".to_string(), "app mobile".to_string(), "social".to_string()
                    ]
                    chiusura=" — scritti su misura, "
                    accento="senza modelli riciclati"
                />

                <DueMestieri titolo="Cosa facciamo" />

                <Domande titolo="Quello che ci chiedono" />
            </main>

            <Footer />
        </div>
    }
}
