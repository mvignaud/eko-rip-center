//! Composition d'un document de plusieurs sections (roadmap « tout-en-un », presses feuille
//! à feuille) : chapitres qui commencent côté droit, pages blanches, intercalaires à onglet,
//! papiers mixtes (couverture sur un autre papier, annexes dans un autre magasin) et
//! numérotation. Rend un PDF et, par section, les plages de pages qui demandent un autre
//! magasin ou un autre format : `presse` les transforme en surcharges IPP, ou en travaux
//! successifs quand la machine ne sait pas surcharger page par page.
//!
//! Pages numérotées à partir de 0 pour la source, de 1 pour la sortie et les plages.

use crate::imbrication::{PT_PAR_MM, Taille, page_en_formulaire};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};
use serde::{Deserialize, Serialize};

/// Un intercalaire à onglet : feuille plus large dont l'onglet dépasse du bloc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Intercalaire {
    /// Texte de l'onglet.
    pub texte: String,
    /// Rang de l'onglet dans le jeu (0 = en haut) et nombre d'onglets du jeu.
    pub rang: usize,
    pub par_jeu: usize,
    /// Dépassement de l'onglet, en mm (feuille d'onglets : le format porte déjà ce surplus).
    #[serde(default = "onglet_mm")]
    pub onglet_mm: f64,
}

fn onglet_mm() -> f64 {
    12.0
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Section {
    /// Première et dernière page de la source (comprises), à partir de 0.
    pub de: usize,
    pub a: usize,
    /// Le chapitre commence sur une page de droite (impaire) : une page blanche est
    /// insérée au besoin. Sans effet en recto seul.
    #[serde(default)]
    pub commence_a_droite: bool,
    /// Intercalaire inséré avant la section (page d'onglet, puis son verso blanc).
    #[serde(default)]
    pub intercalaire: Option<Intercalaire>,
    /// Papier de la section quand il diffère du travail : magasin et format (mots-clés IPP).
    #[serde(default)]
    pub magasin: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
    /// Pages blanches ajoutées en fin de section.
    #[serde(default)]
    pub blanches_apres: usize,
    /// Numéroter les pages de cette section (les blanches et les onglets jamais).
    #[serde(default = "vrai")]
    pub numeroter: bool,
}

fn vrai() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub sections: Vec<Section>,
    /// Impression recto verso : la parité des pages compte.
    #[serde(default)]
    pub recto_verso: bool,
    /// Numéro de la première page numérotée, et place du numéro.
    #[serde(default = "un")]
    pub premier_numero: i64,
    #[serde(default)]
    pub numeroter: bool,
    /// Distance du numéro au bord, en mm.
    #[serde(default = "bord_mm")]
    pub bord_mm: f64,
}

fn un() -> i64 {
    1
}

fn bord_mm() -> f64 {
    10.0
}

/// Pages de sortie (à partir de 1, comprises) qui demandent un autre papier.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plage {
    pub de: usize,
    pub a: usize,
    pub magasin: Option<String>,
    pub format: Option<String>,
}

#[derive(Debug)]
pub struct Composition {
    pub pdf: Vec<u8>,
    pub plages: Vec<Plage>,
}

/// Une page de sortie à construire.
enum Sortie {
    Source { page: usize, numero: Option<i64> },
    Blanche(Taille),
    Onglet { texte: String, rang: usize, par_jeu: usize, onglet: f64, base: Taille },
}

fn verifier(plan: &Plan, nb_source: usize) -> Result<(), String> {
    if plan.sections.is_empty() {
        return Err("aucune section".into());
    }
    for (i, s) in plan.sections.iter().enumerate() {
        let n = i + 1;
        if s.de > s.a || s.a >= nb_source {
            return Err(format!("section {n} : pages {}–{} hors du document ({nb_source} pages)", s.de + 1, s.a + 1));
        }
        if s.blanches_apres > 20 {
            return Err(format!("section {n} : trop de pages blanches"));
        }
        if let Some(t) = &s.intercalaire
            && (t.par_jeu == 0 || t.rang >= t.par_jeu || t.par_jeu > 30 || !(5.0..=30.0).contains(&t.onglet_mm) || t.texte.chars().count() > 60)
        {
            return Err(format!("section {n} : intercalaire invalide"));
        }
    }
    if !plan.bord_mm.is_finite() || plan.bord_mm < 0.0 || plan.bord_mm > 50.0 {
        return Err("distance du numéro au bord hors limites".into());
    }
    Ok(())
}

/// Page source `page` : taille de sa MediaBox, lue sans la copier.
fn taille_source(source: &Document, page: usize) -> Result<Taille, String> {
    let id = *source.get_pages().get(&(page as u32 + 1)).ok_or(format!("pas de page {}", page + 1))?;
    let boite = source.get_dictionary(id).map_err(|e| e.to_string())?.get(b"MediaBox").ok().and_then(|o| o.as_array().ok()).map(|a| a.iter().filter_map(|v| v.as_float().ok()).map(f64::from).collect::<Vec<_>>()).filter(|b| b.len() == 4).ok_or("page sans MediaBox")?;
    Ok(Taille { largeur: boite[2] - boite[0], hauteur: boite[3] - boite[1] })
}

/// Dresse la liste des pages de sortie et les plages de papier.
fn dresser(plan: &Plan, source: &Document) -> Result<(Vec<Sortie>, Vec<Plage>), String> {
    let mut sorties: Vec<Sortie> = vec![];
    let mut plages: Vec<Plage> = vec![];
    let mut numero = plan.premier_numero;
    for s in &plan.sections {
        let base = taille_source(source, s.de)?;
        let debut = sorties.len() + 1;
        if let Some(t) = &s.intercalaire {
            // L'intercalaire est une feuille : onglet au recto, verso blanc en recto verso.
            sorties.push(Sortie::Onglet { texte: t.texte.clone(), rang: t.rang, par_jeu: t.par_jeu, onglet: t.onglet_mm * PT_PAR_MM, base });
            if plan.recto_verso {
                sorties.push(Sortie::Blanche(Taille { largeur: base.largeur + t.onglet_mm * PT_PAR_MM, hauteur: base.hauteur }));
            }
        }
        // Page de droite = impaire en 1-based, donc position 0-based paire.
        if plan.recto_verso && s.commence_a_droite && sorties.len() % 2 == 1 {
            sorties.push(Sortie::Blanche(base));
        }
        for page in s.de..=s.a {
            let n = (plan.numeroter && s.numeroter).then(|| {
                let v = numero;
                numero += 1;
                v
            });
            sorties.push(Sortie::Source { page, numero: n });
        }
        for _ in 0..s.blanches_apres {
            sorties.push(Sortie::Blanche(base));
        }
        if s.magasin.is_some() || s.format.is_some() {
            plages.push(Plage { de: debut, a: sorties.len(), magasin: s.magasin.clone(), format: s.format.clone() });
        }
    }
    Ok((sorties, plages))
}

fn hex(s: &str) -> String {
    crate::cellules::hex_winansi(s)
}

pub fn composer(source: &[u8], plan: &Plan) -> Result<Composition, String> {
    let src = Document::load_mem(source).map_err(|e| format!("PDF illisible : {e}"))?;
    verifier(plan, src.get_pages().len())?;
    let (sorties, plages) = dresser(plan, &src)?;
    let bord = plan.bord_mm * PT_PAR_MM;
    let mut cible = Document::with_version("1.6");
    let pages = cible.new_object_id();
    let police: ObjectId = cible.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica", "Encoding" => "WinAnsiEncoding" });
    let mut kids: Vec<Object> = vec![];
    let n_total = sorties.len();
    for (rang, s) in sorties.into_iter().enumerate() {
        let (taille, contenu, xobjets) = match s {
            Sortie::Source { page, numero } => {
                let (id, t, ll) = page_en_formulaire(&mut cible, source, page + 1)?;
                let mut c = format!("q 1 0 0 1 {:.4} {:.4} cm /S Do Q\n", -ll[0], -ll[1]);
                if let Some(n) = numero {
                    // Numéro au bord extérieur : à droite des pages de droite, à gauche des pages de gauche.
                    let texte = n.to_string();
                    let largeur = texte.len() as f64 * 5.0;
                    let x = if !plan.recto_verso || rang % 2 == 0 { t.largeur - bord - largeur } else { bord };
                    c += &format!("BT /Fn 9 Tf 0 g {x:.3} {:.3} Td <{}> Tj ET\n", bord, hex(&texte));
                }
                let mut x = Dictionary::new();
                x.set("S", id);
                (t, c, x)
            }
            Sortie::Blanche(t) => (t, String::new(), Dictionary::new()),
            Sortie::Onglet { texte, rang, par_jeu, onglet, base } => {
                // Onglet sur le bord droit : sa hauteur est la part du rang dans le jeu.
                let part = base.hauteur / par_jeu as f64;
                let y = base.hauteur - (rang + 1) as f64 * part;
                let t = Taille { largeur: base.largeur + onglet, hauteur: base.hauteur };
                let c = format!("q 0.5 w {:.3} {y:.3} {onglet:.3} {part:.3} re S Q\nBT /Fn 10 Tf 0 g 0 1 -1 0 {:.3} {:.3} Tm <{}> Tj ET\n", base.largeur, base.largeur + onglet * 0.7, y + part * 0.1, hex(&texte));
                (t, c, Dictionary::new())
            }
        };
        let flux = cible.add_object(Stream::new(dictionary! {}, contenu.into_bytes()));
        let page = cible.add_object(dictionary! {
            "Type" => "Page", "Parent" => pages,
            "MediaBox" => vec![0.into(), 0.into(), Object::Real(taille.largeur as f32), Object::Real(taille.hauteur as f32)],
            "Contents" => flux,
            "Resources" => dictionary! { "XObject" => xobjets, "Font" => dictionary! { "Fn" => police } },
        });
        kids.push(page.into());
    }
    cible.objects.insert(pages, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => n_total as i64 }));
    let catalogue = cible.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
    cible.trailer.set("Root", catalogue);
    cible.prune_objects();
    let mut pdf = vec![];
    cible.save_to(&mut pdf).map_err(|e| e.to_string())?;
    Ok(Composition { pdf, plages })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pdf(n: usize) -> Vec<u8> {
        let mut d = Document::with_version("1.5");
        let pages = d.new_object_id();
        let kids: Vec<Object> = (0..n)
            .map(|k| {
                let c = d.add_object(Stream::new(dictionary! {}, format!("0 g {k} {k} 10 10 re f").into_bytes()));
                d.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()], "Contents" => c, "Resources" => dictionary! {} }).into()
            })
            .collect();
        d.objects.insert(pages, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => n as i64 }));
        let cat = d.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        d.trailer.set("Root", cat);
        let mut v = vec![];
        d.save_to(&mut v).unwrap();
        v
    }

    fn section(de: usize, a: usize) -> Section {
        Section { de, a, numeroter: true, ..Default::default() }
    }

    fn plan(sections: Vec<Section>, recto_verso: bool) -> Plan {
        Plan { sections, recto_verso, premier_numero: 1, numeroter: false, bord_mm: 10.0 }
    }

    fn nb_pages(c: &Composition) -> usize {
        Document::load_mem(&c.pdf).unwrap().get_pages().len()
    }

    fn texte_page(c: &Composition, n: u32) -> String {
        let doc = Document::load_mem(&c.pdf).unwrap();
        String::from_utf8_lossy(&doc.get_page_content(doc.get_pages()[&n])).to_string()
    }

    #[test]
    fn un_chapitre_commence_a_droite_avec_une_blanche_si_besoin() {
        // Section 1 : 3 pages (positions 1-3) → la section 2 démarrerait en 4 (gauche) : une blanche.
        let mut s2 = section(3, 5);
        s2.commence_a_droite = true;
        let c = composer(&pdf(6), &plan(vec![section(0, 2), s2], true)).unwrap();
        assert_eq!(nb_pages(&c), 3 + 1 + 3);
        // Sans recto verso : pas de blanche.
        let mut s2 = section(3, 5);
        s2.commence_a_droite = true;
        assert_eq!(nb_pages(&composer(&pdf(6), &plan(vec![section(0, 2), s2], false)).unwrap()), 6);
    }

    #[test]
    fn pas_de_blanche_quand_le_chapitre_tombe_deja_a_droite() {
        let mut s2 = section(2, 3);
        s2.commence_a_droite = true;
        // 2 pages, puis la section 2 en position 3 (impaire) : rien à ajouter.
        assert_eq!(nb_pages(&composer(&pdf(4), &plan(vec![section(0, 1), s2], true)).unwrap()), 4);
    }

    #[test]
    fn intercalaire_puis_verso_blanc_et_papier_de_la_section() {
        let mut s = section(0, 1);
        s.intercalaire = Some(Intercalaire { texte: "Annexes".into(), rang: 1, par_jeu: 5, onglet_mm: 12.0 });
        s.magasin = Some("tray-2".into());
        let c = composer(&pdf(2), &plan(vec![s], true)).unwrap();
        // Onglet + verso blanc + 2 pages ; la section couvre les 4 pages de sortie.
        assert_eq!(nb_pages(&c), 4);
        assert_eq!(c.plages, vec![Plage { de: 1, a: 4, magasin: Some("tray-2".into()), format: None }]);
        // L'onglet est plus large que le bloc.
        let doc = Document::load_mem(&c.pdf).unwrap();
        let b = doc.get_dictionary(doc.get_pages()[&1]).unwrap().get(b"MediaBox").unwrap().as_array().unwrap().iter().map(|v| v.as_float().unwrap()).collect::<Vec<_>>();
        assert!((b[2] - (595.0 + 12.0 * PT_PAR_MM as f32)).abs() < 0.1);
        assert!(texte_page(&c, 1).contains(" Tm <"), "texte de l'onglet");
    }

    #[test]
    fn numerotation_sans_les_blanches_ni_les_onglets_et_cote_exterieur() {
        let mut p = plan(vec![section(0, 2)], true);
        p.numeroter = true;
        p.premier_numero = 5;
        let c = composer(&pdf(3), &p).unwrap();
        assert!(texte_page(&c, 1).contains(&format!("<{}>", crate::cellules::hex_winansi("5"))));
        // Page 1 (droite) : numéro à droite ; page 2 (gauche) : à gauche.
        let ligne = |n: u32| texte_page(&c, n).lines().find(|l| l.starts_with("BT")).unwrap().to_string();
        let abscisse = |l: &str| l.split_whitespace().nth(6).unwrap().parse::<f64>().unwrap();
        assert!(abscisse(&ligne(1)) > 300.0, "{}", ligne(1));
        assert!(abscisse(&ligne(2)) < 100.0, "{}", ligne(2));
        // Une blanche n'est jamais numérotée.
        let mut s = section(0, 1);
        s.blanches_apres = 1;
        let mut p = plan(vec![s], false);
        p.numeroter = true;
        let c = composer(&pdf(2), &p).unwrap();
        assert_eq!(nb_pages(&c), 3);
        assert!(!texte_page(&c, 3).contains("BT"));
    }

    #[test]
    fn refus_des_plans_incoherents() {
        assert!(composer(&pdf(2), &plan(vec![], false)).is_err());
        assert!(composer(&pdf(2), &plan(vec![section(0, 5)], false)).unwrap_err().contains("hors du document"));
        assert!(composer(&pdf(2), &plan(vec![section(1, 0)], false)).is_err());
        let mut s = section(0, 1);
        s.intercalaire = Some(Intercalaire { texte: "x".into(), rang: 5, par_jeu: 5, onglet_mm: 12.0 });
        assert!(composer(&pdf(2), &plan(vec![s], false)).unwrap_err().contains("intercalaire"));
    }
}
