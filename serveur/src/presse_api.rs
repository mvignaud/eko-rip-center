//! Routes des presses feuille à feuille : aperçu du travail composé et imposé, contrôle des
//! consignes contre ce que la machine annonce, envoi du PDF en IPP. Le travail vient de la
//! file des travaux (son PDF), le résultat n'est gardé nulle part : chaque demande le
//! recompose.

use super::{Partage, Uuid, dossier, introuvable, lire_travail, machine, refus};
use crate::composition::{self, Plage, Plan};
use crate::feuille::{self, Remplissage, Reglages, Selection};
use crate::imbrication::{PT_PAR_MM, Taille};
use crate::{machines, presse};
use axum::{
    Json,
    extract::{Path as Chemin, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;

/// Feuille de la presse et réglages communs, en millimètres.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct FeuilleDemande {
    pub largeur_mm: f64,
    pub hauteur_mm: f64,
    #[serde(default = "marge_defaut")]
    pub marge_mm: f64,
    #[serde(default)]
    pub fond_perdu_mm: f64,
    #[serde(default)]
    pub gouttiere_mm: f64,
    #[serde(default = "vrai")]
    pub reperes: bool,
}

fn marge_defaut() -> f64 {
    5.0
}

fn vrai() -> bool {
    true
}

impl FeuilleDemande {
    fn reglages(&self) -> Result<Reglages, String> {
        let dans = |v: f64, max: f64| v.is_finite() && (0.0..=max).contains(&v);
        if !(50.0..=1500.0).contains(&self.largeur_mm) || !(50.0..=1500.0).contains(&self.hauteur_mm) || !dans(self.marge_mm, 50.0) || !dans(self.fond_perdu_mm, 20.0) || !dans(self.gouttiere_mm, 50.0) {
            return Err("feuille 50–1500 mm, marge 0–50, fond perdu 0–20, gouttière 0–50".into());
        }
        Ok(Reglages { feuille: feuille::TailleFeuille { largeur: self.largeur_mm * PT_PAR_MM, hauteur: self.hauteur_mm * PT_PAR_MM }, marge: self.marge_mm * PT_PAR_MM, fond_perdu: self.fond_perdu_mm * PT_PAR_MM, gouttiere: self.gouttiere_mm * PT_PAR_MM, reperes: self.reperes })
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum Imposition {
    /// Le PDF composé part tel quel, une page par feuille.
    Aucune,
    Repetition {
        #[serde(default)]
        repetitions: Option<usize>,
    },
    Livret {
        #[serde(default)]
        epaisseur_mm: f64,
    },
    Cahiers {
        pages_par_cahier: usize,
        #[serde(default)]
        epaisseur_mm: f64,
    },
    CouperEmpiler,
    Publipostage {
        donnees: crate::cellules::DonneesVariables,
        #[serde(default)]
        selection: Selection,
        #[serde(default = "une_par_case")]
        remplissage: Remplissage,
    },
}

fn une_par_case() -> Remplissage {
    Remplissage::UneParCase
}

#[derive(Debug, Deserialize)]
pub struct DemandePresse {
    pub travail: Uuid,
    /// Composition d'abord (chapitres, onglets, papiers mixtes), imposition ensuite.
    #[serde(default)]
    pub composition: Option<Plan>,
    pub imposition: Imposition,
    pub feuille: Option<FeuilleDemande>,
    #[serde(default)]
    pub consignes: presse::Consignes,
}

/// Compose puis impose le PDF d'un travail. Rend le PDF et les plages de papier.
pub fn preparer(source: &[u8], d: &DemandePresse) -> Result<(Vec<u8>, Vec<Plage>), String> {
    d.consignes.valide()?;
    let (pdf, plages) = match &d.composition {
        Some(plan) => {
            let c = composition::composer(source, plan)?;
            (c.pdf, c.plages)
        }
        None => (source.to_vec(), vec![]),
    };
    if matches!(d.imposition, Imposition::Aucune) {
        return Ok((pdf, plages));
    }
    if !plages.is_empty() {
        return Err("papiers mixtes : possibles sans imposition seulement".into());
    }
    let r = d.feuille.ok_or("feuille de la presse manquante")?.reglages()?;
    let nb = lopdf::Document::load_mem(&pdf).map_err(|e| format!("PDF illisible : {e}"))?.get_pages().len();
    let page = crate::imbrication::taille_page(&pdf, 1)?;
    let coupe = Taille { largeur: page.largeur - 2.0 * r.fond_perdu, hauteur: page.hauteur - 2.0 * r.fond_perdu };
    if coupe.largeur <= 0.0 || coupe.hauteur <= 0.0 {
        return Err("fond perdu plus grand que la page".into());
    }
    let sortie = match &d.imposition {
        Imposition::Aucune => unreachable!("traité plus haut"),
        Imposition::Repetition { repetitions } => feuille::composer(&pdf, &feuille::repetition(coupe, &r, &(0..nb).collect::<Vec<_>>(), *repetitions)?, &r)?,
        Imposition::Livret { epaisseur_mm } => feuille::composer(&pdf, &feuille::livret(coupe, &r, nb, epaisseur_mm * PT_PAR_MM)?, &r)?,
        Imposition::Cahiers { pages_par_cahier, epaisseur_mm } => feuille::composer(&pdf, &feuille::cahiers(coupe, &r, nb, *pages_par_cahier, epaisseur_mm * PT_PAR_MM)?, &r)?,
        Imposition::CouperEmpiler => feuille::composer(&pdf, &feuille::couper_empiler(coupe, &r, nb)?, &r)?,
        Imposition::Publipostage { donnees, selection, remplissage } => feuille::donnees_variables(&pdf, coupe, &r, donnees, *selection, *remplissage)?,
    };
    Ok((sortie, vec![]))
}

// ── Modèles de travail (imprimantes virtuelles) ──────────────────────────────────────

/// Modèles nommés : feuille, composition, imposition et consignes réglés une fois
/// (« Livret A4 agrafé », « Couverture papier épais »), repris par `"modele": "nom"`.
pub type Modeles = std::collections::BTreeMap<String, serde_json::Value>;

const CLES_MODELE: [&str; 4] = ["feuille", "composition", "imposition", "consignes"];

fn fichier(donnees: &std::path::Path) -> std::path::PathBuf {
    donnees.join("presses.json")
}

pub fn lire_modeles(donnees: &std::path::Path) -> Modeles {
    crate::etat::lire(&fichier(donnees)).ok().flatten().unwrap_or_default()
}

fn nom_valide(n: &str) -> bool {
    (1..=40).contains(&n.chars().count()) && n.chars().all(|c| c.is_alphanumeric() || " _-+".contains(c)) && n.trim() == n
}

/// Un modèle ne garde que des réglages connus, chacun lisible comme à l'envoi.
pub fn verifier_modele(nom: &str, v: &serde_json::Value) -> Result<(), String> {
    if !nom_valide(nom) {
        return Err("nom du modèle : 1 à 40 lettres, chiffres, espaces, - _ +".into());
    }
    let obj = v.as_object().ok_or("un modèle est un objet JSON")?;
    if let Some(k) = obj.keys().find(|k| !CLES_MODELE.contains(&k.as_str())) {
        return Err(format!("réglage « {k} » inconnu (feuille, composition, imposition, consignes)"));
    }
    let lire = |k: &str| obj.get(k).cloned();
    if let Some(x) = lire("feuille") {
        serde_json::from_value::<FeuilleDemande>(x).map_err(|e| format!("feuille : {e}"))?.reglages()?;
    }
    if let Some(x) = lire("composition") {
        serde_json::from_value::<Plan>(x).map_err(|e| format!("composition : {e}"))?;
    }
    if let Some(x) = lire("imposition") {
        serde_json::from_value::<Imposition>(x).map_err(|e| format!("imposition : {e}"))?;
    }
    if let Some(x) = lire("consignes") {
        serde_json::from_value::<presse::Consignes>(x).map_err(|e| format!("consignes : {e}"))?.valide()?;
    }
    Ok(())
}

/// Le modèle sert de base ; les réglages de la demande les remplacent un par un.
pub fn fusionner(modele: &serde_json::Value, demande: &serde_json::Value) -> serde_json::Value {
    let mut sortie = modele.as_object().cloned().unwrap_or_default();
    for (k, v) in demande.as_object().into_iter().flatten().filter(|(k, _)| *k != "modele") {
        sortie.insert(k.clone(), v.clone());
    }
    serde_json::Value::Object(sortie)
}

/// Demande lue du JSON reçu, complétée par son modèle s'il en nomme un.
pub fn demande(donnees: &std::path::Path, v: serde_json::Value) -> Result<DemandePresse, String> {
    let v = match v.get("modele").and_then(|m| m.as_str()) {
        Some(nom) => {
            let modeles = lire_modeles(donnees);
            let base = modeles.get(nom).ok_or(format!("modèle « {nom} » introuvable"))?;
            fusionner(base, &v)
        }
        None => v,
    };
    serde_json::from_value(v).map_err(|e| e.to_string())
}

/// `GET /api/presses/modeles`
/// Une ligne du journal des envois de presse : qui, quand, quoi, et ce qui en est sorti.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Envoi {
    pub le: u64,
    pub machine: String,
    pub travail: Uuid,
    pub nom: String,
    pub pages: usize,
    /// `envoye`, `refuse` (consignes non tenues par la presse) ou `echec` (presse injoignable ou sortie interrompue).
    pub issue: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub detail: Option<String>,
}

const JOURNAL_MAX: usize = 200;

fn fichier_journal(donnees: &std::path::Path) -> std::path::PathBuf {
    donnees.join("presses-journal.json")
}

pub fn lire_journal(donnees: &std::path::Path) -> Vec<Envoi> {
    crate::etat::lire(&fichier_journal(donnees)).ok().flatten().unwrap_or_default()
}

/// Ajoute un envoi au journal, borné aux 200 derniers ; une erreur d'écriture ne fait pas échouer l'envoi.
// Issues du journal des envois (pas des codes d'erreur affichés : constantes pour le scanner de traductions).
const ISSUE_ENVOYE: &str = "envoye";
const ISSUE_REFUSE: &str = "refuse";
const ISSUE_ECHEC: &str = "echec";

fn noter_envoi(donnees: &std::path::Path, e: Envoi) {
    let mut j = lire_journal(donnees);
    j.push(e);
    if j.len() > JOURNAL_MAX {
        j.drain(..j.len() - JOURNAL_MAX);
    }
    let _ = crate::etat::ecrire(&fichier_journal(donnees), &j, false);
}

/// `GET /api/presses/journal?machine=<id>` : les derniers envois, le plus récent d'abord.
pub async fn journal(State(etat): State<Partage>, axum::extract::Query(q): axum::extract::Query<std::collections::HashMap<String, String>>) -> Json<Vec<Envoi>> {
    let mut j = lire_journal(&etat.config.donnees);
    if let Some(m) = q.get("machine") {
        j.retain(|e| &e.machine == m);
    }
    j.reverse();
    Json(j)
}

pub async fn modeles(State(etat): State<Partage>) -> Json<Modeles> {
    Json(lire_modeles(&etat.config.donnees))
}

/// `PUT /api/presses/modeles/{nom}` : crée ou remplace un modèle.
pub async fn enregistrer_modele(State(etat): State<Partage>, Chemin(nom): Chemin<String>, Json(v): Json<serde_json::Value>) -> Response {
    if let Err(e) = verifier_modele(&nom, &v) {
        return refus(StatusCode::BAD_REQUEST, "presse_invalide", Some(e));
    }
    let _verrou = etat.reglages.lock().await;
    let mut tous = lire_modeles(&etat.config.donnees);
    if !tous.contains_key(&nom) && tous.len() >= 50 {
        return refus(StatusCode::BAD_REQUEST, "presse_invalide", Some("50 modèles au plus".into()));
    }
    tous.insert(nom, v);
    match crate::etat::ecrire(&fichier(&etat.config.donnees), &tous, false) {
        Ok(()) => Json(tous).into_response(),
        Err(e) => refus(StatusCode::INTERNAL_SERVER_ERROR, "erreur_interne", Some(e.to_string())),
    }
}

/// `DELETE /api/presses/modeles/{nom}`
pub async fn retirer_modele(State(etat): State<Partage>, Chemin(nom): Chemin<String>) -> Response {
    let _verrou = etat.reglages.lock().await;
    let mut tous = lire_modeles(&etat.config.donnees);
    if tous.remove(&nom).is_none() {
        return introuvable();
    }
    match crate::etat::ecrire(&fichier(&etat.config.donnees), &tous, false) {
        Ok(()) => Json(tous).into_response(),
        Err(e) => refus(StatusCode::INTERNAL_SERVER_ERROR, "erreur_interne", Some(e.to_string())),
    }
}

async fn source(etat: &Partage, d: &DemandePresse) -> Result<Vec<u8>, Response> {
    let donnees = &etat.config.donnees;
    let Some(t) = lire_travail(donnees, d.travail) else { return Err(introuvable()) };
    if t.pages.is_empty() {
        return Err(refus(StatusCode::CONFLICT, "presse_invalide", Some("travail sans page".into())));
    }
    tokio::fs::read(dossier(donnees, d.travail).join(super::Format::Pdf.fichier())).await.map_err(|e| refus(StatusCode::INTERNAL_SERVER_ERROR, "erreur_interne", Some(e.to_string())))
}

async fn composer_en_tache(etat: &Partage, d: DemandePresse) -> Result<(Vec<u8>, Vec<Plage>, presse::Consignes), Response> {
    let pdf = source(etat, &d).await?;
    match tokio::task::spawn_blocking(move || preparer(&pdf, &d).map(|(p, pl)| (p, pl, d.consignes))).await {
        Ok(Ok(x)) => Ok(x),
        Ok(Err(e)) => Err(refus(StatusCode::BAD_REQUEST, "presse_invalide", Some(e))),
        Err(e) => Err(refus(StatusCode::INTERNAL_SERVER_ERROR, "erreur_interne", Some(e.to_string()))),
    }
}

/// `POST /api/presses/apercu` : le PDF composé et imposé, à relire avant d'imprimer.
pub async fn apercu(State(etat): State<Partage>, Json(v): Json<serde_json::Value>) -> Response {
    let d = match demande(&etat.config.donnees, v) {
        Ok(d) => d,
        Err(e) => return refus(StatusCode::BAD_REQUEST, "presse_invalide", Some(e)),
    };
    match composer_en_tache(&etat, d).await {
        Ok((pdf, plages, _)) => {
            let plages = serde_json::to_string(&plages).unwrap_or_default();
            ([(header::CONTENT_TYPE, "application/pdf".to_string()), (header::HeaderName::from_static("x-plages-papier"), plages)], pdf).into_response()
        }
        Err(r) => r,
    }
}

#[allow(clippy::result_large_err)]
fn connexion_ipp(id: &str, etat: &Partage) -> Result<(machines::Machine, String, u16, String), Response> {
    let Some(m) = machine(etat, id) else { return Err(introuvable()) };
    match m.connexion.clone() {
        machines::Connexion::Ipp { hote, port, chemin } => Ok((m, hote, port, chemin)),
        _ => Err(refus(StatusCode::CONFLICT, "presse_sans_ipp", None)),
    }
}

/// `POST /api/presses/controle` : contrôle préalable du PDF d'un travail (`travail`, `feuille`
/// facultative, `livret` : imposition en livret).
pub async fn controle(State(etat): State<Partage>, Json(v): Json<serde_json::Value>) -> Response {
    #[derive(Deserialize)]
    struct Demande {
        travail: Uuid,
        #[serde(default)]
        feuille: Option<FeuilleDemande>,
        #[serde(default)]
        livret: bool,
    }
    let d: Demande = match serde_json::from_value(v) {
        Ok(d) => d,
        Err(e) => return refus(StatusCode::BAD_REQUEST, "presse_invalide", Some(e.to_string())),
    };
    let reglages = match d.feuille.map(|f| f.reglages()).transpose() {
        Ok(r) => r,
        Err(e) => return refus(StatusCode::BAD_REQUEST, "presse_invalide", Some(e)),
    };
    let Some(t) = lire_travail(&etat.config.donnees, d.travail) else { return introuvable() };
    if t.pages.is_empty() {
        return refus(StatusCode::CONFLICT, "presse_invalide", Some("travail sans page".into()));
    }
    let pdf = match tokio::fs::read(dossier(&etat.config.donnees, d.travail).join(super::Format::Pdf.fichier())).await {
        Ok(o) => o,
        Err(e) => return refus(StatusCode::INTERNAL_SERVER_ERROR, "erreur_interne", Some(e.to_string())),
    };
    match tokio::task::spawn_blocking(move || crate::preflight::controler(&pdf, reglages.as_ref(), d.livret)).await {
        Ok(Ok(c)) => {
            let bloquant = c.iter().any(|x| x.niveau == crate::preflight::Niveau::Erreur);
            Json(serde_json::json!({ "constats": c, "bloquant": bloquant })).into_response()
        }
        Ok(Err(e)) => refus(StatusCode::BAD_REQUEST, "presse_invalide", Some(e)),
        Err(e) => refus(StatusCode::INTERNAL_SERVER_ERROR, "erreur_interne", Some(e.to_string())),
    }
}

/// `GET /api/machines/{id}/sonde` : ce que la presse annonce, sans rien imprimer.
pub async fn sonde(State(etat): State<Partage>, Chemin(id): Chemin<String>) -> Response {
    let (_, hote, port, chemin) = match connexion_ipp(&id, &etat) {
        Ok(x) => x,
        Err(r) => return r,
    };
    match tokio::task::spawn_blocking(move || presse::sonder(&hote, port, &chemin)).await {
        Ok(Ok(c)) => Json(c).into_response(),
        Ok(Err(e)) => refus(StatusCode::BAD_GATEWAY, "presse_indisponible", Some(e)),
        Err(e) => refus(StatusCode::INTERNAL_SERVER_ERROR, "erreur_interne", Some(e.to_string())),
    }
}

/// `POST /api/machines/{id}/presse/verifier` : les consignes contre la sonde.
pub async fn verifier(State(etat): State<Partage>, Chemin(id): Chemin<String>, Json(consignes): Json<presse::Consignes>) -> Response {
    let (_, hote, port, chemin) = match connexion_ipp(&id, &etat) {
        Ok(x) => x,
        Err(r) => return r,
    };
    if let Err(e) = consignes.valide() {
        return refus(StatusCode::BAD_REQUEST, "presse_invalide", Some(e));
    }
    match tokio::task::spawn_blocking(move || presse::sonder(&hote, port, &chemin).map(|c| (c.verifier(&consignes), c))).await {
        Ok(Ok((refus_liste, c))) => Json(serde_json::json!({ "refus": refus_liste, "capacites": c })).into_response(),
        Ok(Err(e)) => refus(StatusCode::BAD_GATEWAY, "presse_indisponible", Some(e)),
        Err(e) => refus(StatusCode::INTERNAL_SERVER_ERROR, "erreur_interne", Some(e.to_string())),
    }
}

/// `POST /api/machines/{id}/presse/envoyer` : sonde, contrôle des consignes, puis envoi du
/// PDF composé. Une consigne que la machine n'annonce pas est refusée avant l'envoi.
pub async fn envoyer(State(etat): State<Partage>, Chemin(id): Chemin<String>, Json(v): Json<serde_json::Value>) -> Response {
    let d = match demande(&etat.config.donnees, v) {
        Ok(d) => d,
        Err(e) => return refus(StatusCode::BAD_REQUEST, "presse_invalide", Some(e)),
    };
    let (m, hote, port, chemin) = match connexion_ipp(&id, &etat) {
        Ok(x) => x,
        Err(r) => return r,
    };
    let travail = d.travail;
    let (pdf, plages, consignes) = match composer_en_tache(&etat, d).await {
        Ok(x) => x,
        Err(r) => return r,
    };
    let nom = lire_travail(&etat.config.donnees, travail).map(|t| t.nom).unwrap_or_else(|| "Travail".into());
    let connexion = m.connexion.clone();
    let nom_journal = nom.clone();
    let pages_journal = lopdf::Document::load_mem(&pdf).map(|d| d.get_pages().len()).unwrap_or(0);
    let envoi = move || -> Result<Vec<String>, String> {
        let caps = presse::sonder(&hote, port, &chemin).map_err(|e| format!("indisponible:{e}"))?;
        let mut refus = caps.verifier(&consignes);
        if !plages.is_empty() && !caps.surcharges {
            refus.push("la machine n'accepte pas de papier différent par plage de pages (overrides)".into());
        }
        if !refus.is_empty() {
            return Ok(refus);
        }
        let mut flux = crate::ports::ouvrir_pdf(&connexion, &nom, &consignes, &plages)?;
        std::io::Write::write_all(&mut flux, &pdf).map_err(|e| e.to_string())?;
        flux.finir()?;
        Ok(vec![])
    };
    let donnees = etat.config.donnees.clone();
    let note = |issue: &str, detail: Option<String>| {
        noter_envoi(&donnees, Envoi { le: super::maintenant(), machine: id.clone(), travail, nom: nom_journal.clone(), pages: pages_journal, issue: issue.into(), detail });
    };
    match tokio::task::spawn_blocking(envoi).await {
        Ok(Ok(r)) if r.is_empty() => {
            note(ISSUE_ENVOYE, None);
            Json(serde_json::json!({ "envoye": true })).into_response()
        }
        Ok(Ok(r)) => {
            note(ISSUE_REFUSE, Some(r.join(" ; ")));
            refus(StatusCode::CONFLICT, "presse_refus", Some(r.join(" ; ")))
        }
        Ok(Err(e)) if e.starts_with("indisponible:") => {
            note(ISSUE_ECHEC, Some(e["indisponible:".len()..].to_string()));
            refus(StatusCode::BAD_GATEWAY, "presse_indisponible", Some(e["indisponible:".len()..].to_string()))
        }
        Ok(Err(e)) => {
            note(ISSUE_ECHEC, Some(e.clone()));
            refus(StatusCode::BAD_GATEWAY, "sortie_echouee", Some(e))
        }
        Err(e) => refus(StatusCode::INTERNAL_SERVER_ERROR, "erreur_interne", Some(e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{Document, Object, Stream, dictionary};

    fn pdf(n: usize, l: f64, h: f64) -> Vec<u8> {
        let mut d = Document::with_version("1.5");
        let pages = d.new_object_id();
        let kids: Vec<Object> = (0..n)
            .map(|_| {
                let c = d.add_object(Stream::new(dictionary! {}, b"0 g 1 1 10 10 re f".to_vec()));
                d.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "MediaBox" => vec![0.into(), 0.into(), Object::Real((l * PT_PAR_MM) as f32), Object::Real((h * PT_PAR_MM) as f32)], "Contents" => c, "Resources" => dictionary! {} }).into()
            })
            .collect();
        d.objects.insert(pages, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => n as i64 }));
        let cat = d.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        d.trailer.set("Root", cat);
        let mut v = vec![];
        d.save_to(&mut v).unwrap();
        v
    }

    fn demande(json: serde_json::Value) -> DemandePresse {
        let mut j = json;
        j["travail"] = serde_json::json!("00000000-0000-0000-0000-000000000001");
        serde_json::from_value(j).unwrap()
    }

    fn pages(pdf: &[u8]) -> usize {
        Document::load_mem(pdf).unwrap().get_pages().len()
    }

    #[test]
    fn un_livret_de_8_pages_donne_4_faces() {
        let d = demande(serde_json::json!({ "imposition": { "mode": "livret", "epaisseur_mm": 0.1 }, "feuille": { "largeur_mm": 420.0, "hauteur_mm": 297.0, "marge_mm": 0.0 } }));
        let (sortie, plages) = preparer(&pdf(8, 210.0, 297.0), &d).unwrap();
        assert_eq!((pages(&sortie), plages.len()), (4, 0));
    }

    #[test]
    fn sans_imposition_la_composition_garde_ses_plages_de_papier() {
        let d = demande(serde_json::json!({
            "composition": { "sections": [{ "de": 0, "a": 1 }, { "de": 2, "a": 3, "magasin": "tray-2", "commence_a_droite": true }], "recto_verso": true },
            "imposition": { "mode": "aucune" }
        }));
        let (sortie, plages) = preparer(&pdf(4, 210.0, 297.0), &d).unwrap();
        assert_eq!(pages(&sortie), 4);
        assert_eq!(plages.len(), 1);
        assert_eq!(plages[0].magasin.as_deref(), Some("tray-2"));
    }

    #[test]
    fn papiers_mixtes_et_imposition_se_refusent() {
        let d = demande(serde_json::json!({
            "composition": { "sections": [{ "de": 0, "a": 3, "magasin": "tray-2" }] },
            "imposition": { "mode": "repetition" }, "feuille": { "largeur_mm": 420.0, "hauteur_mm": 297.0 }
        }));
        assert!(preparer(&pdf(4, 210.0, 297.0), &d).unwrap_err().contains("papiers mixtes"));
    }

    #[test]
    fn feuille_manquante_ou_hors_limites_refusee() {
        let sans = demande(serde_json::json!({ "imposition": { "mode": "couper_empiler" } }));
        assert!(preparer(&pdf(2, 100.0, 100.0), &sans).unwrap_err().contains("feuille"));
        let trop = demande(serde_json::json!({ "imposition": { "mode": "couper_empiler" }, "feuille": { "largeur_mm": 5000.0, "hauteur_mm": 297.0 } }));
        assert!(preparer(&pdf(2, 100.0, 100.0), &trop).is_err());
        let copies = demande(serde_json::json!({ "imposition": { "mode": "aucune" }, "consignes": { "copies": 0 } }));
        assert!(preparer(&pdf(1, 100.0, 100.0), &copies).is_err());
    }

    #[test]
    fn publipostage_et_couper_empiler_par_la_demande() {
        let f = serde_json::json!({ "largeur_mm": 297.0, "hauteur_mm": 420.0, "marge_mm": 0.0 });
        let d = demande(serde_json::json!({ "imposition": { "mode": "couper_empiler" }, "feuille": f }));
        // 9 pages A5 sur A3 : 4 poses par feuille → 3 feuilles.
        assert_eq!(pages(&preparer(&pdf(9, 148.0, 210.0), &d).unwrap().0), 3);
        let d = demande(serde_json::json!({
            "imposition": { "mode": "publipostage", "donnees": { "csv": "nom\nA\nB\n", "champs": [{ "colonne": "nom", "x_mm": 5.0, "y_mm": 5.0 }] }, "selection": { "echantillon": 1 }, "remplissage": "une_par_feuille" },
            "feuille": f
        }));
        assert_eq!(pages(&preparer(&pdf(1, 148.0, 210.0), &d).unwrap().0), 1);
    }

    #[test]
    fn un_modele_complete_la_demande_et_la_demande_le_remplace() {
        let dossier = std::env::temp_dir().join(format!("eko-presses-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dossier).unwrap();
        let modele = serde_json::json!({
            "feuille": { "largeur_mm": 420.0, "hauteur_mm": 297.0, "marge_mm": 0.0 },
            "imposition": { "mode": "livret", "epaisseur_mm": 0.1 },
            "consignes": { "copies": 5, "magasin": "tray-2" }
        });
        assert!(verifier_modele("Livret A4 agrafé", &modele).is_ok());
        crate::etat::ecrire(&fichier(&dossier), &Modeles::from([("Livret A4 agrafé".to_string(), modele)]), false).unwrap();
        let d = super::demande(&dossier, serde_json::json!({ "modele": "Livret A4 agrafé", "travail": "00000000-0000-0000-0000-000000000001", "consignes": { "copies": 2 } })).unwrap();
        // Les consignes de la demande remplacent celles du modèle, en bloc ; le reste vient du modèle.
        assert_eq!((d.consignes.copies, d.consignes.magasin.as_deref()), (2, None));
        assert!(matches!(d.imposition, Imposition::Livret { .. }) && d.feuille.is_some());
        assert!(super::demande(&dossier, serde_json::json!({ "modele": "absent", "travail": "00000000-0000-0000-0000-000000000001" })).unwrap_err().contains("introuvable"));
        std::fs::remove_dir_all(&dossier).unwrap();
    }

    #[test]
    fn modeles_refuses_quand_un_reglage_est_inconnu_ou_invalide() {
        assert!(verifier_modele("", &serde_json::json!({})).is_err());
        assert!(verifier_modele("a/b", &serde_json::json!({})).is_err());
        assert!(verifier_modele("ok", &serde_json::json!({ "imprimante": "x" })).unwrap_err().contains("inconnu"));
        assert!(verifier_modele("ok", &serde_json::json!({ "consignes": { "copies": 0 } })).is_err());
        assert!(verifier_modele("ok", &serde_json::json!({ "feuille": { "largeur_mm": 5.0, "hauteur_mm": 5.0 } })).is_err());
        assert!(verifier_modele("ok", &serde_json::json!({ "imposition": { "mode": "inconnu" } })).is_err());
        assert!(verifier_modele("ok", &serde_json::json!({ "consignes": { "copies": 3, "faces": "grand_cote" } })).is_ok());
    }

    #[test]
    fn le_journal_garde_les_200_derniers_envois() {
        let d = std::env::temp_dir().join(format!("eko-journal-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for i in 0..205u64 {
            noter_envoi(&d, Envoi { le: i, machine: "c750".into(), travail: Uuid::nil(), nom: "t".into(), pages: 1, issue: "envoye".into(), detail: None });
        }
        let j = lire_journal(&d);
        assert_eq!(j.len(), JOURNAL_MAX);
        assert_eq!(j[0].le, 5);
        assert_eq!(j.last().unwrap().le, 204);
        let _ = std::fs::remove_dir_all(&d);
    }
}
