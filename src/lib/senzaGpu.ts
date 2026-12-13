/**
 * Versione leggera per chi non ha l'accelerazione hardware.
 *
 * Senza scheda video il browser disegna ogni fotogramma con il processore,
 * e gli effetti del sito che costano poco su una GPU — il vetro smerigliato,
 * la grana in sovrapposizione, le figure che respirano — diventano scatti.
 * Lì conviene una pagina un po' più semplice ma fluida.
 *
 * Lo script gira nell'<head>, prima che la pagina si disegni, e mette la
 * classe `senza-gpu` su <html>. Il CSS e i due componenti che muovono la
 * pagina in JavaScript (lo scorrimento con inerzia e lo sfocato dei
 * kaomoji) leggono quella classe. Chi ha la GPU non vede nessuna differenza.
 *
 * Due prove:
 * 1. WebGL con `failIfMajorPerformanceCaveat`: il browser rifiuta il
 *    contesto se dovrebbe disegnarlo via software. Se WebGL normale c'è e
 *    quello "senza ripieghi" no, il disegno è software. Il nome del
 *    renderer (SwiftShader, llvmpipe, Microsoft Basic Render Driver…)
 *    conferma i casi in cui il browser non rifiuta.
 *    Se WebGL manca del tutto, la GPU non c'è: le versioni recenti di
 *    Chrome ed Edge, con "Usa accelerazione grafica" spento, non offrono
 *    più WebGL via software, e il contesto semplicemente non nasce.
 *    (Chi ha spento WebGL per scelta con la GPU al suo posto è un caso
 *    raro, e per lui la versione leggera resta comunque corretta.)
 * 2. Rete di sicurezza: finita l'intro, si contano i fotogrammi per due
 *    secondi. Se la pagina resta sotto i 20 al secondo — GPU assente,
 *    oppure presente ma troppo debole — si passa comunque alla versione
 *    leggera. Il sipario d'apertura copre lo schermo nei primi istanti,
 *    quindi lo scambio dovuto alla prima prova non si vede.
 *
 * L'esito resta per la sessione, così le pagine successive non rifanno le
 * misure. Si salva solo l'esito "leggera" (o la scelta fatta a mano):
 * un "va tutto bene" dato dalla sola misura dei fotogrammi non si salva,
 * perché quella misura non vede il costo del disegno dei pixel e poteva
 * tenere fuori, per tutta la sessione, proprio chi la GPU non ce l'ha.
 * Per provarla a mano: `?gpu=no` forza la versione leggera, `?gpu=si`
 * la esclude.
 */
const SCRIPT = `(function () {
  var d = document.documentElement;
  /* v2: la prima versione salvava anche i "va tutto bene" sbagliati */
  var CHIAVE = "sycomo-senza-gpu-v2";
  function leggera(motivo) {
    if (d.classList.contains("senza-gpu")) return;
    d.classList.add("senza-gpu");
    d.setAttribute("data-senza-gpu", motivo);
    try { sessionStorage.setItem(CHIAVE, motivo); } catch (e) {}
    window.dispatchEvent(new CustomEvent("sycomo:senza-gpu"));
  }
  try {
    var forza = /[?&]gpu=(no|si)\\b/.exec(location.search);
    if (forza) {
      try { sessionStorage.setItem(CHIAVE, forza[1] === "no" ? "forzata" : "0"); } catch (e) {}
    }
    var salvato = null;
    try { salvato = sessionStorage.getItem(CHIAVE); } catch (e) {}
    if (salvato === "0") return;
    if (salvato) { leggera(salvato); return; }

    var tela = document.createElement("canvas");
    var normale = tela.getContext("webgl") || tela.getContext("experimental-webgl");
    if (normale) {
      var info = normale.getExtension("WEBGL_debug_renderer_info");
      var nome = info ? String(normale.getParameter(info.UNMASKED_RENDERER_WEBGL)) : "";
      var perdi = normale.getExtension("WEBGL_lose_context");
      if (perdi) perdi.loseContext();
      var seconda = document.createElement("canvas");
      var vero = seconda.getContext("webgl", { failIfMajorPerformanceCaveat: true });
      if (vero) {
        var perdi2 = vero.getExtension("WEBGL_lose_context");
        if (perdi2) perdi2.loseContext();
      }
      if (!vero || /swiftshader|llvmpipe|softpipe|basic render|software|lavapipe|warp/i.test(nome)) {
        leggera("rendering-software");
        return;
      }
    } else {
      leggera("webgl-assente");
      return;
    }

    /* Rete di sicurezza: misura dopo il sipario. Il browser rallenta
       apposta i fotogrammi delle finestre non in primo piano e delle
       schede nascoste, anche con la GPU: misurare lì darebbe falsi
       allarmi. Quindi si misura solo a finestra attiva, e servono DUE
       misure lente di fila, sotto i 20 fotogrammi al secondo — una pagina
       solo un po' affaticata, o il risparmio energetico che li ferma a 30,
       non bastano a cambiarle aspetto. */
    var tentativi = 0;
    var lente = 0;
    var misura = function () {
      if (d.classList.contains("senza-gpu")) return;
      if (document.hidden || !document.hasFocus()) {
        if (++tentativi < 10) setTimeout(misura, 3000);
        return;
      }
      var tempi = [];
      var prima = 0;
      var fine = performance.now() + 2000;
      var passo = function (t) {
        if (document.hidden || !document.hasFocus()) {
          if (++tentativi < 10) setTimeout(misura, 3000);
          return;
        }
        if (prima) tempi.push(t - prima);
        prima = t;
        if (t < fine) { requestAnimationFrame(passo); return; }
        tempi.sort(function (a, b) { return a - b; });
        var mediana = tempi[Math.floor(tempi.length / 2)] || 0;
        if (mediana > 50) {
          if (++lente >= 2) leggera("fotogrammi-lenti");
          else setTimeout(misura, 1000);
        }
      };
      requestAnimationFrame(passo);
    };
    var dopoIntro = function () { setTimeout(misura, 1600); };
    if (document.readyState === "complete") dopoIntro();
    else window.addEventListener("load", dopoIntro, { once: true });
  } catch (e) {}
})();`;

export const SCRIPT_SENZA_GPU = SCRIPT;
