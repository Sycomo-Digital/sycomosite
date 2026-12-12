/* Compila il foglio del sito per la versione Rust.
 *
 * Next costruiva il CSS da sé, passando per PostCSS e Tailwind. Qui la
 * pipeline è la stessa, chiamata a mano: si legge `web-rust/styles-entry.css`
 * (che importa il globals.css originale), e si scrive `web-rust/styles.css`,
 * il file che Trunk copia in `dist/`.
 *
 * Uso: npm run css   (oppure node scripts/build-css.mjs)
 */

import { readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import postcss from "postcss";
import tailwind from "@tailwindcss/postcss";

const radice = path.resolve(import.meta.dirname, "..");
const ingresso = path.join(radice, "web-rust", "styles-entry.css");
const uscita = path.join(radice, "web-rust", "styles.css");

const sorgente = await readFile(ingresso, "utf8");
const risultato = await postcss([tailwind()]).process(sorgente, {
  from: ingresso,
  to: uscita,
});

if (risultato.warnings().length) {
  for (const avviso of risultato.warnings()) {
    console.warn(String(avviso));
  }
}

await writeFile(uscita, risultato.css);
console.log(`CSS scritto in ${path.relative(radice, uscita)} (${risultato.css.length} byte)`);
