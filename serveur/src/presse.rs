//! Pilote des presses feuille à feuille en IPP (toner, jet d'encre à plat) : consignes du
//! travail (recto verso, magasin papier, agrafage, livret…) traduites en attributs IPP
//! standard, et sonde de la machine (« Get-Printer-Attributes ») pour savoir ce qu'elle
//! accepte vraiment, sans rien imprimer.
//!
//! Aucun nom propre à une marque ici : ce sont les attributs de la norme IPP (RFC 8011,
//! PWG 5100.x). Les mots-clés de magasin papier, de support et de bac de sortie viennent
//! de la sonde ; le RIP n'en invente aucun. Une consigne que la machine n'annonce pas est
//! refusée avant l'envoi (`Capacites::verifier`).

use serde::{Deserialize, Serialize};

// Étiquettes de valeur IPP (RFC 8010, § 3.5.2).
const ENTIER: u8 = 0x21;
const BOOLEEN: u8 = 0x22;
const ENUM: u8 = 0x23;
const TEXTE: u8 = 0x41;
const NOM: u8 = 0x42;
const MOT_CLE: u8 = 0x44;
const URI: u8 = 0x45;
const CHARSET: u8 = 0x47;
const LANGUE: u8 = 0x48;
const MIME: u8 = 0x49;
const DEBUT_COLLECTION: u8 = 0x34;
const FIN_COLLECTION: u8 = 0x37;

const GROUPE_OPERATION: u8 = 0x01;
const GROUPE_TRAVAIL: u8 = 0x02;
const FIN_ATTRIBUTS: u8 = 0x03;

const OP_PRINT_JOB: u16 = 0x0002;
const OP_GET_PRINTER_ATTRIBUTES: u16 = 0x000B;

/// Valeur d'un attribut IPP, réduite à ce que le RIP lit : un mot (mot-clé, nom, texte,
/// URI, type MIME) ou un entier (entier, énumération, booléen).
#[derive(Clone, Debug, PartialEq)]
pub enum Valeur {
    Mot(String),
    Entier(i32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Attribut {
    pub nom: String,
    pub valeurs: Vec<(u8, Valeur)>,
}

impl Attribut {
    fn mot(nom: &str, etiquette: u8, v: &str) -> Attribut {
        Attribut { nom: nom.into(), valeurs: vec![(etiquette, Valeur::Mot(v.into()))] }
    }

    fn entier(nom: &str, etiquette: u8, v: i32) -> Attribut {
        Attribut { nom: nom.into(), valeurs: vec![(etiquette, Valeur::Entier(v))] }
    }
}

fn ecrire(o: &mut Vec<u8>, a: &Attribut) {
    for (i, (etiquette, v)) in a.valeurs.iter().enumerate() {
        o.push(*etiquette);
        // Les valeurs suivantes d'un même attribut n'ont pas de nom (RFC 8010, § 3.1.5).
        let nom = if i == 0 { a.nom.as_bytes() } else { b"" };
        o.extend((nom.len() as u16).to_be_bytes());
        o.extend(nom);
        match v {
            Valeur::Mot(m) => {
                o.extend((m.len() as u16).to_be_bytes());
                o.extend(m.as_bytes());
            }
            Valeur::Entier(n) if *etiquette == BOOLEEN => {
                o.extend(1u16.to_be_bytes());
                o.push(u8::from(*n != 0));
            }
            Valeur::Entier(n) => {
                o.extend(4u16.to_be_bytes());
                o.extend(n.to_be_bytes());
            }
        }
    }
}

fn en_tete(operation: u16, numero: u32) -> Vec<u8> {
    let mut o = vec![0x01, 0x01];
    o.extend(operation.to_be_bytes());
    o.extend(numero.to_be_bytes());
    o
}

fn groupe_operation(uri: &str, nom_travail: Option<&str>, format: Option<&str>) -> Vec<u8> {
    let mut o = vec![GROUPE_OPERATION];
    ecrire(&mut o, &Attribut::mot("attributes-charset", CHARSET, "utf-8"));
    ecrire(&mut o, &Attribut::mot("attributes-natural-language", LANGUE, "fr"));
    ecrire(&mut o, &Attribut::mot("printer-uri", URI, uri));
    ecrire(&mut o, &Attribut::mot("requesting-user-name", NOM, "eko-rip"));
    if let Some(n) = nom_travail {
        ecrire(&mut o, &Attribut::mot("job-name", NOM, &n.chars().take(255).collect::<String>()));
    }
    if let Some(f) = format {
        ecrire(&mut o, &Attribut::mot("document-format", MIME, f));
    }
    o
}

// ── Consignes du travail ─────────────────────────────────────────────────────────────

/// Impression recto verso : sens du retournement de la feuille.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Faces {
    #[default]
    Recto,
    /// Reliure sur le grand côté (livre, brochure).
    GrandCote,
    /// Reliure sur le petit côté (calendrier, bloc-notes).
    PetitCote,
}

/// Finitions standard (valeurs d'énumération `finishings`, RFC 8011 / PWG 5100.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Finition {
    Agrafe,
    AgrafeHautGauche,
    AgrafeBasGauche,
    AgrafeHautDroite,
    AgrafeBasDroite,
    DoubleAgrafeGauche,
    DoubleAgrafeHaut,
    DoubleAgrafeDroite,
    Perforation,
    /// Piqûre à cheval (livret agrafé au pli).
    Piqure,
    /// Livret complet : pli et piqûre par la machine.
    Livret,
    Pliage,
    /// Coupe de tranche.
    Rognage,
}

impl Finition {
    pub fn valeur(self) -> i32 {
        match self {
            Finition::Agrafe => 4,
            Finition::Perforation => 5,
            Finition::Piqure => 8,
            Finition::Pliage => 10,
            Finition::Rognage => 11,
            Finition::Livret => 13,
            Finition::AgrafeHautGauche => 20,
            Finition::AgrafeBasGauche => 21,
            Finition::AgrafeHautDroite => 22,
            Finition::AgrafeBasDroite => 23,
            Finition::DoubleAgrafeGauche => 28,
            Finition::DoubleAgrafeHaut => 29,
            Finition::DoubleAgrafeDroite => 30,
        }
    }
}

/// Ce que l'opérateur demande pour un travail ; chaque champ vide laisse la machine décider.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Consignes {
    #[serde(default = "un")]
    pub copies: u32,
    #[serde(default)]
    pub faces: Faces,
    /// Format de feuille, nom PWG autodescriptif (`iso_a3_297x420mm`, `na_letter_8.5x11in`).
    #[serde(default)]
    pub format: Option<String>,
    /// Magasin papier (mot-clé `media-source` annoncé par la machine : magasin, tiroir,
    /// magasin grande capacité…).
    #[serde(default)]
    pub magasin: Option<String>,
    /// Type de support (mot-clé `media-type` annoncé par la machine).
    #[serde(default)]
    pub support: Option<String>,
    #[serde(default)]
    pub finitions: Vec<Finition>,
    /// Bac de sortie (mot-clé `output-bin` annoncé par la machine).
    #[serde(default)]
    pub sortie: Option<String>,
    /// Copies assemblées (jeu après jeu) plutôt que page après page.
    #[serde(default = "vrai")]
    pub assembler: bool,
}

impl Default for Consignes {
    fn default() -> Self {
        Consignes { copies: 1, faces: Faces::Recto, format: None, magasin: None, support: None, finitions: vec![], sortie: None, assembler: true }
    }
}

fn un() -> u32 {
    1
}

fn vrai() -> bool {
    true
}

fn mot_valide(m: &str) -> bool {
    (1..=255).contains(&m.len()) && m.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

impl Consignes {
    pub fn valide(&self) -> Result<(), String> {
        if !(1..=9999).contains(&self.copies) {
            return Err("nombre de copies entre 1 et 9999".into());
        }
        for (nom, v) in [("format", &self.format), ("magasin", &self.magasin), ("support", &self.support), ("sortie", &self.sortie)] {
            if v.as_deref().is_some_and(|m| !mot_valide(m)) {
                return Err(format!("{nom} : mot-clé invalide"));
            }
        }
        Ok(())
    }

    /// Attributs de travail IPP (groupe « job template »), dans un ordre stable.
    pub fn attributs(&self) -> Vec<Attribut> {
        let mut a = vec![Attribut::entier("copies", ENTIER, self.copies as i32)];
        let faces = match self.faces {
            Faces::Recto => "one-sided",
            Faces::GrandCote => "two-sided-long-edge",
            Faces::PetitCote => "two-sided-short-edge",
        };
        a.push(Attribut::mot("sides", MOT_CLE, faces));
        a.push(Attribut::mot("multiple-document-handling", MOT_CLE, if self.assembler { "separate-documents-collated-copies" } else { "separate-documents-uncollated-copies" }));
        if let Some(f) = &self.format {
            a.push(Attribut::mot("media", MOT_CLE, f));
        }
        if let Some(m) = &self.magasin {
            a.push(Attribut::mot("media-source", MOT_CLE, m));
        }
        if let Some(t) = &self.support {
            a.push(Attribut::mot("media-type", MOT_CLE, t));
        }
        if let Some(s) = &self.sortie {
            a.push(Attribut::mot("output-bin", MOT_CLE, s));
        }
        if !self.finitions.is_empty() {
            a.push(Attribut { nom: "finishings".into(), valeurs: self.finitions.iter().map(|f| (ENUM, Valeur::Entier(f.valeur()))).collect() });
        }
        a
    }
}

/// Requête IPP Print-Job d'un PDF avec ses consignes.
#[cfg(test)]
pub fn requete_print_job(uri: &str, nom: &str, c: &Consignes) -> Vec<u8> {
    requete_print_job_avec(uri, nom, c, &[])
}

fn collection(o: &mut Vec<u8>, nom: Option<&str>) {
    o.push(DEBUT_COLLECTION);
    let n = nom.unwrap_or("").as_bytes();
    o.extend((n.len() as u16).to_be_bytes());
    o.extend(n);
    o.extend(0u16.to_be_bytes());
}

fn membre(o: &mut Vec<u8>, nom: &str) {
    o.push(0x4a);
    o.extend(0u16.to_be_bytes());
    o.extend((nom.len() as u16).to_be_bytes());
    o.extend(nom.as_bytes());
}

fn fin_collection(o: &mut Vec<u8>) {
    o.extend([FIN_COLLECTION, 0, 0, 0, 0]);
}

/// Attribut `overrides` (PWG 5100.6) : un autre papier pour une plage de pages, sans
/// couper le travail en deux.
pub fn surcharges(plages: &[crate::composition::Plage]) -> Vec<u8> {
    let mut o = vec![];
    for (i, p) in plages.iter().enumerate() {
        collection(&mut o, (i == 0).then_some("overrides"));
        membre(&mut o, "pages");
        o.push(0x33);
        o.extend(0u16.to_be_bytes());
        o.extend(8u16.to_be_bytes());
        o.extend((p.de as i32).to_be_bytes());
        o.extend((p.a as i32).to_be_bytes());
        if let Some(f) = &p.format {
            membre(&mut o, "media");
            ecrire(&mut o, &Attribut { nom: String::new(), valeurs: vec![(MOT_CLE, Valeur::Mot(f.clone()))] });
        }
        if let Some(m) = &p.magasin {
            membre(&mut o, "media-col");
            collection(&mut o, None);
            membre(&mut o, "media-source");
            ecrire(&mut o, &Attribut { nom: String::new(), valeurs: vec![(MOT_CLE, Valeur::Mot(m.clone()))] });
            fin_collection(&mut o);
        }
        fin_collection(&mut o);
    }
    o
}

/// Print-Job avec papiers différents par plage de pages (`overrides`).
pub fn requete_print_job_avec(uri: &str, nom: &str, c: &Consignes, plages: &[crate::composition::Plage]) -> Vec<u8> {
    let mut o = en_tete(OP_PRINT_JOB, 1);
    o.extend(groupe_operation(uri, Some(nom), Some("application/pdf")));
    o.push(GROUPE_TRAVAIL);
    for a in c.attributs() {
        ecrire(&mut o, &a);
    }
    o.extend(surcharges(plages));
    o.push(FIN_ATTRIBUTS);
    o
}

// ── Sonde de la machine ──────────────────────────────────────────────────────────────

/// Attributs demandés à la machine.
const DEMANDES: &[&str] = &[
    "printer-make-and-model",
    "printer-state",
    "printer-state-reasons",
    "document-format-supported",
    "media-supported",
    "media-source-supported",
    "media-type-supported",
    "finishings-supported",
    "sides-supported",
    "output-bin-supported",
    "copies-supported",
    "overrides-supported",
    "marker-names",
    "marker-levels",
];

/// Requête IPP Get-Printer-Attributes.
pub fn requete_sonde(uri: &str) -> Vec<u8> {
    let mut o = en_tete(OP_GET_PRINTER_ATTRIBUTES, 1);
    o.extend(groupe_operation(uri, None, None));
    ecrire(&mut o, &Attribut { nom: "requested-attributes".into(), valeurs: DEMANDES.iter().map(|d| (MOT_CLE, Valeur::Mot((*d).into()))).collect() });
    o.push(FIN_ATTRIBUTS);
    o
}

/// Réponse IPP lue : code de statut et attributs (collections ignorées).
#[derive(Debug, PartialEq)]
pub struct Reponse {
    pub statut: u16,
    pub attributs: Vec<Attribut>,
}

/// Lit une réponse IPP. Tout dépassement de longueur est une erreur, jamais un panic :
/// la réponse vient du réseau.
pub fn decoder(o: &[u8]) -> Result<Reponse, String> {
    let illisible = || "réponse IPP illisible".to_string();
    if o.len() < 8 {
        return Err(illisible());
    }
    let statut = u16::from_be_bytes([o[2], o[3]]);
    let mut i = 8;
    let mut attributs: Vec<Attribut> = vec![];
    let mut profondeur = 0usize;
    let u16_a = |i: usize| o.get(i..i + 2).map(|b| u16::from_be_bytes([b[0], b[1]]) as usize);
    while i < o.len() {
        let etiquette = o[i];
        i += 1;
        if etiquette == FIN_ATTRIBUTS {
            break;
        }
        if etiquette < 0x10 {
            // Début de groupe (0x01 à 0x0F).
            continue;
        }
        let ln = u16_a(i).ok_or_else(illisible)?;
        let nom = o.get(i + 2..i + 2 + ln).ok_or_else(illisible)?;
        i += 2 + ln;
        let lv = u16_a(i).ok_or_else(illisible)?;
        let valeur = o.get(i + 2..i + 2 + lv).ok_or_else(illisible)?;
        i += 2 + lv;
        match etiquette {
            DEBUT_COLLECTION => {
                profondeur += 1;
                continue;
            }
            FIN_COLLECTION => {
                profondeur = profondeur.saturating_sub(1);
                continue;
            }
            _ if profondeur > 0 => continue,
            _ => {}
        }
        let v = match etiquette {
            ENTIER | ENUM if valeur.len() == 4 => Valeur::Entier(i32::from_be_bytes([valeur[0], valeur[1], valeur[2], valeur[3]])),
            BOOLEEN if valeur.len() == 1 => Valeur::Entier(i32::from(valeur[0])),
            TEXTE | NOM | MOT_CLE | URI | CHARSET | LANGUE | MIME | 0x43 | 0x46 => Valeur::Mot(String::from_utf8_lossy(valeur).into_owned()),
            // Date, résolution, intervalle, texte avec langue… : sans intérêt pour le RIP.
            _ => continue,
        };
        if nom.is_empty() {
            attributs.last_mut().ok_or_else(illisible)?.valeurs.push((etiquette, v));
        } else {
            attributs.push(Attribut { nom: String::from_utf8_lossy(nom).into_owned(), valeurs: vec![(etiquette, v)] });
        }
    }
    Ok(Reponse { statut, attributs })
}

/// Ce que la machine annonce, tel qu'il sert à l'écran et au contrôle des consignes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Capacites {
    pub modele: String,
    /// 3 repos, 4 en cours, 5 arrêtée (`printer-state`).
    pub etat: Option<i32>,
    pub raisons: Vec<String>,
    pub formats_document: Vec<String>,
    pub formats_papier: Vec<String>,
    pub magasins: Vec<String>,
    pub supports: Vec<String>,
    pub finitions: Vec<i32>,
    pub faces: Vec<String>,
    pub sorties: Vec<String>,
    /// La machine annonce `overrides-supported` : un autre papier par plage de pages dans le même travail.
    #[serde(default)]
    pub surcharges: bool,
    /// Consommables : nom et niveau en %, quand la machine les donne (-1, -2, -3 : inconnu).
    pub consommables: Vec<(String, i32)>,
}

impl Capacites {
    pub fn depuis(r: &Reponse) -> Result<Capacites, String> {
        if r.statut >= 0x0100 {
            return Err(format!("la machine refuse la sonde (IPP {:#06x})", r.statut));
        }
        let mots = |nom: &str| -> Vec<String> {
            r.attributs.iter().filter(|a| a.nom == nom).flat_map(|a| &a.valeurs).filter_map(|(_, v)| if let Valeur::Mot(m) = v { Some(m.clone()) } else { None }).collect()
        };
        let entiers = |nom: &str| -> Vec<i32> {
            r.attributs.iter().filter(|a| a.nom == nom).flat_map(|a| &a.valeurs).filter_map(|(_, v)| if let Valeur::Entier(n) = v { Some(*n) } else { None }).collect()
        };
        Ok(Capacites {
            modele: mots("printer-make-and-model").into_iter().next().unwrap_or_default(),
            etat: entiers("printer-state").first().copied(),
            raisons: mots("printer-state-reasons"),
            formats_document: mots("document-format-supported"),
            formats_papier: mots("media-supported"),
            magasins: mots("media-source-supported"),
            supports: mots("media-type-supported"),
            finitions: entiers("finishings-supported"),
            faces: mots("sides-supported"),
            sorties: mots("output-bin-supported"),
            surcharges: !mots("overrides-supported").is_empty(),
            consommables: mots("marker-names").into_iter().zip(entiers("marker-levels")).collect(),
        })
    }

    /// Consignes que la machine n'annonce pas : liste vide = on peut envoyer. Une rubrique
    /// que la machine ne détaille pas (liste vide) n'est pas contrôlée.
    pub fn verifier(&self, c: &Consignes) -> Vec<String> {
        let mut refus = vec![];
        let mut controle = |nom: &str, voulu: Option<&String>, annonce: &[String]| {
            if let Some(v) = voulu.filter(|v| !annonce.is_empty() && !annonce.contains(v)) {
                refus.push(format!("{nom} « {v} » absent de la machine (annoncés : {})", annonce.join(", ")));
            }
        };
        controle("format", c.format.as_ref(), &self.formats_papier);
        controle("magasin", c.magasin.as_ref(), &self.magasins);
        controle("support", c.support.as_ref(), &self.supports);
        controle("bac de sortie", c.sortie.as_ref(), &self.sorties);
        if !self.formats_document.is_empty() && !self.formats_document.iter().any(|f| f == "application/pdf") {
            refus.push("la machine n'accepte pas le PDF directement".into());
        }
        let face = match c.faces {
            Faces::Recto => "one-sided",
            Faces::GrandCote => "two-sided-long-edge",
            Faces::PetitCote => "two-sided-short-edge",
        };
        if !self.faces.is_empty() && !self.faces.iter().any(|f| f == face) {
            refus.push(format!("recto verso « {face} » non annoncé"));
        }
        for f in &c.finitions {
            if !self.finitions.is_empty() && !self.finitions.contains(&f.valeur()) {
                refus.push(format!("finition {f:?} non annoncée par la machine"));
            }
        }
        refus
    }
}

/// Sonde une machine IPP : ce qu'elle annonce, sans rien imprimer.
pub fn sonder(hote: &str, port: u16, chemin: &str) -> Result<Capacites, String> {
    let uri = crate::ports::uri_ipp(hote, port, chemin);
    let corps = crate::ports::echange_ipp(hote, port, chemin, &requete_sonde(&uri))?;
    Capacites::depuis(&decoder(&corps)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Réponse IPP d'essai : groupe imprimante avec les attributs donnés.
    fn reponse(statut: u16, attributs: &[Attribut]) -> Vec<u8> {
        let mut o = en_tete(statut, 1);
        o.push(GROUPE_OPERATION);
        ecrire(&mut o, &Attribut::mot("attributes-charset", CHARSET, "utf-8"));
        o.push(0x04);
        for a in attributs {
            ecrire(&mut o, a);
        }
        o.push(FIN_ATTRIBUTS);
        o
    }

    fn mots(nom: &str, v: &[&str]) -> Attribut {
        Attribut { nom: nom.into(), valeurs: v.iter().map(|m| (MOT_CLE, Valeur::Mot((*m).into()))).collect() }
    }

    fn presse() -> Vec<u8> {
        reponse(
            0,
            &[
                Attribut::mot("printer-make-and-model", TEXTE, "Presse d'essai"),
                Attribut::entier("printer-state", ENUM, 3),
                mots("document-format-supported", &["application/pdf", "application/postscript"]),
                mots("media-supported", &["iso_a3_297x420mm", "iso_a4_210x297mm", "iso_sra3_320x450mm"]),
                mots("media-source-supported", &["tray-1", "tray-2", "deck-1"]),
                mots("sides-supported", &["one-sided", "two-sided-long-edge", "two-sided-short-edge"]),
                Attribut { nom: "finishings-supported".into(), valeurs: [3, 4, 8, 13].map(|n| (ENUM, Valeur::Entier(n))).to_vec() },
                mots("marker-names", &["toner-k", "toner-c"]),
                Attribut { nom: "marker-levels".into(), valeurs: [80, 12].map(|n| (ENTIER, Valeur::Entier(n))).to_vec() },
            ],
        )
    }

    #[test]
    fn la_sonde_demande_les_attributs_utiles() {
        let r = requete_sonde("ipp://h:631/ipp/print");
        assert_eq!(&r[2..4], &[0x00, 0x0B]);
        assert_eq!(r.last(), Some(&FIN_ATTRIBUTS));
        let s = String::from_utf8_lossy(&r);
        assert!(s.contains("requested-attributes") && s.contains("media-source-supported") && s.contains("finishings-supported"));
    }

    #[test]
    fn decoder_lit_la_reponse_d_une_machine() {
        let c = Capacites::depuis(&decoder(&presse()).unwrap()).unwrap();
        assert_eq!(c.modele, "Presse d'essai");
        assert_eq!(c.etat, Some(3));
        assert_eq!(c.magasins, vec!["tray-1", "tray-2", "deck-1"]);
        assert_eq!(c.finitions, vec![3, 4, 8, 13]);
        assert_eq!(c.consommables, vec![("toner-k".to_string(), 80), ("toner-c".to_string(), 12)]);
    }

    #[test]
    fn decoder_passe_les_collections_et_refuse_les_reponses_tronquees() {
        // media-col-database : une collection avec ses membres, entre deux attributs lisibles.
        let mut o = en_tete(0, 1);
        o.push(0x04);
        ecrire(&mut o, &Attribut::mot("printer-make-and-model", TEXTE, "X"));
        o.extend([DEBUT_COLLECTION, 0, 18]);
        o.extend(b"media-col-database");
        o.extend([0, 0]);
        // Membre « media-size » (nom 0x4a), valeur entière, fin de collection.
        o.extend([0x4a, 0, 0, 0, 10]);
        o.extend(b"media-size");
        o.extend([ENTIER, 0, 0, 0, 4, 0, 0, 0, 7]);
        o.extend([FIN_COLLECTION, 0, 0, 0, 0]);
        ecrire(&mut o, &Attribut::mot("printer-info", TEXTE, "apres"));
        o.push(FIN_ATTRIBUTS);
        let r = decoder(&o).unwrap();
        assert_eq!(r.attributs.iter().map(|a| a.nom.as_str()).collect::<Vec<_>>(), vec!["printer-make-and-model", "printer-info"]);
        for n in 0..o.len() - 1 {
            // Aucune troncature ne doit paniquer.
            let _ = decoder(&o[..n]);
        }
        assert!(decoder(&o[..5]).is_err());
    }

    #[test]
    fn un_refus_de_la_machine_est_nomme() {
        let o = reponse(0x0406, &[]);
        let e = Capacites::depuis(&decoder(&o).unwrap()).unwrap_err();
        assert!(e.contains("0x0406"), "{e}");
    }

    #[test]
    fn les_consignes_deviennent_des_attributs_ipp() {
        let c = Consignes { copies: 3, faces: Faces::GrandCote, format: Some("iso_a3_297x420mm".into()), magasin: Some("deck-1".into()), finitions: vec![Finition::Piqure, Finition::Rognage], ..Default::default() };
        let a = c.attributs();
        let nom = |n: &str| a.iter().find(|x| x.nom == n).unwrap_or_else(|| panic!("{n}"));
        assert_eq!(nom("copies").valeurs, vec![(ENTIER, Valeur::Entier(3))]);
        assert_eq!(nom("sides").valeurs, vec![(MOT_CLE, Valeur::Mot("two-sided-long-edge".into()))]);
        assert_eq!(nom("media-source").valeurs, vec![(MOT_CLE, Valeur::Mot("deck-1".into()))]);
        assert_eq!(nom("finishings").valeurs, vec![(ENUM, Valeur::Entier(8)), (ENUM, Valeur::Entier(11))]);
        // Sans magasin ni format, la machine décide.
        let vide = Consignes { copies: 1, ..Default::default() }.attributs();
        assert!(vide.iter().all(|x| x.nom != "media-source" && x.nom != "media" && x.nom != "finishings"));
        // Les valeurs suivantes d'un attribut sont écrites sans nom, lisibles à la relecture.
        let r = requete_print_job("ipp://h:631/p", "Livret", &c);
        assert_eq!(&r[2..4], &[0x00, 0x02]);
        let corps = decoder(&r).unwrap();
        let fin = corps.attributs.iter().find(|x| x.nom == "finishings").unwrap();
        assert_eq!(fin.valeurs.len(), 2);
        assert!(corps.attributs.iter().any(|x| x.nom == "document-format" && x.valeurs[0].1 == Valeur::Mot("application/pdf".into())));
    }

    #[test]
    fn verifier_refuse_ce_que_la_machine_n_annonce_pas() {
        let caps = Capacites::depuis(&decoder(&presse()).unwrap()).unwrap();
        let bon = Consignes { magasin: Some("deck-1".into()), format: Some("iso_a4_210x297mm".into()), finitions: vec![Finition::Piqure], faces: Faces::PetitCote, ..Default::default() };
        assert_eq!(caps.verifier(&bon), Vec::<String>::new());
        let mauvais = Consignes { magasin: Some("tray-9".into()), format: Some("iso_a0_841x1189mm".into()), finitions: vec![Finition::Perforation], ..Default::default() };
        let refus = caps.verifier(&mauvais);
        assert_eq!(refus.len(), 3, "{refus:?}");
        // Une rubrique que la machine ne détaille pas n'est pas contrôlée.
        assert!(Capacites::default().verifier(&mauvais).is_empty());
        assert!(caps.verifier(&Consignes { sortie: Some("bac-x".into()), ..Default::default() }).is_empty(), "bacs de sortie non annoncés : pas de contrôle");
    }

    #[test]
    fn valide_borne_les_copies_et_les_mots_cles() {
        assert!(Consignes { copies: 0, ..Default::default() }.valide().is_err());
        assert!(Consignes { copies: 10_000, ..Default::default() }.valide().is_err());
        assert!(Consignes { copies: 1, magasin: Some("a b".into()), ..Default::default() }.valide().is_err());
        assert!(Consignes { copies: 1, format: Some("iso_a3_297x420mm".into()), ..Default::default() }.valide().is_ok());
    }

    #[test]
    fn sonder_et_envoyer_un_pdf_a_une_machine_d_essai() {
        use std::io::Write;
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = ecoute.local_addr().unwrap().port();
        let fil = std::thread::spawn(move || {
            let mut vus = vec![];
            // Sonde, puis impression : deux connexions.
            for k in 0..2 {
                let (mut f, _) = ecoute.accept().unwrap();
                let (_, corps) = crate::ports::tests::lire_requete(&mut f);
                let ipp = if k == 0 { presse() } else { reponse(0, &[]) };
                write!(f, "HTTP/1.1 200 OK\r\nContent-Type: application/ipp\r\nContent-Length: {}\r\n\r\n", ipp.len()).unwrap();
                f.write_all(&ipp).unwrap();
                vus.push(corps);
            }
            vus
        });
        let caps = sonder("127.0.0.1", port, "/ipp/print").unwrap();
        assert_eq!(caps.magasins.len(), 3);
        let c = crate::machines::Connexion::Ipp { hote: "127.0.0.1".into(), port, chemin: "/ipp/print".into() };
        let consignes = Consignes { magasin: Some("deck-1".into()), ..Default::default() };
        assert!(caps.verifier(&consignes).is_empty());
        let mut f = crate::ports::ouvrir_pdf(&c, "Catalogue", &consignes, &[]).unwrap();
        f.write_all(b"%PDF-1.7 essai").unwrap();
        f.finir().unwrap();
        let vus = fil.join().unwrap();
        assert_eq!(&vus[0][2..4], &[0x00, 0x0B]);
        assert_eq!(&vus[1][2..4], &[0x00, 0x02]);
        assert!(vus[1].ends_with(b"%PDF-1.7 essai"));
        // Pas d'IPP : refus net, sans réseau.
        let brut = crate::machines::Connexion::Reseau { hote: "127.0.0.1".into(), port: 9100 };
        assert!(crate::ports::ouvrir_pdf(&brut, "x", &consignes, &[]).is_err());
    }

    #[test]
    fn surcharges_ecrivent_une_collection_par_plage_et_se_relisent() {
        use crate::composition::Plage;
        let plages = [
            Plage { de: 1, a: 4, magasin: Some("deck-1".into()), format: None },
            Plage { de: 9, a: 12, magasin: None, format: Some("iso_a3_297x420mm".into()) },
        ];
        let c = Consignes::default();
        let r = requete_print_job_avec("ipp://h:631/p", "Livre", &c, &plages);
        // La requête reste lisible par le décodeur (collections passées) et finit bien.
        let lu = decoder(&r).unwrap();
        assert!(lu.attributs.iter().any(|a| a.nom == "copies"));
        assert_eq!(r.last(), Some(&FIN_ATTRIBUTS));
        let s = surcharges(&plages);
        assert!(s.iter().filter(|b| **b == DEBUT_COLLECTION).count() >= 3);
        let texte = String::from_utf8_lossy(&s);
        assert!(texte.contains("overrides") && texte.contains("media-col") && texte.contains("media-source") && texte.contains("deck-1") && texte.contains("iso_a3_297x420mm"));
        // Le nom `overrides` n'apparaît qu'une fois : la seconde collection est une valeur de plus.
        assert_eq!(texte.matches("overrides").count(), 1);
        assert!(surcharges(&[]).is_empty());
    }
}
