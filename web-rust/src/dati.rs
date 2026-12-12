/* I testi e gli indirizzi del sito. Stanno qui una volta sola, come nel
   file TypeScript che aveva lo stesso compito. */

pub const BASE_PATH: &str = "";

pub const NOME: &str = "Sycomo Digital";

pub const EMAIL: &str = "sycomodigital@gmail.com";

/* Il numero si scrive una volta nella compilazione:
   SYCOMO_WHATSAPP=393351234567 trunk build --release
   Senza numero la voce WhatsApp non compare, invece di portare in giro un
   recapito finto che non va in nessuna casella di chat. */
pub const WHATSAPP: &str = match option_env!("SYCOMO_WHATSAPP") {
    Some(numero) => numero,
    None => "",
};

/* Il messaggio già scritto nella chat: chi apre trova la prima riga pronta
   e non deve inventarsi come cominciare. */
pub const PRIMO_MESSAGGIO: &str = "Ciao! Vi scrivo dal sito, avrei bisogno di";
