"use client";

import { useEffect, useRef, useState, useCallback, useTransition, useSyncExternalStore } from "react";
import type { Scatto } from "./Album";

type Props = {
  titolo: [string, string];
  scatti: Scatto[];
};

type CardMetric = {
  offsetLeft: number;
  width: number;
  centerInStrip: number;
  idealTargetX: number;
  targetFraction: number;
};

// Sottoscrizione conforme React 19 a prefers-reduced-motion tramite useSyncExternalStore
function subscribeReducedMotion(callback: () => void) {
  if (typeof window === "undefined") return () => {};
  const mq = window.matchMedia("(prefers-reduced-motion: reduce)");
  mq.addEventListener("change", callback);
  return () => mq.removeEventListener("change", callback);
}

function getReducedMotionSnapshot() {
  if (typeof window === "undefined") return false;
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

function getServerReducedMotionSnapshot() {
  return false;
}

/* Le schermate della scheda si guardano una alla volta, grandi, e sotto ci
   sono le due freccette: indietro e avanti, senza scavalcare i capi. */
function ScattiScheda({ immagini, alt }: { immagini: string[]; alt: string }) {
  const [indice, setIndice] = useState(0);
  const totale = immagini.length;
  // Ai due capi ci si ferma: la freccia verso l'esterno si spegne.
  const scorri = (passo: number) =>
    setIndice((i) => Math.min(totale - 1, Math.max(0, i + passo)));

  return (
    <div className="alb-card-shots">
      {/* Tutte le schermate stanno già nel DOM: il cambio è immediato, senza
          aspettare che l'immagine successiva si scarichi. */}
      {immagini.map((immagine, i) => (
        // eslint-disable-next-line @next/next/no-img-element
        <img
          key={immagine}
          className={`alb-card-shot${i === indice ? " is-active" : ""}`}
          src={immagine}
          alt={i === indice ? alt : ""}
          draggable={false}
          /* Pigre insieme: stanno sovrapposte, quindi entrano in vista nello
             stesso momento e il cambio resta immediato. Senza, React le
             precaricava all'avvio in concorrenza con font e CSS — e anche
             sul telefono, dove questa giostra non si vede nemmeno. */
          loading="lazy"
          decoding="async"
        />
      ))}

      {totale > 1 && (
        <div className="alb-shots-nav">
          <button
            type="button"
            className="alb-shots-arrow alb-shots-arrow--prev"
            onClick={() => scorri(-1)}
            onPointerDown={(e) => e.stopPropagation()}
            disabled={indice === 0}
            aria-label="Schermata precedente"
          >
            {frecciaScatti()}
          </button>
          <button
            type="button"
            className="alb-shots-arrow"
            onClick={() => scorri(1)}
            onPointerDown={(e) => e.stopPropagation()}
            disabled={indice === totale - 1}
            aria-label="Schermata successiva"
          >
            {frecciaScatti()}
          </button>
        </div>
      )}
    </div>
  );
}

function frecciaScatti() {
  return (
    <svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
      <path d="M16.1716 10.9999L10.8076 5.63589L12.2218 4.22168L20 11.9999L12.2218 19.778L10.8076 18.3638L16.1716 12.9999H4V10.9999H16.1716Z" />
    </svg>
  );
}

export default function HorizontalPinAlbum({ titolo, scatti }: Props) {
  const trackRef = useRef<HTMLElement | null>(null);
  const viewportRef = useRef<HTMLDivElement | null>(null);
  const stripRef = useRef<HTMLDivElement | null>(null);

  const cardRefs = useRef<(HTMLElement | null)[]>([]);
  const mediaRefs = useRef<(HTMLElement | null)[]>([]);

  const [activeIndex, setActiveIndex] = useState(0);
  const activeIndexRef = useRef(0);
  const [, startTransition] = useTransition();

  // Breakpoint guard: attivo solo su schermi desktop (>= 860px)
  const [isDesktop, setIsDesktop] = useState(false);
  const [isPastAlbum, setIsPastAlbum] = useState(false);

  useEffect(() => {
    if (typeof window === "undefined") return;

    const checkPast = () => {
      // Quando la seconda sezione rossa (.faq) sale e raggiunge il top dello schermo,
      // ha coperto completamente l'album: lo nascondiamo per non interferire con le sezioni successive.
      const faq = document.querySelector(".faq");
      if (faq) {
        const rect = faq.getBoundingClientRect();
        setIsPastAlbum(rect.top <= 0);
      }
    };

    window.addEventListener("scroll", checkPast, { passive: true });
    checkPast();
    return () => window.removeEventListener("scroll", checkPast);
  }, []);

  /* Le frecce sopra la scheda non devono restare appese quando l'album esce
     di scena: il transition: all dei CTA della hero le terrebbe in dissolvenza
     per un pezzo di secondo, quindi qui si tocca direttamente il riquadro e
     il CSS le spegne con display: none, che non ha transizione. Appena il
     viewport torna a toccare l'album — anche di un pixel — ricompaiono. */
  useEffect(() => {
    const track = trackRef.current;
    if (!track || typeof IntersectionObserver === "undefined") return;

    const observer = new IntersectionObserver(
      (voci) => {
        const voce = voci[0];
        if (!voce) return;
        track.classList.toggle("alb-pin-track--fuori", !voce.isIntersecting);
      },
      { threshold: 0 }
    );

    observer.observe(track);
    return () => observer.disconnect();
  }, []);

  const total = scatti.length;

  // Cache metrica per evitare forzature sincrone di layout (layout thrashing) nel ciclo RAF
  const metricsRef = useRef<{
    viewportWidth: number;
    scrollDistance: number;
    maxScrollX: number;
    cardMetrics: CardMetric[];
  }>({
    viewportWidth: 0,
    scrollDistance: 0,
    maxScrollX: 0,
    cardMetrics: [],
  });

  // Animazione lerp hardware-accelerated senza re-render React per singolo fotogramma
  const animStateRef = useRef({
    currentX: 0,
    targetX: 0,
    rafId: 0,
    isAnimating: false,
  });

  // Dopo un trascinamento il click che segue non deve aprire il sito della scheda
  const suppressClickRef = useRef(false);

  // Gesto di trascinamento / swipe touch diretto
  const dragRef = useRef<{
    isDown: boolean;
    startX: number;
    startY: number;
    lastX: number;
    isDraggingHorizontal: boolean;
    pointerId: number | null;
  }>({
    isDown: false,
    startX: 0,
    startY: 0,
    lastX: 0,
    isDraggingHorizontal: false,
    pointerId: null,
  });

  // Rileva preferenza movimento ridotto
  const prefersReducedMotion = useSyncExternalStore(
    subscribeReducedMotion,
    getReducedMotionSnapshot,
    getServerReducedMotionSnapshot
  );

  // Aggiornamento metriche geometriche (eseguito solo su resize, mount o cambi di dimensioni)
  const updateMetrics = useCallback(() => {
    const strip = stripRef.current;
    const viewport = viewportRef.current;
    if (!strip || !viewport) return;

    const viewportWidth = viewport.clientWidth;
    const stripWidth = strip.scrollWidth;
    const maxScrollX = Math.max(0, stripWidth - viewportWidth);

    const cardMetrics: CardMetric[] = cardRefs.current.map((cardEl, idx) => {
      if (!cardEl) {
        return {
          offsetLeft: 0,
          width: 0,
          centerInStrip: 0,
          idealTargetX: 0,
          targetFraction: total > 1 ? idx / (total - 1) : 0,
        };
      }
      const offsetLeft = cardEl.offsetLeft;
      const width = cardEl.offsetWidth;
      const centerInStrip = offsetLeft + width / 2;
      // Posizione target affinché la scheda sia esattamente centrata nello schermo
      const idealTargetX = Math.max(0, Math.min(maxScrollX, centerInStrip - viewportWidth / 2));
      const targetFraction =
        maxScrollX > 0
          ? idealTargetX / maxScrollX
          : total > 1
          ? idx / (total - 1)
          : 0;

      return {
        offsetLeft,
        width,
        centerInStrip,
        idealTargetX,
        targetFraction,
      };
    });

    metricsRef.current = {
      viewportWidth,
      scrollDistance: 1,
      maxScrollX,
      cardMetrics,
    };
  }, [total]);

  // Ciclo di animazione RAF ad altissima efficienza (Zero forced reflow, Zero React state spam)
  const startRaf = useCallback(() => {
    const tick = () => {
      const state = animStateRef.current;
      const metrics = metricsRef.current;
      const lerp = prefersReducedMotion ? 1 : 0.18;

      state.currentX += (state.targetX - state.currentX) * lerp;

      if (Math.abs(state.targetX - state.currentX) < 0.1) {
        state.currentX = state.targetX;
      }

      // 1. Traslazione nastro principale su GPU
      if (stripRef.current) {
        stripRef.current.style.transform = `translate3d(-${state.currentX}px, 0, 0)`;
      }

      // 2. Parallasse interna calcolata con aritmetica pura (ZERO getBoundingClientRect)
      const vCenter = metrics.viewportWidth / 2;
      for (let i = 0; i < total; i++) {
        const cMetric = metrics.cardMetrics[i];
        if (!cMetric) continue;
        const cardCenter = cMetric.offsetLeft + cMetric.width / 2 - state.currentX;
        const normalizedDist = vCenter > 0 ? (cardCenter - vCenter) / vCenter : 0;
        const clampedDist = Math.max(-1.4, Math.min(1.4, normalizedDist));

        const media = mediaRefs.current[i];
        if (media && !prefersReducedMotion) {
          media.style.transform = `translate3d(${clampedDist * 18}px, 0, 0)`;
        }
      }

      // 4. Calcola la scheda attiva dalla posizione del nastro, non dal
      // centro del viewport: su schermi molto larghi due schede stanno
      // entrambe vicine al centro e la prima veniva scavalcata dalla
      // seconda pur essendo il nastro ancora a zero.
      let closestIdx = 0;
      let minDiff = Infinity;
      for (let i = 0; i < total; i++) {
        const cMetric = metrics.cardMetrics[i];
        if (!cMetric) continue;
        const diff = Math.abs(cMetric.idealTargetX - state.currentX);
        if (diff < minDiff) {
          minDiff = diff;
          closestIdx = i;
        }
      }

      // 5. Notifica React SOLO quando l'indice attivo cambia effettivamente
      if (closestIdx !== activeIndexRef.current) {
        activeIndexRef.current = closestIdx;
        startTransition(() => {
          setActiveIndex(closestIdx);
        });
      }

      // Continua loop finché non raggiunge l'obiettivo
      if (Math.abs(state.targetX - state.currentX) >= 0.1) {
        state.rafId = requestAnimationFrame(tick);
      } else {
        state.isAnimating = false;
      }
    };

    animStateRef.current.rafId = requestAnimationFrame(tick);
  }, [total, prefersReducedMotion]);

  // Salta alla scheda desiderata centrando la card nello schermo (senza scrollare la pagina)
  const goToCard = useCallback(
    (index: number) => {
      const clamped = Math.max(0, Math.min(total - 1, index));
      activeIndexRef.current = clamped;
      startTransition(() => {
        setActiveIndex(clamped);
      });

      const metrics = metricsRef.current;
      const cardMetric = metrics.cardMetrics[clamped];
      const targetX = cardMetric ? cardMetric.idealTargetX : 0;

      animStateRef.current.targetX = targetX;
      if (!animStateRef.current.isAnimating) {
        animStateRef.current.isAnimating = true;
        startRaf();
      }
    },
    [total, startRaf]
  );

  // Monitoraggio breakpoint 860px: sospende RAF e azzera trasformazioni su mobile (< 860px)
  useEffect(() => {
    if (typeof window === "undefined") return;

    const mql = window.matchMedia("(min-width: 860px)");
    const handleBreakpoint = (e: MediaQueryListEvent | MediaQueryList) => {
      const desktop = e.matches;
      setIsDesktop(desktop);

      if (desktop) {
        updateMetrics();
        goToCard(activeIndexRef.current);
      } else {
        if (animStateRef.current.rafId) {
          cancelAnimationFrame(animStateRef.current.rafId);
          animStateRef.current.rafId = 0;
          animStateRef.current.isAnimating = false;
        }
        if (stripRef.current) {
          stripRef.current.style.transform = "";
        }
      }
    };

    handleBreakpoint(mql);
    mql.addEventListener("change", handleBreakpoint);

    return () => {
      mql.removeEventListener("change", handleBreakpoint);
    };
  }, [goToCard, updateMetrics]);

  // Ridimensionamento e caricamento caratteri (attivo SOLO su desktop >= 860px)
  useEffect(() => {
    if (!isDesktop) return;

    const animState = animStateRef.current;
    updateMetrics();

    const handleResize = () => {
      if (window.innerWidth < 860) return;
      updateMetrics();
      goToCard(activeIndexRef.current);
    };

    window.addEventListener("resize", handleResize);

    // Se i font terminano il rendering asincrono, ricalcola metriche corrette
    if (document.fonts && document.fonts.ready) {
      document.fonts.ready.then(() => {
        if (window.innerWidth >= 860) {
          updateMetrics();
          goToCard(activeIndexRef.current);
        }
      });
    }

    return () => {
      window.removeEventListener("resize", handleResize);
      if (animState.rafId) {
        cancelAnimationFrame(animState.rafId);
        animState.rafId = 0;
        animState.isAnimating = false;
      }
    };
  }, [isDesktop, goToCard, updateMetrics]);

  /* Ogni schermata piena del sito (hero, album, domande, contatti) dura
     0,15 schermate in più: resta ferma un momento prima che arrivi la
     sezione dopo, senza farla sembrare lunga. In più, quando la pagina è
     ingrandita, il contenuto si restringe in pixel CSS mentre la finestra
     resta larga uguale, quindi il rapporto fra i due dà lo zoom. Ogni
     10% di zoom in più aggiunge 0,035 schermate, moltiplicate per la
     risoluzione dello schermo (più grande lo schermo, più pixel servono
     per far vedere la sezione dopo). Il valore sta sulla radice così lo
     leggono tutte le sezioni. */
  useEffect(() => {
    if (typeof window === "undefined") return;

    const aggiorna = () => {
      const rapporto = window.innerWidth > 0 ? window.outerWidth / window.innerWidth : 1;
      /* Il bordo della finestra e la barra di scorrimento spostano il
         rapporto di qualche punto percentuale: sotto il 5% si considera
         pagina non ingrandita, il resto si arrotonda ai livelli dello
         zoom (110%, 125%, 150%...). */
      const grezzo = Math.min(2.5, rapporto);
      const zoom = grezzo >= 1.05 ? Math.round(grezzo * 20) / 20 : 1;
      const risoluzione = Math.max(0.8, Math.min(1.6, window.screen.height / 1080));
      const schermate = Math.min(0.75, 0.15 + Math.max(0, (zoom - 1) * 0.35 * risoluzione));
      document.documentElement.style.setProperty(
        "--extra-sezione",
        `${Math.round(schermate * window.innerHeight)}px`
      );
    };

    aggiorna();
    window.addEventListener("resize", aggiorna);
    return () => window.removeEventListener("resize", aggiorna);
  }, []);

  // Intercettazione due-dita orizzontale su trackpad / rotella orizzontale (solo desktop)
  useEffect(() => {
    if (!isDesktop) return;
    const viewport = viewportRef.current;
    if (!viewport) return;

    const onWheelCapture = (e: WheelEvent) => {
      if (window.innerWidth < 860) return;
      if (e.ctrlKey) return;
      // Solo se il gesto è orizzontale (es. swipe a due dita sinistra/destra o Shift+rotella)
      if (Math.abs(e.deltaX) > Math.abs(e.deltaY) && Math.abs(e.deltaX) > 3) {
        e.preventDefault();
        const metrics = metricsRef.current;
        animStateRef.current.targetX = Math.max(
          0,
          Math.min(metrics.maxScrollX, animStateRef.current.targetX + e.deltaX)
        );
        if (!animStateRef.current.isAnimating) {
          animStateRef.current.isAnimating = true;
          startRaf();
        }
      }
      // Se il gesto è verticale (deltaY), NON si tocca nulla: la pagina scorre naturalmente!
    };

    viewport.addEventListener("wheel", onWheelCapture, { passive: false });
    return () => {
      viewport.removeEventListener("wheel", onWheelCapture);
    };
  }, [isDesktop, startRaf]);

  const handlePrev = () => {
    if (activeIndex > 0) {
      goToCard(activeIndex - 1);
    }
  };

  const handleNext = () => {
    if (activeIndex < total - 1) {
      goToCard(activeIndex + 1);
    }
  };

  // Navigazione tastiera (frecce sinistra / destra, Home, End)
  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "ArrowLeft") {
      e.preventDefault();
      handlePrev();
    } else if (e.key === "ArrowRight") {
      e.preventDefault();
      handleNext();
    } else if (e.key === "Home") {
      e.preventDefault();
      goToCard(0);
    } else if (e.key === "End") {
      e.preventDefault();
      goToCard(total - 1);
    }
  };

  // Gesto di trascinamento mouse / swipe touch con rapporto 1:1 dinamico
  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if (typeof window !== "undefined" && window.innerWidth < 860) return;
    if ((e.target as HTMLElement).closest("button, a, input")) return;
    if (e.button !== 0 && e.pointerType === "mouse") return;

    suppressClickRef.current = false;
    dragRef.current = {
      isDown: true,
      startX: e.clientX,
      startY: e.clientY,
      lastX: e.clientX,
      isDraggingHorizontal: false,
      pointerId: e.pointerId,
    };
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    if (typeof window !== "undefined" && window.innerWidth < 860) return;
    const drag = dragRef.current;
    if (!drag.isDown) return;

    const dx = e.clientX - drag.startX;
    const dy = e.clientY - drag.startY;

    // Se non ancora agganciato come orizzontale, valuta l'intenzione del gesto
    if (!drag.isDraggingHorizontal) {
      if (Math.abs(dx) > 6 && Math.abs(dx) > Math.abs(dy)) {
        drag.isDraggingHorizontal = true;
        try {
          (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
        } catch {}
      } else if (Math.abs(dy) > 8) {
        // Gesto prevalentemente verticale: delega allo scroll naturale del browser
        drag.isDown = false;
        return;
      }
    }

    if (drag.isDraggingHorizontal) {
      const stepX = e.clientX - drag.lastX;
      drag.lastX = e.clientX;

      const metrics = metricsRef.current;
      animStateRef.current.targetX = Math.max(
        0,
        Math.min(metrics.maxScrollX, animStateRef.current.targetX - stepX)
      );
      if (!animStateRef.current.isAnimating) {
        animStateRef.current.isAnimating = true;
        startRaf();
      }
    }
  };

  const handlePointerUp = (e: React.PointerEvent<HTMLDivElement>) => {
    const drag = dragRef.current;
    if (drag.isDown && drag.pointerId !== null) {
      try {
        (e.currentTarget as HTMLElement).releasePointerCapture(drag.pointerId);
      } catch {}
    }

    const wasDragging = drag.isDraggingHorizontal;
    if (wasDragging) suppressClickRef.current = true;
    drag.isDown = false;
    drag.isDraggingHorizontal = false;
    drag.pointerId = null;

    if (wasDragging) {
      // Snap magnetico alla scheda più vicina
      const metrics = metricsRef.current;
      const vCenter = metrics.viewportWidth / 2;
      let closestIdx = 0;
      let minDiff = Infinity;
      for (let i = 0; i < total; i++) {
        const cMetric = metrics.cardMetrics[i];
        if (!cMetric) continue;
        const cardCenter = cMetric.offsetLeft + cMetric.width / 2 - animStateRef.current.targetX;
        const diff = Math.abs(cardCenter - vCenter);
        if (diff < minDiff) {
          minDiff = diff;
          closestIdx = i;
        }
      }
      goToCard(closestIdx);
    }
  };

  /* Cliccare la scheda apre lo stesso link del pulsante. Il trascinamento e
     i tasti interni (frecce, pulsante) restano dove sono. */
  const handleCardClick = (e: React.MouseEvent<HTMLElement>, idx: number) => {
    if (suppressClickRef.current) {
      suppressClickRef.current = false;
      return;
    }
    const sito = scatti[idx]?.sito;
    if (!sito) return;
    if ((e.target as HTMLElement).closest("a, button, input")) return;
    if (window.getSelection()?.toString()) return;
    window.open(sito, "_blank", "noopener,noreferrer");
  };

  // Micro-interazione 3D Tilt su hover (zero re-render React, pilotato via proprietà CSS native)
  const handleCardMouseMove = (e: React.MouseEvent<HTMLElement>, idx: number) => {
    if (prefersReducedMotion) return;
    const card = cardRefs.current[idx];
    if (!card) return;
    const rect = card.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;
    const px = x / rect.width - 0.5;
    const py = y / rect.height - 0.5;

    card.style.setProperty("--tilt-rx", `${-py * 5.5}deg`);
    card.style.setProperty("--tilt-ry", `${px * 5.5}deg`);
    card.style.setProperty("--card-scale", "1.012");
    card.style.setProperty("--sheen-x", `${(x / rect.width) * 100}%`);
    card.style.setProperty("--sheen-y", `${(y / rect.height) * 100}%`);
    card.style.setProperty("--sheen-op", "0.28");
  };

  const handleCardMouseLeave = (idx: number) => {
    const card = cardRefs.current[idx];
    if (!card) return;
    card.style.setProperty("--tilt-rx", "0deg");
    card.style.setProperty("--tilt-ry", "0deg");
    card.style.setProperty("--card-scale", "1");
    card.style.setProperty("--sheen-op", "0");
  };

  /* La freccia dei comandi album: lo stesso tratto dei CTA della hero,
     così i due tasti laterali si muovono come i pulsanti d'apertura. */
  const frecciaAlbum = () => (
    <svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
      <path d="M16.1716 10.9999L10.8076 5.63589L12.2218 4.22168L20 11.9999L12.2218 19.778L10.8076 18.3638L16.1716 12.9999H4V10.9999H16.1716Z" />
    </svg>
  );

  // Il contesto (digitale o hardware) decide quale anteprima disegnare nella scheda
  const isDigital = titolo[0].toLowerCase().includes("progett");

  return (
    <section
      id="lavori-desktop"
      ref={trackRef}
      className={`alb-pin-track alb-desktop-view ${isPastAlbum ? "invisible pointer-events-none" : ""}`}
      data-desktop-carousel="true"
      aria-label="Galleria progetti in scorrimento orizzontale"
      tabIndex={0}
      onKeyDown={handleKeyDown}
    >
      {/* Viewport fisso (Sticky 100vh / 100dvh) */}
      <div ref={viewportRef} className="alb-pin-viewport">
        {/* Top Header Bar con tipografia monumentale Sycomo */}
        <header className="alb-pin-header">
          <div className="alb-pin-header-left">
            <h2 className="alb-pin-title" id="alb-t">
              {titolo[0]}
              <br />
              <span className="alb-pin-title-sub">{titolo[1]}</span>
              <span className="alb-dot" aria-hidden="true" />
            </h2>
          </div>

        </header>

        {/* Palcoscenico del nastro orizzontale con touch & mouse direct drag */}
        <div
          className="alb-pin-stage"
          onDragStart={(e) => e.preventDefault()}
          onPointerDown={handlePointerDown}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
          onPointerCancel={handlePointerUp}
        >
          <div ref={stripRef} className="alb-pin-strip">
            {scatti.map((s, idx) => {
              const isActive = idx === activeIndex;

              // Generazione dinamica e contestuale dei metadati di preview
              const digitalCta =
                idx === 0
                  ? "Scrivici"
                  : idx === 1
                  ? "Scarica App"
                  : idx === 2
                  ? "Consulta Menù"
                  : idx === 3
                  ? "Prenota Trattamento"
                  : "Richiedi Demo";

              const hwGaugeVal = s.metriche?.[0]?.split(" ")[0] || "64°C";
              const hwGaugeLbl = s.metriche?.[0]
                ? s.metriche[0].replace(hwGaugeVal, "").trim().toUpperCase()
                : "BENCHMARK";

              return (
                <article
                  key={s.didascalia}
                  ref={(el) => {
                    cardRefs.current[idx] = el;
                  }}
                  data-desktop-card="true"
                  className={`alb-card ${isActive ? "alb-card--active" : ""}${isDigital && s.sito ? " alb-card--link" : ""}`}
                  onClick={(e) => handleCardClick(e, idx)}
                  onMouseMove={(e) => handleCardMouseMove(e, idx)}
                  onMouseLeave={() => handleCardMouseLeave(idx)}
                >
                  {/* Sheen speculare reattivo al cursore via CSS variables */}
                  <div className="alb-card-sheen" aria-hidden="true" />

                  {/* In testa alla scheda non c'è nessuna etichetta: il nome
                      del cliente sta nella scheda, non sopra. Restano le
                      etichette dell'hardware, che dicono cosa è la macchina. */}
                  {!isDigital && (
                    <div className="alb-card-head">
                      <div className="alb-card-badges">
                        <span className="alb-card-cat-badge">
                          <span className="alb-card-live-dot" />
                          {s.categoria || "CUSTOM RIG"}
                        </span>
                      </div>

                      <div className="alb-card-status-badge">
                        <span>{s.stato || "ONLINE DAL VIVO"}</span>
                      </div>
                    </div>
                  )}

                  {/* Corpo principale della card: Layout editoriale e mockup visivo */}
                  <div className="alb-card-body">
                    {/* Colonna sinistra: Contenuto e Metriche */}
                    <div className="alb-card-info">
                      <h3 className="alb-card-title">{s.didascalia}</h3>

                      <p className="alb-card-desc">
                        {s.descrizione || s.alt}
                      </p>

                      {/* Il sito è online: un pulsante vero lo apre, stesso
                          bottone della hero ma in scala da scheda. Per le app
                          dello store c'è il badge Google Play. */}
                      {isDigital && s.sito &&
                        (s.badgeStore ? (
                          <a
                            className="alb-card-store"
                            href={s.sito}
                            target="_blank"
                            rel="noopener noreferrer"
                          >
                            {/* eslint-disable-next-line @next/next/no-img-element */}
                            <img
                              src={s.badgeStore}
                              alt={s.testoLink ?? "Google Play"}
                              loading="lazy"
                              decoding="async"
                              draggable={false}
                            />
                          </a>
                        ) : (
                          <a
                          className="hero-action alb-card-cta"
                          href={s.sito}
                          target="_blank"
                          rel="noopener noreferrer"
                        >
                          <span className="hero-action__arrow hero-action__arrow--enter">
                            {frecciaAlbum()}
                          </span>
                          <span className="hero-action__text">
                            {s.testoLink ?? "Visita il sito"}
                          </span>
                          <span className="hero-action__circle" aria-hidden="true" />
                          <span className="hero-action__arrow hero-action__arrow--exit">
                            {frecciaAlbum()}
                          </span>
                        </a>
                        ))}

                      {!isDigital && s.ruolo && (
                        <div className="alb-card-role">
                          <span className="alb-card-role-kicker">RUOLO SYCOMO:</span>
                          <span className="alb-card-role-val">{s.ruolo}</span>
                        </div>
                      )}

                      {/* Metriche chiave in rilievo */}
                      {!isDigital && s.metriche && s.metriche.length > 0 && (
                        <div className="alb-card-metrics">
                          {s.metriche.map((m) => (
                            <div key={m} className="alb-card-metric-item">
                              <span className="alb-card-metric-gem" aria-hidden="true" />
                              <span className="alb-card-metric-text">{m}</span>
                            </div>
                          ))}
                        </div>
                      )}

                      {/* Specifiche tecniche / Chip */}
                      {!isDigital && s.specifiche && s.specifiche.length > 0 && (
                        <div className="alb-card-specs">
                          {s.specifiche.map((spec) => (
                            <span key={spec} className="alb-card-spec-pill">
                              {spec}
                            </span>
                          ))}
                        </div>
                      )}
                    </div>

                    {/* Colonna destra: Case Preview Device Chassis (con parallasse hardware) */}
                    <div className="alb-card-media-wrapper">
                      <div
                        ref={(el) => {
                          mediaRefs.current[idx] = el;
                        }}
                        className="alb-card-media-inner"
                      >
                        {isDigital ? (
                          s.immagini?.length ? (
                            /* Le schermate si sfogliano una alla volta */
                            <ScattiScheda immagini={s.immagini} alt={s.alt} />
                          ) : s.src ? (
                            /* Il sito vero al posto del finto browser */
                            // eslint-disable-next-line @next/next/no-img-element
                            <img
                              className="alb-card-shot"
                              src={s.src}
                              alt={s.alt}
                              loading="lazy"
                              decoding="async"
                              draggable={false}
                            />
                          ) : (
                          /* Digital Browser / App Mockup */
                          <div className="alb-preview-device alb-preview-device--digital">
                            <div className="alb-preview-browser-bar">
                              <div className="alb-preview-dots">
                                <span className="alb-dot-r" />
                                <span className="alb-dot-y" />
                                <span className="alb-dot-g" />
                              </div>
                              <div className="alb-preview-url-pill">
                                <svg
                                  className="alb-lock-icon"
                                  width="10"
                                  height="10"
                                  viewBox="0 0 24 24"
                                  fill="currentColor"
                                >
                                  <path d="M12 2a5 5 0 0 0-5 5v3H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8a2 2 0 0 0-2-2h-1V7a5 5 0 0 0-5-5zm-3 5a3 3 0 0 1 6 0v3H9V7z" />
                                </svg>
                                <span>
                                  sycomo.it/portfolio/
                                  {s.cliente
                                    ? s.cliente.toLowerCase().replace(/[^a-z0-9]/g, "-")
                                    : `case-${idx + 1}`}
                                </span>
                              </div>
                              <div className="alb-preview-ping">
                                <span className="alb-ping-pulse" />
                                <span className="alb-ping-label">LIVE</span>
                              </div>
                            </div>

                            <div className="alb-preview-canvas">
                              <div className="alb-preview-hero-art">
                                <h4 className="alb-preview-mini-title">
                                  {s.didascalia.split("·")[0]}
                                </h4>
                                <p className="alb-preview-mini-subtitle">
                                  Architettura rapida, design liquid-glass e zero compromessi.
                                </p>
                                <div className="alb-preview-mock-cta">
                                  <span>{digitalCta}</span>
                                  <span className="alb-cta-arrow">→</span>
                                </div>
                              </div>

                            </div>
                          </div>
                          )
                        ) : (
                          /* Hardware Blueprint / Workstation Chassis */
                          <div className="alb-preview-device alb-preview-device--hardware">
                            <div className="alb-preview-hw-bar">
                              <span className="alb-hw-lab-tag">SYCOMO HARDWARE LAB</span>
                              <span className="alb-hw-build-no">BENCHMARK #0{idx + 1}</span>
                            </div>

                            <div className="alb-preview-hw-blueprint">
                              <div className="alb-hw-grid-lines" aria-hidden="true" />
                              <div className="alb-hw-telemetry">
                                <div className="alb-hw-gauge">
                                  <span className="alb-hw-gauge-val">{hwGaugeVal}</span>
                                  <span className="alb-hw-gauge-lbl">{hwGaugeLbl}</span>
                                </div>
                                <div className="alb-hw-badge-tested">
                                  <span className="alb-hw-tested-dot" />
                                  <span>COLLAUDO 24H: PASS</span>
                                </div>
                              </div>

                              <div className="alb-hw-specs-board">
                                <div className="alb-hw-spec-row">
                                  <span className="alb-hw-spec-name">DISSIPAZIONE:</span>
                                  <span className="alb-hw-spec-item">
                                    {s.specifiche?.[1] || "Pasta Kryonaut + Curve Personalizzate"}
                                  </span>
                                </div>
                                <div className="alb-hw-spec-row">
                                  <span className="alb-hw-spec-name">CABLAGGIO:</span>
                                  <span className="alb-hw-spec-item">Instradamento Invisibile Posteriore</span>
                                </div>
                                <div className="alb-hw-spec-row">
                                  <span className="alb-hw-spec-name">STABILITÀ:</span>
                                  <span className="alb-hw-spec-item">
                                    {s.specifiche?.[3] || "Stress Test Stabilità Memorie OK"}
                                  </span>
                                </div>
                              </div>
                            </div>
                          </div>
                        )}
                      </div>
                    </div>
                  </div>
                </article>
              );
            })}
          </div>

          {/* Frecce sopra la scheda, al centro in altezza: solo il segno.
              Il nome resta nell'aria-label, e il pointerdown non deve
              arrivare al palco, che altrimenti prenderebbe il gesto come
              l'inizio di un trascinamento. */}
          <button
            type="button"
            className="hero-action alb-pin-cta alb-pin-cta--prev"
            onClick={handlePrev}
            onPointerDown={(e) => e.stopPropagation()}
            disabled={activeIndex === 0}
            aria-label="Scheda precedente"
          >
            <span className="hero-action__arrow hero-action__arrow--enter">
              {frecciaAlbum()}
            </span>
            <span className="hero-action__circle" aria-hidden="true" />
            <span className="hero-action__arrow hero-action__arrow--exit">
              {frecciaAlbum()}
            </span>
          </button>

          <button
            type="button"
            className="hero-action alb-pin-cta"
            onClick={handleNext}
            onPointerDown={(e) => e.stopPropagation()}
            disabled={activeIndex === total - 1}
            aria-label="Scheda successiva"
          >
            <span className="hero-action__arrow hero-action__arrow--enter">
              {frecciaAlbum()}
            </span>
            <span className="hero-action__circle" aria-hidden="true" />
            <span className="hero-action__arrow hero-action__arrow--exit">
              {frecciaAlbum()}
            </span>
          </button>
        </div>
      </div>
    </section>
  );
}
