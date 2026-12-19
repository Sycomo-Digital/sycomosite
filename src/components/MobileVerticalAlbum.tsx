"use client";

import type { Scatto } from "./Album";

type Props = {
  titolo: [string, string];
  scatti: Scatto[];
};

export default function MobileVerticalAlbum({ titolo, scatti }: Props) {
  const isDigital = titolo[0].toLowerCase().includes("progett");

  const freccia = () => (
    <svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
      <path d="M16.1716 10.9999L10.8076 5.63589L12.2218 4.22168L20 11.9999L12.2218 19.778L10.8076 18.3638L16.1716 12.9999H4V10.9999H16.1716Z" />
    </svg>
  );

  return (
    <section
      id="lavori-mobile"
      className="alb-mobile-view mobile-portfolio alb-vertical-list"
      data-mobile-carousel="true"
      aria-label="Galleria progetti"
    >
      {/* Testata della sezione per viewport mobile */}
      <header className="alb-m-header">
        <h2 className="alb-m-title">
          {titolo[0]}
          <br />
          <span className="alb-m-title-sub">{titolo[1]}</span>
          <span className="alb-dot" aria-hidden="true" />
        </h2>
      </header>

      {/* Lista verticale naturale di schede rettangolari (zero sticky pinning, zero trappole di scroll) */}
      <div className="alb-m-card-list">
        {scatti.map((s, idx) => {
          const cardIsDigital =
            isDigital ||
            Boolean(
              s.categoria?.toLowerCase().includes("web") ||
                s.categoria?.toLowerCase().includes("app") ||
                s.categoria?.toLowerCase().includes("piattaforma")
            );

          const primaryMetric = cardIsDigital ? "" : s.metriche?.[0] || "";
          const metricShort = primaryMetric.split(" ")[0] || "";

          /* Cliccare la scheda apre lo stesso link del pulsante. */
          const apriScheda = (e: React.MouseEvent<HTMLElement>) => {
            if (!s.sito) return;
            if ((e.target as HTMLElement).closest("a, button, input")) return;
            window.open(s.sito, "_blank", "noopener,noreferrer");
          };

          return (
            <article
              key={s.didascalia}
              className={`alb-mobile-card mobile-card alb-card${s.sito ? " alb-card--link" : ""}`}
              data-mobile-card="true"
              onClick={apriScheda}
              onDragStart={(e) => e.preventDefault()}
            >
              {/* Colonna Sinistra (~105-115px): Anteprima visuale / Mockup Liquid-Glass */}
              <div
                className="card-preview card-thumb alb-card-preview alb-thumb"
                data-thumb="true"
              >
                {s.src || s.immagini?.[0] ? (
                  // eslint-disable-next-line @next/next/no-img-element
                  <img
                    src={s.src ?? s.immagini?.[0]}
                    alt={s.alt}
                    className="alb-m-thumb-img"
                    loading="lazy"
                    draggable={false}
                  />
                ) : cardIsDigital ? (
                  <div className="alb-m-mockup alb-m-mockup--digital">
                    <div className="alb-m-mockup-bar">
                      <div className="alb-m-mockup-dots" aria-hidden="true">
                        <span className="alb-m-dot alb-m-dot--red" />
                        <span className="alb-m-dot alb-m-dot--yellow" />
                        <span className="alb-m-dot alb-m-dot--green" />
                      </div>
                      <div className="alb-m-mockup-url">sycomo.it</div>
                    </div>
                    <div className="alb-m-mockup-canvas">
                      <div className="alb-m-mockup-glyph" aria-hidden="true">
                        {idx === 0 ? "⚡" : idx === 1 ? "📱" : idx === 2 ? "🍷" : "✨"}
                      </div>
                    </div>
                  </div>
                ) : (
                  <div className="alb-m-mockup alb-m-mockup--hardware">
                    <div className="alb-m-mockup-bar alb-m-mockup-bar--hw">
                      <div className="alb-m-mockup-dots" aria-hidden="true">
                        <span className="alb-m-dot alb-m-dot--hw" />
                      </div>
                      <div className="alb-m-mockup-url">HW LAB</div>
                    </div>
                    <div className="alb-m-mockup-canvas alb-m-mockup-canvas--hw">
                      <span className="alb-m-mockup-tag">
                        {s.categoria?.split("·")[0]?.trim() || "RIG"}
                      </span>
                      <div className="alb-m-mockup-glyph" aria-hidden="true">
                        {idx === 0 ? "🏎️" : idx === 1 ? "🎬" : idx === 2 ? "📐" : "🔧"}
                      </div>
                      <span className="alb-m-mockup-badge alb-m-mockup-badge--hw">
                        {metricShort || "64°C"}
                      </span>
                    </div>
                  </div>
                )}
              </div>

              {/* Colonna Destra: Informazioni sul progetto e invito all'azione */}
              <div
                className="card-details card-info alb-card-info alb-dettagli"
                data-info="true"
              >
                <div className="alb-m-card-kicker">
                  {!cardIsDigital && (
                    <span className="alb-m-card-cat">
                      {s.categoria?.split("·")[0]?.trim() || "HARDWARE"}
                    </span>
                  )}
                  {s.cliente && (
                    <span className="alb-m-card-client">
                      {cardIsDigital ? "" : " · "}
                      {s.cliente.split("·")[0].trim()}
                    </span>
                  )}
                </div>

                <h3 className="card-title alb-card-titolo" data-title="true">
                  {s.didascalia}
                </h3>

                <p className="alb-m-card-desc">{s.descrizione || s.alt}</p>

                <div className="alb-m-card-footer">
                  {primaryMetric && (
                    <span className="alb-m-card-metric">{primaryMetric}</span>
                  )}

                  {/* Stesso pulsante della scheda desktop, misura da tasca */}
                  {s.sito &&
                    (s.badgeStore ? (
                      <a
                        className="alb-m-card-store"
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
                      className="hero-action alb-m-card-cta"
                      href={s.sito}
                      target="_blank"
                      rel="noopener noreferrer"
                    >
                      <span className="hero-action__text">
                        {s.testoLink ?? "Visita il sito"}
                      </span>
                      <span className="hero-action__circle" aria-hidden="true" />
                      <span className="hero-action__arrow hero-action__arrow--exit">
                        {freccia()}
                      </span>
                    </a>
                    ))}
                </div>
              </div>
            </article>
          );
        })}
      </div>
    </section>
  );
}
