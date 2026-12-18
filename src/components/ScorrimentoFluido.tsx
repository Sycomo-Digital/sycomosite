"use client";

import { useEffect } from "react";
import { usePathname } from "next/navigation";

/**
 * Scorrimento con inerzia.
 *
 * La rotella del mouse manda scatti secchi: la pagina salta di cento pixel
 * e si ferma di colpo. Qui gli scatti vengono raccolti in una posizione di
 * arrivo, e a ogni fotogramma la pagina ci si avvicina di una frazione —
 * quindi parte subito, accelera e rallenta arrivando. È la stessa curva
 * di un oggetto pesante che si ferma per attrito.
 *
 * La pagina viene mossa DAVVERO (window.scrollTo), non traslata con una
 * trasformazione: così le animazioni agganciate allo scorrimento — il
 * ritaglio delle figure, il negativo del titolo — continuano a funzionare
 * senza sapere che c'è di mezzo qualcosa.
 *
 * Resta fuori:
 * – il touch, che ha già la sua inerzia e ne uscirebbe raddoppiata;
 * – chi ha chiesto meno movimento, per cui è proprio ciò che dà fastidio.
 */

/* Quanta parte della distanza si copre a ogni fotogramma. Più è basso,
   più lungo è il rallentamento: 0.5 è quasi secco, 0.05 è melassa.
   0.075 fa durare la frenata circa mezzo secondo — abbastanza da vederla
   senza che la pagina sembri inseguire il gesto in ritardo. */
const AVVICINAMENTO = 0.075;

/* Quando i progetti arrivano in cima allo schermo la pagina si ferma lì
   per un fotogramma: una pausa minima. La pausa vale solo sul desktop,
   dove l'album esiste come schermata agganciata. */
const SOSTA_PROGETTI_MS = 16;
const SOGLIA_DESKTOP = 860;

export default function ScorrimentoFluido() {
  const pathname = usePathname();

  useEffect(() => {
    const menoMovimento = window.matchMedia(
      "(prefers-reduced-motion: reduce)"
    );
    // il puntatore grossolano è il dito: lì l'inerzia la mette il sistema
    const tocco = window.matchMedia("(pointer: coarse)");

    const inerzia = !menoMovimento.matches && !tocco.matches;
    const footer = document.querySelector<HTMLElement>(".pie");
    const album = document.querySelector<HTMLElement>(".alb-pin-track");
    const faq = document.querySelector<HTMLElement>(".faq");
    let massimo = 0;
    let arrivo = window.scrollY;
    /* Dove i progetti arrivano in cima allo schermo, in coordinate
       documento. -1 vuol dire "nessuna pausa" (mobile o album assente). */
    let sogliaProgetti = -1;
    let inSosta = false;
    let sostaPendente = false;
    let timerSosta = 0;
    /* La posizione viene tenuta QUI, con i decimali, e non riletta da
       window.scrollY: il browser la arrotonda al pixel, e sul finale —
       quando l'avanzamento per fotogramma scende sotto l'unità — la
       lettura tornerebbe sempre uguale, il movimento si pianterebbe a
       qualche decina di pixel dalla meta e il ciclo girerebbe a vuoto. */
    let corrente = arrivo;
    let inCorsa = false;
    let nostro = false;
    let frame = 0;

    const passo = () => {
      corrente += (arrivo - corrente) * AVVICINAMENTO;

      /* Arrivata alla soglia dei progetti la corsa si chiude lì: la pagina
         si ferma sulla soglia, senza rallentare prima, e la rotella tace
         per un fotogramma. */
      if (sogliaProgetti >= 0 && sostaPendente && corrente >= sogliaProgetti) {
        sostaPendente = false;
        arrivo = sogliaProgetti;
        corrente = sogliaProgetti;
        inSosta = true;
        window.clearTimeout(timerSosta);
        timerSosta = window.setTimeout(() => {
          inSosta = false;
        }, SOSTA_PROGETTI_MS);
      }

      /* Sotto il mezzo pixel si chiude: continuare significherebbe tenere
         vivo un ciclo per fotogramma per un movimento che nessuno vede,
         con la ventola che gira per niente. */
      const finita = Math.abs(arrivo - corrente) < 0.5;
      if (finita) corrente = arrivo;

      nostro = true;
      window.scrollTo(0, corrente);
      nostro = false;

      if (finita) {
        inCorsa = false;
        return;
      }
      frame = requestAnimationFrame(passo);
    };

    const avvia = () => {
      if (inCorsa) return;
      inCorsa = true;
      frame = requestAnimationFrame(passo);
    };

    const onWheel = (e: WheelEvent) => {
      // chi tiene premuto ctrl sta ingrandendo la pagina, non scorrendo
      if (e.ctrlKey) return;
      /* dentro un riquadro che scorre per conto suo (un testo lungo, una
         mappa) non si deve interferire */
      const dentro = (e.target as Element | null)?.closest?.(
        "[data-scorre-da-solo]"
      );
      if (dentro) return;
      /* Senza accelerazione hardware ogni passo dell'inerzia è un
         ridisegno completo della pagina fatto dal processore: meglio lo
         scorrimento nativo, che il browser ottimizza da sé. La classe può
         arrivare anche a pagina avviata, quindi si guarda a ogni gesto. */
      if (document.documentElement.classList.contains("senza-gpu")) {
        if (inCorsa) {
          cancelAnimationFrame(frame);
          inCorsa = false;
        }
        return;
      }

      e.preventDefault();
      /* Durante la sosta la rotella non muove nulla: gli scatti di chi
         continua a girare si perdono, e si riparte solo dopo. */
      if (inSosta) return;

      const scatto = Math.min(massimo, Math.max(0, arrivo + e.deltaY));
      /* Scendendo, lo scatto che supera l'inizio dei progetti segna la
         sosta: la pagina ci si ferma appena arriva. */
      if (
        sogliaProgetti >= 0 &&
        e.deltaY > 0 &&
        arrivo < sogliaProgetti &&
        scatto >= sogliaProgetti
      ) {
        sostaPendente = true;
      }
      arrivo = scatto;
      avvia();
    };

    /* Se la pagina si muove per altre vie — barra di scorrimento, frecce,
       Home/Fine, un'ancora — la posizione di arrivo va riallineata, o al
       gesto successivo la pagina tornerebbe indietro di scatto. */
    const onScroll = () => {
      if (window.scrollY > massimo + 1) {
        arrivo = massimo;
        corrente = massimo;
        window.scrollTo(0, massimo);
        return;
      }
      if (!nostro && !inCorsa) {
        arrivo = window.scrollY;
        corrente = arrivo;
        sostaPendente = false;
      }
    };

    // Il limite cambia con l'impaginazione (anche durante l'apertura delle FAQ),
    // non con la rotella: nessuna lettura di layout nel percorso di scroll.
    const aggiornaLimite = () => {
      const altezza = window.innerHeight;
      const fondoDocumento = document.documentElement.scrollHeight;
      const fondo = footer ? footer.getBoundingClientRect().bottom + window.scrollY : fondoDocumento;
      massimo = Math.max(0, Math.min(fondo, fondoDocumento) - altezza);
      arrivo = Math.min(massimo, arrivo);
      corrente = Math.min(massimo, corrente);
      aggiornaSogliaProgetti();
      onScroll();
    };

    /* L'inizio dell'album si ricava dal fondo: le domande che vengono dopo
       scorrono normalmente, quindi la loro posizione nel documento si legge
       sempre, anche mentre l'album è agganciato in cima. */
    const aggiornaSogliaProgetti = () => {
      if (!album || !faq || window.innerWidth < SOGLIA_DESKTOP || album.offsetHeight === 0) {
        sogliaProgetti = -1;
        return;
      }
      const cimaFaq = faq.getBoundingClientRect().top + window.scrollY;
      sogliaProgetti = cimaFaq - album.offsetHeight;
    };

    const observer = new ResizeObserver(aggiornaLimite);
    observer.observe(document.body);
    const main = document.querySelector("main");
    if (main) observer.observe(main);
    if (footer) observer.observe(footer);
    document.fonts.addEventListener("loadingdone", aggiornaLimite);
    if (inerzia) window.addEventListener("wheel", onWheel, { passive: false });
    window.addEventListener("scroll", onScroll, { passive: true });
    window.addEventListener("resize", aggiornaLimite);
    aggiornaLimite();

    return () => {
      cancelAnimationFrame(frame);
      window.clearTimeout(timerSosta);
      observer.disconnect();
      document.fonts.removeEventListener("loadingdone", aggiornaLimite);
      window.removeEventListener("wheel", onWheel);
      window.removeEventListener("scroll", onScroll);
      window.removeEventListener("resize", aggiornaLimite);
    };
  }, [pathname]);

  return null;
}
