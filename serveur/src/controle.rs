//! Pré-vérification d'un PDF à imprimer : des alertes, jamais un refus (le travail part
//! quand même ; l'opérateur décide). Polices non incorporées (Ghostscript en substitue
//! une autre), images trop peu définies à leur taille imprimée.

use lopdf::{Dictionary, Document, Object, Stream, content::Content};
use serde::{Deserialize, Serialize};

/// Sous cette définition effective (pixels par pouce imprimé), une image est signalée.
// ponytail: seuil fixe ; une bâche vue de loin supporte 50 ppi, un autocollant demande
// 150 ppi. À régler par réglage si l'atelier le demande.
pub const PPI_MIN: f64 = 100.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Alerte {
    /// Code traduit par l'écran : `police_non_incorporee`, `image_basse_definition`.
    pub code: String,
    /// Page concernée (à partir de 1), si elle est connue.
    #[serde(default)]
    pub page: Option<usize>,
    /// Détail non traduit : nom de police, définition…
    pub detail: String,
}

/// Une impossibilité de contrôle n'est jamais une absence de défaut détecté.
pub fn impossible(cause: &str) -> Alerte {
    Alerte { code: "precontrole_impossible".into(), page: None, detail: cause.into() }
}

fn contenu_flux(flux: &Stream) -> Result<Vec<u8>, &'static str> {
    if flux.dict.has(b"Filter") {
        flux.filters().map_err(|_| "filtre_invalide")?;
    }
    flux.get_plain_content().map_err(|_| "flux_illisible")
}

/// Lire tous les flux annoncés : le lecteur permissif de lopdf en omet certains
/// en erreur, ce qui ferait passer une page partiellement lue pour saine.
fn contenu_page(doc: &Document, id: lopdf::ObjectId) -> Result<Vec<u8>, &'static str> {
    let page = doc.get_dictionary(id).map_err(|_| "page_illisible")?;
    let Ok(contenu) = page.get(b"Contents") else { return Ok(vec![]) };
    match deref(doc, contenu) {
        Object::Null => Ok(vec![]),
        Object::Stream(flux) => contenu_flux(flux),
        Object::Array(flux) => {
            let mut sortie = vec![];
            for o in flux {
                sortie.extend(contenu_flux(deref(doc, o).as_stream().map_err(|_| "contenu_invalide")?)?);
                sortie.push(b'\n');
            }
            Ok(sortie)
        }
        _ => Err("contenu_invalide"),
    }
}

/// /Resources est héritable et peut être un dictionnaire direct ou une
/// référence, même sur un nœud Pages. Le jeu des parents vus arrête les cycles.
fn ressources_page(doc: &Document, id: lopdf::ObjectId) -> Result<Option<&Dictionary>, &'static str> {
    let mut parent = Some(id);
    let mut vus = std::collections::BTreeSet::new();
    while let Some(id) = parent {
        if vus.len() >= 256 { return Err("profondeur_ressources") }
        if !vus.insert(id) { return Err("ressources_page_invalides") }
        let d = doc.get_dictionary(id).map_err(|_| "ressources_page_invalides")?;
        if let Ok(o) = d.get(b"Resources") {
            match deref(doc, o) {
                Object::Null => {},
                Object::Dictionary(r) => return Ok(Some(r)),
                _ => return Err("ressources_page_invalides"),
            }
        }
        parent = match d.get(b"Parent").ok() {
            Some(Object::Null) | None => None,
            Some(o) => Some(o.as_reference().map_err(|_| "ressources_page_invalides")?),
        };
    }
    Ok(None)
}

fn deref<'d>(doc: &'d Document, o: &'d Object) -> &'d Object {
    doc.dereference(o).map(|(_, o)| o).unwrap_or(o)
}

type Matrice = [f64; 6];

fn produit(m: &Matrice, n: &Matrice) -> Matrice {
    [m[0] * n[0] + m[1] * n[2], m[0] * n[1] + m[1] * n[3], m[2] * n[0] + m[3] * n[2], m[2] * n[1] + m[3] * n[3], m[4] * n[0] + m[5] * n[2] + n[4], m[4] * n[1] + m[5] * n[3] + n[5]]
}

fn matrice(o: Option<&Object>) -> Result<Matrice, &'static str> {
    let Some(o) = o else { return Ok([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]) };
    let a = o.as_array().map_err(|_| "matrice_invalide")?;
    let v = a.iter().map(|v| v.as_float().map(f64::from)).collect::<Result<Vec<_>, _>>().map_err(|_| "matrice_invalide")?;
    if v.len() != 6 || !v.iter().all(|n| n.is_finite()) {
        return Err("matrice_invalide");
    }
    Ok([v[0], v[1], v[2], v[3], v[4], v[5]])
}

/// Définition effective d'une image de `largeur` × `hauteur` px peinte dans le carré unité
/// transformé par `ctm` (côtés imprimés en pouces).
fn mesurer(nom: &str, largeur: f64, hauteur: f64, ctm: &Matrice, sortie: &mut Vec<(String, f64)>) {
    let (cote_l, cote_h) = ((ctm[0].powi(2) + ctm[1].powi(2)).sqrt() / 72.0, (ctm[2].powi(2) + ctm[3].powi(2)).sqrt() / 72.0);
    if cote_l > 0.0 && cote_h > 0.0 && largeur > 0.0 && hauteur > 0.0 {
        sortie.push((nom.to_string(), (largeur / cote_l).min(hauteur / cote_h)));
    }
}

/// Plus petite définition effective de chaque image peinte dans un contenu (formulaires
/// compris) : l'image occupe le carré unité transformé par la matrice courante.
fn images(doc: &Document, contenu: &[u8], ressources: Option<&Dictionary>, ctm: Matrice, profondeur: u32, sortie: &mut Vec<(String, f64)>) -> Result<(), &'static str> {
    if profondeur > 20 {
        return Err("profondeur_formulaire");
    }
    let ops = Content::decode_strict(contenu).map_err(|_| "contenu_indecodable")?;
    let mut ctm = ctm;
    let mut pile = vec![];
    for op in ops.operations {
        match op.operator.as_str() {
            "q" => pile.push(ctm),
            "Q" => ctm = pile.pop().unwrap_or(ctm),
            "cm" => {
                let n: Vec<f64> = op.operands.iter().filter_map(|o| o.as_float().ok()).map(f64::from).collect();
                if op.operands.len() != 6 || n.len() != 6 || !n.iter().all(|v| v.is_finite()) {
                    return Err("matrice_invalide");
                }
                ctm = produit(&[n[0], n[1], n[2], n[3], n[4], n[5]], &ctm);
            }
            // Image en ligne (BI … ID … EI) : clés abrégées W et H.
            "BI" => {
                if let Some(Object::Stream(im)) = op.operands.first() {
                    let cle = |court: &[u8], long: &[u8]| im.dict.get(court).or_else(|_| im.dict.get(long)).and_then(Object::as_i64).unwrap_or(0) as f64;
                    let (l, h) = (cle(b"W", b"Width"), cle(b"H", b"Height"));
                    if l <= 0.0 || h <= 0.0 { return Err("dimensions_image_invalides") }
                    mesurer("image en ligne", l, h, &ctm, sortie);
                }
            }
            "Do" => {
                let nom = op.operands.first().and_then(|o| o.as_name().ok()).ok_or("objet_sans_nom")?;
                let xobjets = ressources.and_then(|r| r.get(b"XObject").ok()).and_then(|x| deref(doc, x).as_dict().ok()).ok_or("ressources_objet_invalides")?;
                let flux = xobjets.get(nom).map(|o| deref(doc, o)).and_then(Object::as_stream).map_err(|_| "objet_illisible")?;
                match flux.dict.get(b"Subtype").and_then(Object::as_name).ok() {
                    Some(b"Image") => {
                        let dim = |cle: &[u8]| flux.dict.get(cle).and_then(Object::as_i64).unwrap_or(0) as f64;
                        let (l, h) = (dim(b"Width"), dim(b"Height"));
                        if l <= 0.0 || h <= 0.0 { return Err("dimensions_image_invalides") }
                        mesurer(&String::from_utf8_lossy(nom), l, h, &ctm, sortie);
                    }
                    Some(b"Form") => {
                        let contenu = contenu_flux(flux)?;
                        let res = match flux.dict.get(b"Resources").ok() {
                            Some(o) if !matches!(deref(doc, o), Object::Null) => Some(deref(doc, o).as_dict().map_err(|_| "ressources_formulaire_invalides")?),
                            _ => ressources,
                        };
                        images(doc, &contenu, res, produit(&matrice(flux.dict.get(b"Matrix").ok().map(|o| deref(doc, o)))?, &ctm), profondeur + 1, sortie)?;
                    }
                    _ => return Err("type_objet_inconnu"),
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// Les 14 polices de base du PDF : Ghostscript les remplace par des équivalentes de mêmes
/// métriques, leur absence ne change pas la mise en page.
const POLICES_DE_BASE: [&str; 14] = [
    "Times-Roman", "Times-Bold", "Times-Italic", "Times-BoldItalic", "Helvetica", "Helvetica-Bold", "Helvetica-Oblique", "Helvetica-BoldOblique",
    "Courier", "Courier-Bold", "Courier-Oblique", "Courier-BoldOblique", "Symbol", "ZapfDingbats",
];

/// Polices manquantes pour l'abandon d'un travail (roadmap 9.3) : non incorporées, hors
/// polices de base.
pub fn polices_manquantes(alertes: &[Alerte]) -> Vec<String> {
    alertes.iter().filter(|a| a.code == "police_non_incorporee" && !POLICES_DE_BASE.contains(&a.detail.as_str())).map(|a| a.detail.clone()).collect()
}

pub fn verifier(pdf: &[u8]) -> Vec<Alerte> {
    let Ok(doc) = Document::load_mem(pdf) else { return vec![impossible("pdf_illisible")] };
    if doc.get_pages().is_empty() {
        return vec![impossible("aucune_page")];
    }
    let mut alertes = vec![];

    // Polices : un descripteur sans fichier de police est une police non incorporée.
    let mut polices: Vec<String> = doc
        .objects
        .values()
        .filter_map(|o| o.as_dict().ok())
        .filter(|d| d.get(b"Type").and_then(Object::as_name).ok() == Some(b"FontDescriptor".as_slice()))
        .filter(|d| !d.has(b"FontFile") && !d.has(b"FontFile2") && !d.has(b"FontFile3"))
        .map(|d| d.get(b"FontName").and_then(Object::as_name).map(|n| String::from_utf8_lossy(n).into_owned()).unwrap_or_default())
        .collect();
    // Les 14 polices de base n'ont souvent pas de descripteur du tout.
    polices.extend(doc.objects.values().filter_map(|o| o.as_dict().ok()).filter(|d| {
        d.get(b"Type").and_then(Object::as_name).ok() == Some(b"Font".as_slice())
            && d.get(b"Subtype").and_then(Object::as_name).ok() == Some(b"Type1".as_slice())
            && !d.has(b"FontDescriptor")
    }).map(|d| d.get(b"BaseFont").and_then(Object::as_name).map(|n| String::from_utf8_lossy(n).into_owned()).unwrap_or_default()));
    polices.sort();
    polices.dedup();
    // Préfixe de sous-ensemble « ABCDEF+ » retiré du nom affiché.
    let sans_prefixe = |n: String| match n.split_once('+') {
        Some((p, reste)) if p.len() == 6 && p.chars().all(|c| c.is_ascii_uppercase()) => reste.to_string(),
        _ => n,
    };
    alertes.extend(polices.into_iter().map(|nom| Alerte { code: "police_non_incorporee".into(), page: None, detail: sans_prefixe(nom) }));

    for (i, (_, id)) in doc.get_pages().into_iter().enumerate() {
        let mut trouvees = vec![];
        let resultat = (|| {
            let ressources = ressources_page(&doc, id)?;
            images(&doc, &contenu_page(&doc, id)?, ressources, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], 0, &mut trouvees)
        })();
        if let Err(cause) = resultat {
            alertes.push(Alerte { code: "precontrole_incomplet".into(), page: Some(i + 1), detail: cause.into() });
        }
        if let Some((nom, ppi)) = trouvees.into_iter().filter(|(_, p)| *p < PPI_MIN).min_by(|a, b| a.1.total_cmp(&b.1)) {
            alertes.push(Alerte { code: "image_basse_definition".into(), page: Some(i + 1), detail: format!("{nom} : {ppi:.0} ppi") });
        }
    }
    alertes
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{Stream, dictionary};

    /// Page de 144 × 144 pt : image de 10 × 10 px peinte sur 72 × 72 pt (10 ppi) dans un
    /// formulaire réduit de moitié (donc 36 pt : 20 ppi), plus du texte en Helvetica non
    /// incorporée.
    fn pdf_a_risques() -> Vec<u8> {
        let mut doc = Document::with_version("1.4");
        let image = doc.add_object(Stream::new(dictionary! { "Type" => "XObject", "Subtype" => "Image", "Width" => 10, "Height" => 10, "ColorSpace" => "DeviceGray", "BitsPerComponent" => 8 }, vec![128; 100]));
        let form = doc.add_object(Stream::new(
            dictionary! { "Type" => "XObject", "Subtype" => "Form", "BBox" => vec![0.into(), 0.into(), 144.into(), 144.into()], "Matrix" => vec![0.5.into(), 0.into(), 0.into(), 0.5.into(), 0.into(), 0.into()], "Resources" => dictionary! { "XObject" => dictionary! { "Im" => image } } },
            b"q 72 0 0 72 0 0 cm /Im Do Q".to_vec(),
        ));
        let police = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" });
        let c = doc.add_object(Stream::new(dictionary! {}, b"/Fo Do BT /F1 12 Tf 10 100 Td (essai) Tj ET".to_vec()));
        let pages = doc.new_object_id();
        let page = doc.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "MediaBox" => vec![0.into(), 0.into(), 144.into(), 144.into()], "Contents" => c, "Resources" => dictionary! { "XObject" => dictionary! { "Fo" => form }, "Font" => dictionary! { "F1" => police } } });
        doc.objects.insert(pages, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => vec![page.into()], "Count" => 1 }));
        let cat = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        doc.trailer.set("Root", cat);
        let mut o = vec![];
        doc.save_to(&mut o).unwrap();
        o
    }

    #[test]
    fn police_et_image_signalees() {
        let a = verifier(&pdf_a_risques());
        assert_eq!(a.len(), 2, "{a:?}");
        assert_eq!((a[0].code.as_str(), a[0].detail.as_str()), ("police_non_incorporee", "Helvetica"));
        assert_eq!((a[1].code.as_str(), a[1].page, a[1].detail.as_str()), ("image_basse_definition", Some(1), "Im : 20 ppi"));
        // Un PDF sans image ni texte (celui de l'imbrication) : rien à signaler.
        assert!(verifier(&crate::imbrication::tests::pdf(100.0, 100.0, "1 0 0 0", (0.0, 0.0))).is_empty());
        assert_eq!(verifier(b"pas un pdf"), vec![impossible("pdf_illisible")]);
    }

    #[test]
    fn precontrole_partiel_conserve_les_alertes_deja_connues() {
        let mut doc = Document::load_mem(&pdf_a_risques()).unwrap();
        let page = *doc.get_pages().get(&1).unwrap();
        let contenu = doc.get_page_contents(page)[0];
        doc.get_object_mut(contenu).unwrap().as_stream_mut().unwrap().content.extend_from_slice(b" /Absent Do");
        let mut pdf = vec![];
        doc.save_to(&mut pdf).unwrap();
        let alertes = verifier(&pdf);
        assert!(alertes.iter().any(|a| a.code == "police_non_incorporee"));
        assert!(alertes.iter().any(|a| a.code == "image_basse_definition"));
        assert!(alertes.iter().any(|a| a.code == "precontrole_incomplet" && a.page == Some(1) && a.detail == "objet_illisible"));
    }

    #[test]
    fn precontrole_signale_contenus_et_filtres_illisibles() {
        for cas in 0..4 {
            let mut doc = Document::load_mem(&pdf_a_risques()).unwrap();
            let page = *doc.get_pages().get(&1).unwrap();
            let contenu = doc.get_page_contents(page)[0];
            match cas {
                0 => doc.get_object_mut(contenu).unwrap().as_stream_mut().unwrap().content = b"(".to_vec(),
                1 => doc.get_object_mut(contenu).unwrap().as_stream_mut().unwrap().dict.set("Filter", "FiltreInconnu"),
                2 => doc.get_object_mut(contenu).unwrap().as_stream_mut().unwrap().dict.set("Filter", 42),
                _ => doc.get_dictionary_mut(page).unwrap().set("Contents", Object::Reference((9999, 0))),
            }
            let mut pdf = vec![];
            doc.save_to(&mut pdf).unwrap();
            let alertes = verifier(&pdf);
            assert!(alertes.iter().any(|a| a.code == "precontrole_incomplet" && a.page == Some(1)), "cas {cas} : {alertes:?}");
        }
    }

    #[test]
    fn precontrole_formulaire_cyclique_est_signale_sans_boucle() {
        let mut doc = Document::load_mem(&pdf_a_risques()).unwrap();
        let formulaire = doc.objects.iter().find(|(_, o)| o.as_stream().is_ok_and(|s| s.dict.get(b"Subtype").and_then(Object::as_name).ok() == Some(b"Form"))).unwrap().0.to_owned();
        let flux = doc.get_object_mut(formulaire).unwrap().as_stream_mut().unwrap();
        flux.content = b"/Fo Do".to_vec();
        flux.dict.set("Resources", dictionary! { "XObject" => dictionary! { "Fo" => formulaire } });
        let mut pdf = vec![];
        doc.save_to(&mut pdf).unwrap();
        assert!(verifier(&pdf).iter().any(|a| a.code == "precontrole_incomplet" && a.detail == "profondeur_formulaire"));
    }

    #[test]
    fn precontrole_images_et_transformations_non_mesurables_sont_signalees() {
        for cas in 0..4 {
            let mut doc = Document::load_mem(&pdf_a_risques()).unwrap();
            let image = *doc.objects.iter().find(|(_, o)| o.as_stream().is_ok_and(|s| s.dict.get(b"Subtype").and_then(Object::as_name).ok() == Some(b"Image"))).unwrap().0;
            let form = *doc.objects.iter().find(|(_, o)| o.as_stream().is_ok_and(|s| s.dict.get(b"Subtype").and_then(Object::as_name).ok() == Some(b"Form"))).unwrap().0;
            match cas {
                0 => { doc.get_object_mut(image).unwrap().as_stream_mut().unwrap().dict.remove(b"Width"); },
                1 => doc.get_object_mut(image).unwrap().as_stream_mut().unwrap().dict.set("Subtype", "Inconnu"),
                2 => doc.get_object_mut(form).unwrap().as_stream_mut().unwrap().dict.set("Matrix", vec![1.into(), 0.into()]),
                _ => doc.get_object_mut(form).unwrap().as_stream_mut().unwrap().content = b"1 0 cm /Im Do".to_vec(),
            }
            let mut pdf = vec![];
            doc.save_to(&mut pdf).unwrap();
            assert!(verifier(&pdf).iter().any(|a| a.code == "precontrole_incomplet"), "cas {cas}");
        }
    }

    #[test]
    fn precontrole_continue_apres_une_page_incomplete() {
        let mut doc = Document::load_mem(&pdf_a_risques()).unwrap();
        let page = *doc.get_pages().get(&1).unwrap();
        let copie = doc.get_dictionary(page).unwrap().clone();
        let parent = copie.get(b"Parent").unwrap().as_reference().unwrap();
        let seconde = doc.add_object(copie);
        let mauvais = doc.add_object(Stream::new(dictionary! {}, b"(".to_vec()));
        doc.get_dictionary_mut(page).unwrap().set("Contents", mauvais);
        doc.get_dictionary_mut(parent).unwrap().set("Kids", vec![Object::Reference(page), Object::Reference(seconde)]);
        doc.get_dictionary_mut(parent).unwrap().set("Count", 2);
        let mut pdf = vec![];
        doc.save_to(&mut pdf).unwrap();
        let alertes = verifier(&pdf);
        assert!(alertes.iter().any(|a| a.code == "precontrole_incomplet" && a.page == Some(1)));
        assert!(alertes.iter().any(|a| a.code == "image_basse_definition" && a.page == Some(2)));
    }

    #[test]
    fn precontrole_flux_multiples_sains_et_reference_manquante() {
        let mut doc = Document::load_mem(&pdf_a_risques()).unwrap();
        let page = *doc.get_pages().get(&1).unwrap();
        let suite = doc.get_page_contents(page)[0];
        let debut = doc.add_object(Stream::new(dictionary! {}, b"q".to_vec()));
        doc.get_object_mut(suite).unwrap().as_stream_mut().unwrap().content.extend_from_slice(b" Q");
        doc.get_dictionary_mut(page).unwrap().set("Contents", vec![Object::Reference(debut), Object::Reference(suite)]);
        let mut pdf = vec![];
        doc.save_to(&mut pdf).unwrap();
        let alertes = verifier(&pdf);
        assert_eq!(alertes.len(), 2, "{alertes:?}");
        assert!(alertes.iter().all(|a| !a.code.starts_with("precontrole_")));
        doc.get_dictionary_mut(page).unwrap().set("Contents", vec![Object::Reference(debut), Object::Reference((9999, 0))]);
        pdf.clear();
        doc.save_to(&mut pdf).unwrap();
        assert!(verifier(&pdf).iter().any(|a| a.code == "precontrole_incomplet" && a.page == Some(1)));
    }

    #[test]
    fn precontrole_ressources_heritees_directes_et_indirectes() {
        let attendu = verifier(&pdf_a_risques());
        assert_eq!(attendu.len(), 2);
        for indirect in [false, true] {
            let mut doc = Document::load_mem(&pdf_a_risques()).unwrap();
            let page = *doc.get_pages().get(&1).unwrap();
            let d = doc.get_dictionary_mut(page).unwrap();
            let parent = d.get(b"Parent").unwrap().as_reference().unwrap();
            let ressources = d.remove(b"Resources").unwrap();
            let ressources = if indirect { Object::Reference(doc.add_object(ressources)) } else { ressources };
            doc.get_dictionary_mut(parent).unwrap().set("Resources", ressources);
            let mut pdf = vec![];
            doc.save_to(&mut pdf).unwrap();
            assert_eq!(verifier(&pdf), attendu, "héritage indirect : {indirect}");
        }
    }

    #[test]
    fn precontrole_page_blanche_est_un_controle_reussi() {
        let mut doc = Document::load_mem(&crate::imbrication::tests::pdf(100.0, 100.0, "1 0 0 0", (0.0, 0.0))).unwrap();
        let page = *doc.get_pages().get(&1).unwrap();
        doc.get_dictionary_mut(page).unwrap().remove(b"Contents");
        let mut pdf = vec![];
        doc.save_to(&mut pdf).unwrap();
        assert!(verifier(&pdf).is_empty());
    }

    /// Image en ligne (BI … EI) de 4 × 4 px étirée sur 200 × 100 pt, comme l'écrit Ghostscript.
    #[test]
    fn image_en_ligne() {
        let mut doc = Document::with_version("1.4");
        let c = doc.add_object(Stream::new(dictionary! {}, b"q 200 0 0 100 0 0 cm BI /W 4 /H 4 /CS /G /BPC 8 ID \x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\nEI Q".to_vec()));
        let pages = doc.new_object_id();
        let page = doc.add_object(dictionary! { "Type" => "Page", "Parent" => pages, "MediaBox" => vec![0.into(), 0.into(), 200.into(), 100.into()], "Contents" => c });
        doc.objects.insert(pages, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => vec![page.into()], "Count" => 1 }));
        let cat = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        doc.trailer.set("Root", cat);
        let mut o = vec![];
        doc.save_to(&mut o).unwrap();
        let a = verifier(&o);
        assert_eq!(a.len(), 1, "{a:?}");
        // Côté le plus faible : 4 px sur 200/72 pouce = 1,44 ppi.
        assert_eq!(a[0].detail, "image en ligne : 1 ppi");
    }

    #[test]
    fn polices_manquantes_hors_polices_de_base() {
        let a = |detail: &str| Alerte { code: "police_non_incorporee".into(), page: None, detail: detail.into() };
        let alertes = [a("Helvetica"), a("ArialMT"), a("Times-Bold"), Alerte { code: "image_basse_definition".into(), page: Some(1), detail: "Im : 20 ppi".into() }, a("Futura")];
        assert_eq!(polices_manquantes(&alertes), ["ArialMT", "Futura"]);
        assert!(polices_manquantes(&verifier(&pdf_a_risques())).is_empty(), "Helvetica seule : rien ne manque");
    }
}
