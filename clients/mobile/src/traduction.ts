// Textes de la machine ou du serveur affichés tels quels : on les met en français ici aussi,
// car un serveur plus ancien renvoie encore les libellés anglais de la Printer-MIB.
// Tableau repris de `serveur/src/mobile.rs` (ALERTES_FR) : le garder aligné.

const ALERTES_FR: [string, string][] = [
  ["printer cover open", 'capot ouvert'],
  ["front cover open", 'capot avant ouvert'],
  ["rear cover open", 'capot arrière ouvert'],
  ["maintenance cover open", 'capot de maintenance ouvert'],
  ["ink cover open", 'capot des encres ouvert'],
  ["cover open", 'capot ouvert'],
  ["door open", 'porte ouverte'],
  ["printer initializing", 'démarrage de l\'imprimante'],
  ["initializing", 'démarrage en cours'],
  ["ink cartridge missing", 'cartouche absente'],
  ["cartridge missing", 'cartouche absente'],
  ["ink cartridge error", 'erreur de cartouche'],
  ["cartridge error", 'erreur de cartouche'],
  ["ink low", 'encre presque vide'],
  ["ink end", 'cartouche vide'],
  ["ink out", 'cartouche vide'],
  ["ink empty", 'cartouche vide'],
  ["maintenance box near full", 'bac de maintenance presque plein'],
  ["maintenance box full", 'bac de maintenance plein'],
  ["maintenance box missing", 'bac de maintenance absent'],
  ["waste ink", 'bac d\'encre usagée à vérifier'],
  ["media jam", 'bourrage du support'],
  ["paper jam", 'bourrage du support'],
  ["jam", 'bourrage'],
  ["media low", 'fin de rouleau proche'],
  ["paper low", 'fin de rouleau proche'],
  ["media empty", 'support épuisé'],
  ["media out", 'support épuisé'],
  ["paper out", 'support épuisé'],
  ["paper end", 'support épuisé'],
  ["media size", 'format du support incorrect'],
  ["media skew", 'support de travers'],
  ["take-up", 'erreur de l\'enrouleur'],
  ["lever", 'levier du support relevé'],
  ["head cleaning", 'nettoyage des têtes'],
  ["cleaning", 'nettoyage en cours'],
  ["service call", 'appel de maintenance (technicien)'],
  ["service required", 'intervention de maintenance requise'],
  ["maintenance", 'maintenance requise'],
  ["temperature", 'température hors plage'],
  ["warm up", 'chauffe en cours'],
  ["warming", 'chauffe en cours'],
  ["heater", 'erreur de chauffage'],
  ["offline", 'hors ligne'],
  ["paused", 'en pause'],
  ["pause", 'en pause'],
  // Ajouts propres à l'app (relevé de l'S80600) :
  ['panel setting', 'réglage à vérifier sur le panneau'],
];

const DEJA_FR = new Set(ALERTES_FR.map(([, fr]) => fr.toLowerCase()));

const ERREURS = ['error', 'fail', 'erreur', 'échec', 'warning', 'not ready', 'pas prête', 'jam', 'empty', 'out', 'missing', 'open'];

const ORDINAIRES = ['ready', 'printing', 'warm up', 'warming', 'initializing', 'sleep', 'standby', 'power sav', 'energy sav', 'idle', 'online'];

/** Alerte machine en français ; texte d'origine si on ne la connaît pas. */
export function alerteFr(a: string): string {
  const bas = a.toLowerCase();
  // Déjà traduit par le serveur : on ne repasse pas dessus (« capot de maintenance ouvert »
  // contient « maintenance » et deviendrait « maintenance requise »).
  if (DEJA_FR.has(bas)) return a;
  const t = ALERTES_FR.find(([en]) => bas.includes(en));
  return t ? t[1] : a;
}

/** Alerte qui ne dit qu'un état normal (« ready », « printing »…) : on ne l'affiche pas comme un souci. */
export function alerteOrdinaire(a: string): boolean {
  const bas = a.toLowerCase();
  // Une vraie erreur n'est jamais « ordinaire », même si elle contient « ready » ou « printing ».
  if (ERREURS.some((e) => bas.includes(e))) return false;
  return ORDINAIRES.some((o) => bas.includes(o));
}

/** Libellé du modèle : le serveur envoie l'identifiant (epson_sc_s80600). */
export function libelleModele(id: string): string {
  const connus: Record<string, string> = {
    epson_sc_s80600: 'Imprimante éco-solvant grand format',
    mutoh_kona: 'Table de découpe',
    graphtec_fc7000: 'Traceur de découpe',
    roland_versacamm: 'Imprimante-découpeuse',
    canon_imagepress_c750: 'Presse feuille à feuille',
    fiery_g100: 'Presse feuille à feuille',
  };
  if (connus[id]) return connus[id];
  return /^[a-z0-9_]+$/.test(id) ? id.replace(/_/g, ' ') : id;
}

/** Titre ou texte d'événement : traduit la partie anglaise après « : » (anciens serveurs). */
export function evenementFr(s: string): string {
  const m = s.match(/^(.*?)(: )(.+?)(\.?)$/);
  if (!m) return s;
  const fr = alerteFr(m[3]);
  return fr === m[3] ? s : `${m[1]}${m[2]}${fr}${m[4]}`;
}
