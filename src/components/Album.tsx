import { BASE_PATH } from "@/lib/sito";
import HorizontalPinAlbum from "./HorizontalPinAlbum";
import MobileVerticalAlbum from "./MobileVerticalAlbum";

export type Scatto = {
  src: string | null;
  /* Indirizzo del sito vero, quando è online: la scheda si apre da lì,
     con il pulsante o cliccando la scheda stessa. */
  sito?: string;
  /* Testo del pulsante, quando il link non porta a un sito (es. allo store). */
  testoLink?: string;
  /* Badge dello store al posto del pulsante testuale, quando c'è. */
  badgeStore?: string;
  /* Più schermate nella stessa scheda, una sopra l'altra: serve quando il
     prodotto ha due lati, chi prenota e chi gestisce. */
  immagini?: string[];
  didascalia: string;
  alt: string;
  daFare: string;
  cliente?: string;
  categoria?: string;
  anno?: string;
  ruolo?: string;
  metriche?: string[];
  specifiche?: string[];
  descrizione?: string;
  stato?: string;
};

export const SCATTI_HARDWARE: Scatto[] = [
  {
    src: null,
    didascalia: "Per Marco, che ci gioca",
    alt: "Computer da gioco montato per un cliente ad Asti",
    daFare: "la macchina di tre quarti, pannello aperto",
    cliente: "Marco V. · Sim Racing & Competitivo",
    categoria: "PC Gaming Estremo · 1440p & 4K",
    anno: "2024",
    ruolo: "Selezione Componenti, Cablaggio & Undervolt Termico",
    stato: "Consegnato & Operativo",
    metriche: ["64°C Max Sotto Carico", "0 dB Silenzio Idle", "240+ FPS Stabili"],
    specifiche: [
      "Ryzen 7 7800X3D + RTX 4080 Super",
      "Pasta Kryonaut Extreme",
      "Pressione Positiva Antipolvere",
      "Stress Test OCCT 24h Pass",
    ],
    descrizione:
      "Costruito per sessioni competitive e simulatori di guida: zero rumore molesto delle ventole, temperature glaciali anche ad agosto e gestione cavi millimetrica a scomparsa sul retro.",
  },
  {
    src: null,
    didascalia: "Per uno studio di montaggio",
    alt: "Postazione da montaggio video montata per uno studio",
    daFare: "la postazione accesa sulla scrivania",
    cliente: "Atelier Audiovisivo Astigiano",
    categoria: "Workstation Video 6K & Color Grading",
    anno: "2024",
    ruolo: "Architettura RAID NVMe, Tuning RAM & Acustica",
    stato: "In Studio ad Asti",
    metriche: ["Realtime 6K ProRes", "32 TB Ridondanza Raid", "Filtrazione Totale Polvere"],
    specifiche: [
      "64GB DDR5 6000MT/s Low-Latency",
      "Raffreddamento Liquido 360mm",
      "Pannelli Fonoassorbenti 4mm",
      "Calibrazione Profilo DCI-P3",
    ],
    descrizione:
      "Una workstation pensata per montatori e colorist che non possono tollerare interruzioni: esportazioni continue in background e storage ultra-rapido da oltre 7000 MB/s senza surriscaldare.",
  },
  {
    src: null,
    didascalia: "Il primo computer di Sara",
    alt: "Computer da studio montato per una studentessa",
    daFare: "il computer consegnato, pronto all'uso",
    cliente: "Sara M. · Ingegneria & CAD",
    categoria: "Desktop da Studio & Calcolo Tecnico",
    anno: "2024",
    ruolo: "Ottimizzazione Budget & Espandibilità 5+ Anni",
    stato: "Consegnato Chiavi in Mano",
    metriche: ["Miglior Euro/Prestazioni", "< 8s Avvio Windows", "Garanzia Estesa 10 Anni"],
    specifiche: [
      "Alimentatore Gold ATX 3.0",
      "Chassis Compatto High-Airflow",
      "Doppio Backup Automatico",
      "BIOS Ottimizzato su Misura",
    ],
    descrizione:
      "La prima macchina da lavoro seria: selezione calibrata al centesimo per garantire reattività con software di modellazione 3D e calcolo senza spendere soldi in luci inutili o marchi gonfiati.",
  },
  {
    src: null,
    didascalia: "Rimesso a nuovo, non ricomprato",
    alt: "Computer di qualche anno dopo pulizia e sostituzione componenti",
    daFare: "prima e dopo: la ventola piena di polvere e pulita",
    cliente: "Studio Commercialista Locale",
    categoria: "Rigenerazione Termica & Clone NVMe",
    anno: "2024",
    ruolo: "Pulizia Approfondita, Delid & Upgrade SSD",
    stato: "Rigenerato con Garanzia",
    metriche: ["-28°C Abbattimento Termico", "Zero Ronzio Meccanico", "+350% Reattività"],
    specifiche: [
      "Smontaggio Camera Pulita",
      "Pad Termici Nuovi ad Alta Conducibilità",
      "Clonazione Dati 1:1 NVMe M.2",
      "Licenze e Archivi Intatti",
    ],
    descrizione:
      "Dato per spacciato a causa di blocchi e surriscaldamento: ripulito da cima a fondo, nuova pasta termica, SSD moderno e ottimizzazione software. Ora è più veloce di quando è uscito dal negozio.",
  },
];

export const SCATTI_DIGITAL: Scatto[] = [
  {
    src: `${BASE_PATH}/portfolio/studio-fisiomed-asti.webp`,
    sito: "https://physio-studio-online-gzm8xf.freebuff.site/",
    didascalia: "Studio Fisioterapico · Sito & Contatti",
    alt: "Sito per studio medico e fisioterapico ad Asti, con indirizzo e contatti diretti",
    daFare: "screenshot della home su smartphone e portatile",
    cliente: "Studio FisioMed Asti",
    categoria: "Sito Vetrina & Contatti Rapidi",
    anno: "2024",
    ruolo: "Design UI/UX, Sviluppo Fullstack & SEO Locale",
    stato: "In Produzione · Attivo",
    /* Solo ciò che il sito fa, verificabile aprendolo: niente risultati
       in percentuale che non abbiamo misurato. */
    metriche: ["Pensato per il Telefono", "WhatsApp con Messaggio Pronto", "Indirizzo e Orari in Primo Piano"],
    specifiche: [
      "Next.js App Router & React 19",
      "Integrazione WhatsApp Diretta",
      "Hosting Edge Server Europei",
      "Accessibilità WCAG AA",
    ],
    descrizione:
      "Una pagina che dice subito dove siamo, quando siamo aperti e come scriverci: chi arriva dal telefono trova indirizzo, orari e un messaggio WhatsApp già pronto, senza moduli da compilare.",
  },
  {
    src: `${BASE_PATH}/portfolio/dueby.webp`,
    sito: "https://play.google.com/store/apps/details?id=com.dueby.app&pcampaignid=web_share",
    testoLink: "Apri su Google Play",
    badgeStore: `${BASE_PATH}/portfolio/google-play-badge.webp`,
    didascalia: "Dueby · App Mobile Android",
    alt: "Applicazione Android per il tracciamento di scadenze e documenti",
    daFare: "schermate dell'app in mano su telefono vero",
    cliente: "Dueby Document Tracker",
    categoria: "Applicazione Mobile Android",
    anno: "2024",
    ruolo: "Architettura Mobile, UX & Sincronizzazione Cloud",
    stato: "Beta Pubblica · Google Play",
    metriche: ["60 FPS Fluidi", "100% Funzionamento Offline", "Crittografia AES-256"],
    specifiche: [
      "React Native & TypeScript",
      "Motore OCR Locale su Dispositivo",
      "Notifiche Predittive Intelligenti",
      "Zero Cessione Dati a Terzi",
    ],
    descrizione:
      "Tracciamento intelligente di bollette, revisioni auto e documenti di famiglia. Promemoria contestuali prima della scadenza, archivio crittografato sul dispositivo e sincronizzazione sicura.",
  },
  {
    src: `${BASE_PATH}/portfolio/mouse-control-center.webp`,
    sito: "https://ggcorra.github.io/Sycomopse/",
    didascalia: "Mouse Control Center · App per Windows e Linux",
    alt: "Applicazione desktop Mouse Control Center con le impostazioni del sensore del mouse Razer Viper V3 Pro a 1600 DPI",
    daFare: "schermata dell'app con le impostazioni del mouse",
    cliente: "Mouse Control Center",
    categoria: "Applicazione Desktop · Windows & Linux",
    anno: "2026",
    ruolo: "Interfaccia Desktop, Gestione Dispositivi & Aggiornamenti",
    stato: "In Produzione · v2.3.1",
    /* Il sito dichiara questi numeri: si riportano uguali. */
    metriche: ["385 Mouse Supportati", "74 Marche", "Profilo Salvato in Automatico"],
    specifiche: [
      "Sensore da 100 a 44.000 DPI",
      "Polling fino a 8000 Hz secondo il modello",
      "Macro, Autoclicker e Profili",
      "Windows 10/11 a 64 bit e Linux",
    ],
    descrizione:
      "Un pannello solo per il mouse: DPI, polling, tasti rimappati, macro, autoclicker, batteria e tasti magnetici. 385 modelli di 74 marche, con profili salvati in automatico; gratis per Windows e Linux.",
  },
  {
    src: `${BASE_PATH}/portfolio/atelier-nove.webp`,
    sito: "https://atelier-nove-e0slh0.freebuff.site/",
    didascalia: "Atelier Nove · Parrucchiere, Beauty & Make-up",
    alt: "Sito per salone di parrucchiere uomo e donna, beauty e make-up, con foto in primo piano",
    daFare: "schermata della home con la foto del salone",
    cliente: "Atelier Nove — Beauty Salon & Barber Shop",
    categoria: "Sito Vetrina, Listino & Prenotazioni",
    anno: "2026",
    ruolo: "Design UI/UX, Sviluppo & Prenotazioni",
    stato: "Demo Online · Sfogliabile",
    metriche: ["Prenotazione Online", "Listino e Lavori", "Pensato per il Telefono"],
    specifiche: [
      "Design scuro con foto a tutto schermo",
      "Listino e galleria dei lavori",
      "Modulo di prenotazione online",
      "Indirizzo, orari e contatti in primo piano",
    ],
    descrizione:
      "Sito per salone di parrucchiere uomo e donna, beauty e make-up: foto del salone in primo piano, listino, galleria dei lavori e prenotazione online, con orari e contatti subito visibili.",
  },
  {
    src: null,
    immagini: [
      `${BASE_PATH}/portfolio/portale-prenotazioni-servizi.webp`,
      `${BASE_PATH}/portfolio/portale-prenotazioni-agenda.webp`,
    ],
    sito: "https://appuntamenti-widget-3gewfd.freebuff.site/",
    didascalia: "Portale Prenotazioni · Negozi & Servizi",
    alt: "Portale di prenotazioni online, con la scelta del servizio e l'agenda delle prenotazioni del negozio",
    daFare: "le due schermate del portale, lato cliente e lato negozio",
    cliente: "Studio Aurora",
    categoria: "Portale Prenotazioni & Agenda",
    anno: "2024",
    ruolo: "Interfaccia Cliente, Agenda & Aggiornamento in Tempo Reale",
    stato: "In Produzione · Prenotazioni Online",
    metriche: ["Agenda in Tempo Reale", "Servizi Personalizzabili", "Export Prenotazioni CSV"],
    specifiche: [
      "Servizi e Prezzi Configurabili",
      "Calendario Sempre Allineato",
      "Aggiornamento in Tempo Reale",
      "Esportazione delle Prenotazioni",
    ],
    descrizione:
      "Portale di prenotazioni per negozi, personalizzabile con tutti i servizi offerti e in ordine con il calendario, aggiornato in tempo reale.",
  },
];

type Props = {
  titolo?: [string, string];
  scatti?: Scatto[];
};

export default function Album({
  titolo = ["Qualche macchina", "che abbiamo montato"],
  scatti = SCATTI_HARDWARE,
}: Props) {
  return (
    <>
      {/* Vista Desktop (>= 860px): giostra orizzontale a pieno schermo ancorata */}
      <HorizontalPinAlbum titolo={titolo} scatti={scatti} />

      {/* Vista Mobile (< 860px): lista verticale di schede a flusso naturale */}
      <MobileVerticalAlbum titolo={titolo} scatti={scatti} />

      <noscript>
        <div className="sr-only">
          <h2>
            {titolo[0]} {titolo[1]}
          </h2>
          <ul>
            {scatti.map((s, idx) => (
              <li key={s.didascalia}>
                <h3>
                  {idx + 1}. {s.didascalia}
                </h3>
                <p>{s.alt}</p>
                {s.descrizione && <p>{s.descrizione}</p>}
                {s.cliente && <p>Cliente: {s.cliente}</p>}
                {s.categoria && <p>Categoria: {s.categoria}</p>}
                {s.ruolo && <p>Ruolo: {s.ruolo}</p>}
                {s.metriche && <p>Metriche: {s.metriche.join(", ")}</p>}
                {s.specifiche && <p>Specifiche: {s.specifiche.join(", ")}</p>}
              </li>
            ))}
          </ul>
        </div>
      </noscript>
    </>
  );
}
