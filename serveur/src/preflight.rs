//! Contrôle préalable (« préflight ») d'un PDF avant imposition pour une presse feuille à
//! feuille : lisible, formats des pages, rotation, fond perdu, tient sur la feuille, pages
//! blanches à ajouter pour un livret. Rend des constats ; rien n'est modifié.

use crate::feuille::{Reglages, capacite};
use crate::imbrication::{PT_PAR_MM, Taille, tailles_pages};
use lopdf::{Document, Object};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Niveau {
    Erreur,
    Avertissement,
    Info,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Constat {
    pub niveau: Niveau,
    /// Code stable pour l'écran ; le texte est en français.
    pub code: &'static str,
    pub message: String,
    /// Pages concernées (à partir de 1), vide : tout le document.
    pub pages: Vec<usize>,
}

fn constat(niveau: Niveau, code: &'static str, message: String, pages: Vec<usize>) -> Constat {
    Constat { niveau, code, message, pages }
}

fn mm(v: f64) -> f64 {
    (v / PT_PAR_MM * 10.0).round() / 10.0
}

/// `livret` : le travail sera imposé en livret (ou en cahiers) : la parité des pages compte.
pub fn controler(pdf: &[u8], reglages: Option<&Reglages>, livret: bool) -> Result<Vec<Constat>, String> {
    let doc = Document::load_mem(pdf).map_err(|e| format!("PDF illisible : {e}"))?;
    let mut c = vec![];
    if doc.is_encrypted() {
        c.push(constat(Niveau::Erreur, "pdf_chiffre", "Le PDF est chiffré : le RIP ne peut pas le recomposer.".into(), vec![]));
        return Ok(c);
    }
    let tailles: Vec<Result<Taille, String>> = tailles_pages(pdf)?;
    let nb = tailles.len();
    if nb == 0 {
        return Ok(vec![constat(Niveau::Erreur, "pdf_vide", "Le PDF n'a aucune page.".into(), vec![])]);
    }
    if nb > 2000 {
        c.push(constat(Niveau::Avertissement, "beaucoup_de_pages", format!("{nb} pages : l'imposition sera longue."), vec![]));
    }
    let illisibles: Vec<usize> = tailles.iter().enumerate().filter(|(_, t)| t.is_err()).map(|(i, _)| i + 1).collect();
    if !illisibles.is_empty() {
        c.push(constat(Niveau::Erreur, "page_sans_taille", "Page sans taille lisible (MediaBox absente ou invalide).".into(), illisibles));
    }
    let bonnes: Vec<(usize, Taille)> = tailles.iter().enumerate().filter_map(|(i, t)| t.as_ref().ok().map(|t| (i + 1, *t))).collect();
    if let Some(&(_, premiere)) = bonnes.first() {
        let autres: Vec<usize> = bonnes.iter().filter(|(_, t)| (t.largeur - premiere.largeur).abs() > 1.0 || (t.hauteur - premiere.hauteur).abs() > 1.0).map(|(p, _)| *p).collect();
        if !autres.is_empty() {
            c.push(constat(Niveau::Avertissement, "formats_differents", format!("{} page(s) d'un autre format que la page 1 ({} × {} mm) : l'imposition prend la page 1 pour référence.", autres.len(), mm(premiere.largeur), mm(premiere.hauteur)), autres));
        }
        if let Some(r) = reglages {
            let coupe = Taille { largeur: premiere.largeur - 2.0 * r.fond_perdu, hauteur: premiere.hauteur - 2.0 * r.fond_perdu };
            if coupe.largeur <= 0.0 || coupe.hauteur <= 0.0 {
                c.push(constat(Niveau::Erreur, "fond_perdu_trop_grand", "Le fond perdu est plus grand que la page.".into(), vec![1]));
            } else if let Err(e) = capacite(coupe, r) {
                c.push(constat(Niveau::Erreur, "ne_tient_pas", e, vec![1]));
            }
            if r.fond_perdu > 0.0 && !a_trimbox(&doc) {
                c.push(constat(Niveau::Avertissement, "fond_perdu_non_verifiable", format!("Fond perdu de {} mm annoncé, mais le PDF n'a pas de TrimBox : impossible de vérifier que la page le contient.", mm(r.fond_perdu)), vec![]));
            }
        }
    }
    let tournees: Vec<usize> = doc.get_pages().iter().filter(|(_, id)| doc.get_dictionary(**id).ok().and_then(|d| d.get(b"Rotate").ok()).and_then(|o| o.as_i64().ok()).is_some_and(|r| r % 360 != 0)).map(|(n, _)| *n as usize).collect();
    if !tournees.is_empty() {
        c.push(constat(Niveau::Erreur, "page_tournee", "Page tournée (/Rotate) : l'imposition ne la prend pas en charge, aplatir la rotation dans le logiciel de mise en page.".into(), tournees));
    }
    if livret && !nb.is_multiple_of(4) {
        let blanches = nb.next_multiple_of(4) - nb;
        c.push(constat(Niveau::Info, "pages_blanches_livret", format!("{nb} pages : {blanches} page(s) blanche(s) seront ajoutées en fin pour faire un livret (multiple de 4)."), vec![]));
    }
    Ok(c)
}

fn a_trimbox(doc: &Document) -> bool {
    doc.get_pages().values().all(|id| doc.get_dictionary(*id).is_ok_and(|d| matches!(d.get(b"TrimBox"), Ok(Object::Array(_)))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{Stream, dictionary};

    fn pdf(pages: &[(f64, f64, i64)], trimbox: bool) -> Vec<u8> {
        let mut d = Document::with_version("1.5");
        let racine = d.new_object_id();
        let kids: Vec<Object> = pages
            .iter()
            .map(|(l, h, rot)| {
                let c = d.add_object(Stream::new(dictionary! {}, b"0 g 1 1 10 10 re f".to_vec()));
                let b = vec![0.into(), 0.into(), Object::Real((l * PT_PAR_MM) as f32), Object::Real((h * PT_PAR_MM) as f32)];
                let mut page = dictionary! { "Type" => "Page", "Parent" => racine, "MediaBox" => b.clone(), "Contents" => c, "Resources" => dictionary! {} };
                if trimbox {
                    page.set("TrimBox", b);
                }
                if *rot != 0 {
                    page.set("Rotate", *rot);
                }
                d.add_object(page).into()
            })
            .collect();
        d.objects.insert(racine, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => pages.len() as i64 }));
        let cat = d.add_object(dictionary! { "Type" => "Catalog", "Pages" => racine });
        d.trailer.set("Root", cat);
        let mut v = vec![];
        d.save_to(&mut v).unwrap();
        v
    }

    fn codes(c: &[Constat]) -> Vec<&'static str> {
        c.iter().map(|c| c.code).collect()
    }

    #[test]
    fn un_pdf_propre_n_a_aucun_constat() {
        let r = Reglages::en_mm(420.0, 297.0);
        let c = controler(&pdf(&[(210.0, 297.0, 0); 8], false), Some(&r), true).unwrap();
        assert_eq!(c, vec![]);
    }

    #[test]
    fn formats_differents_et_pages_tournees_signales() {
        let c = controler(&pdf(&[(210.0, 297.0, 0), (148.0, 210.0, 0), (210.0, 297.0, 90)], false), None, false).unwrap();
        assert_eq!(codes(&c), vec!["formats_differents", "page_tournee"]);
        assert_eq!(c[0].pages, vec![2]);
        assert_eq!(c[1].pages, vec![3]);
        assert_eq!(c[1].niveau, Niveau::Erreur);
    }

    #[test]
    fn page_trop_grande_et_fond_perdu_sans_trimbox() {
        let r = Reglages::en_mm(297.0, 420.0);
        let c = controler(&pdf(&[(500.0, 500.0, 0)], false), Some(&r), false).unwrap();
        assert_eq!(codes(&c), vec!["ne_tient_pas"]);
        let r = Reglages { fond_perdu: 3.0 * PT_PAR_MM, ..Reglages::en_mm(420.0, 297.0) };
        let c = controler(&pdf(&[(154.0, 216.0, 0)], false), Some(&r), false).unwrap();
        assert_eq!(codes(&c), vec!["fond_perdu_non_verifiable"]);
        assert!(controler(&pdf(&[(154.0, 216.0, 0)], true), Some(&r), false).unwrap().is_empty());
        let trop = Reglages { fond_perdu: 200.0 * PT_PAR_MM, ..Reglages::en_mm(420.0, 297.0) };
        assert_eq!(codes(&controler(&pdf(&[(154.0, 216.0, 0)], true), Some(&trop), false).unwrap()), vec!["fond_perdu_trop_grand"]);
    }

    #[test]
    fn livret_annonce_les_pages_blanches() {
        let c = controler(&pdf(&[(210.0, 297.0, 0); 6], false), None, true).unwrap();
        assert_eq!(codes(&c), vec!["pages_blanches_livret"]);
        assert!(c[0].message.contains("2 page"));
        assert!(controler(&pdf(&[(210.0, 297.0, 0); 6], false), None, false).unwrap().is_empty());
    }

    #[test]
    fn pdf_illisible_refuse() {
        assert!(controler(b"pas un pdf", None, false).is_err());
    }
}
